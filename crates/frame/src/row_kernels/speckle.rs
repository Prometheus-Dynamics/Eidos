#![allow(unsafe_code)]
// The plan stays compiled for every backend feature so dependents can name it;
// on an architecture with no leaf for the enabled features (`neon` on 32-bit
// ARM, `x86` on ARM) the shared schedule has no caller.
#![cfg_attr(
    not(any(
        feature = "simd",
        all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")),
        all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ),
        all(feature = "rvv", target_arch = "riscv64")
    )),
    allow(dead_code, unused_imports)
)]

//! Shared contract and correctness oracle for feature-gated Speckle leaves.

/// A selected adjacent-row Speckle 3x3 interior leaf.
///
/// The four source rows correspond to vertical positions `y - 1` through
/// `y + 2`. The two destinations correspond to `y` and `y + 1`. A leaf never
/// writes either horizontal Clamp border. It writes every complete vector
/// beginning at `x = 1` and returns the first x-coordinate it did not process,
/// leaving the scalar border/tail oracle authoritative.
///
/// # Safety
///
/// The caller must select a leaf whose required CPU target features are
/// available. Slice lengths are clipped defensively by every leaf, so this
/// target-feature precondition is the only safety obligation.
pub type Speckle3x3RowPairInteriorKernel = for<'src, 'dst> unsafe fn(
    rows: [&'src [u8]; 4],
    width: usize,
    threshold: u8,
    dst0: &'dst mut [u8],
    dst1: &'dst mut [u8],
) -> usize;

/// Backend selected for an adjacent-row Speckle interior plan.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Speckle3x3RowPairBackend {
    X86Sse2,
    X86Avx2,
    Neon,
    /// RVV 1.0, when the running core has V.
    Rvv,
    PortableSimd,
}

/// A target-feature-safe Speckle interior plan.
///
/// Construction performs runtime feature detection once. Execution is then a
/// direct function-pointer call with no feature probes in the row loop.
#[derive(Clone, Copy)]
pub struct Speckle3x3RowPairInteriorPlan {
    kernel: Speckle3x3RowPairInteriorKernel,
    backend: Speckle3x3RowPairBackend,
}

impl Speckle3x3RowPairInteriorPlan {
    /// Selects the strongest backend that can process at least one complete
    /// vector at `width`.
    #[must_use]
    pub fn detect(width: usize) -> Option<Self> {
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        {
            let features = eidos_core::detected_x86_features();
            if width >= 34 && features.avx2 {
                return Some(Self {
                    kernel: super::x86::speckle_3x3_row_pair_interior_avx2,
                    backend: Speckle3x3RowPairBackend::X86Avx2,
                });
            }
            if width >= 18 && features.sse2 {
                return Some(Self {
                    kernel: super::x86::speckle_3x3_row_pair_interior_sse2,
                    backend: Speckle3x3RowPairBackend::X86Sse2,
                });
            }
        }

        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
        if width >= 18 && crate::neon_ready() {
            return Some(Self {
                kernel: super::neon::speckle_3x3_row_pair_interior,
                backend: Speckle3x3RowPairBackend::Neon,
            });
        }

        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if width >= 18 && crate::rvv::available() {
            return Some(Self {
                kernel: super::rvv::speckle_3x3_row_pair_interior,
                backend: Speckle3x3RowPairBackend::Rvv,
            });
        }

        #[cfg(feature = "simd")]
        if width >= 18 && super::simd::is_hardware_accelerated() {
            return Some(Self {
                kernel: super::simd::speckle_3x3_row_pair_interior,
                backend: Speckle3x3RowPairBackend::PortableSimd,
            });
        }

        let _ = width;
        None
    }

    #[must_use]
    pub const fn backend(self) -> Speckle3x3RowPairBackend {
        self.backend
    }

    /// Processes complete vector blocks and returns the first unprocessed
    /// x-coordinate. Horizontal borders and the returned tail are untouched.
    #[inline(always)]
    pub fn execute(
        self,
        rows: [&[u8]; 4],
        width: usize,
        threshold: u8,
        dst0: &mut [u8],
        dst1: &mut [u8],
    ) -> usize {
        // `detect` is the only public constructor and proves the selected
        // leaf's target-feature precondition once for this copyable plan.
        unsafe { (self.kernel)(rows, width, threshold, dst0, dst1) }
    }
}

#[inline(always)]
pub(super) fn clipped_width(
    rows: [&[u8]; 4],
    width: usize,
    dst0_len: usize,
    dst1_len: usize,
) -> usize {
    width
        .min(rows[0].len())
        .min(rows[1].len())
        .min(rows[2].len())
        .min(rows[3].len())
        .min(dst0_len)
        .min(dst1_len)
}

#[inline(always)]
pub(super) fn vector_interior_end(width: usize, lanes: usize) -> usize {
    if width == 0 {
        0
    } else {
        1 + width.saturating_sub(2) / lanes * lanes
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Speckle3x3RowPairBackend, Speckle3x3RowPairInteriorKernel, Speckle3x3RowPairInteriorPlan,
        clipped_width, vector_interior_end,
    };

    const SOURCE_GUARD: u8 = 0xD3;
    const DST_GUARD: u8 = 0xA7;

    fn deterministic_row(width: usize, seed: u32) -> Vec<u8> {
        let mut state = seed;
        let mut row = vec![SOURCE_GUARD; width.saturating_add(37)];
        for value in &mut row[..width] {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            *value = (state >> 9) as u8;
        }
        row
    }

    fn duplicate_heavy_row(width: usize, row: usize) -> Vec<u8> {
        const VALUES: [u8; 8] = [0, 0, 1, 1, 127, 128, 255, 255];
        let mut output = vec![SOURCE_GUARD; width.saturating_add(37)];
        for (x, value) in output[..width].iter_mut().enumerate() {
            *value = VALUES[(x.wrapping_mul(5) + row.wrapping_mul(3)) & 7];
        }
        output
    }

    fn median9(rows: [&[u8]; 3], x: usize) -> u8 {
        let mut values = [
            rows[0][x - 1],
            rows[0][x],
            rows[0][x + 1],
            rows[1][x - 1],
            rows[1][x],
            rows[1][x + 1],
            rows[2][x - 1],
            rows[2][x],
            rows[2][x + 1],
        ];
        values.sort_unstable();
        values[4]
    }

    fn speckle(center: u8, median: u8, threshold: u8) -> u8 {
        if center.abs_diff(median) >= threshold {
            median
        } else {
            center
        }
    }

    fn assert_case(
        kernel: Speckle3x3RowPairInteriorKernel,
        lanes: usize,
        storage: [Vec<u8>; 4],
        requested_width: usize,
        threshold: u8,
        source_lengths: Option<[usize; 4]>,
        destination_lengths: Option<[usize; 2]>,
    ) {
        let before = storage.clone();
        let source_lengths = source_lengths.unwrap_or([requested_width; 4]);
        let destination_lengths = destination_lengths.unwrap_or([requested_width; 2]);
        let rows = [
            &storage[0][..source_lengths[0]],
            &storage[1][..source_lengths[1]],
            &storage[2][..source_lengths[2]],
            &storage[3][..source_lengths[3]],
        ];
        let mut dst0 = vec![DST_GUARD; requested_width.saturating_add(41)];
        let mut dst1 = vec![DST_GUARD; requested_width.saturating_add(41)];
        let effective = clipped_width(
            rows,
            requested_width,
            destination_lengths[0],
            destination_lengths[1],
        );
        let expected_end = vector_interior_end(effective, lanes);

        let end = unsafe {
            kernel(
                rows,
                requested_width,
                threshold,
                &mut dst0[..destination_lengths[0]],
                &mut dst1[..destination_lengths[1]],
            )
        };
        assert_eq!(end, expected_end);
        for x in 1..end {
            let expected0 = speckle(
                rows[1][x],
                median9([rows[0], rows[1], rows[2]], x),
                threshold,
            );
            let expected1 = speckle(
                rows[2][x],
                median9([rows[1], rows[2], rows[3]], x),
                threshold,
            );
            assert_eq!(dst0[x], expected0, "first row x={x}, threshold={threshold}");
            assert_eq!(
                dst1[x], expected1,
                "second row x={x}, threshold={threshold}"
            );
        }
        assert_eq!(dst0[0], DST_GUARD);
        assert_eq!(dst1[0], DST_GUARD);
        assert!(dst0[end..].iter().all(|&value| value == DST_GUARD));
        assert!(dst1[end..].iter().all(|&value| value == DST_GUARD));
        assert_eq!(storage, before, "backend modified source storage");
    }

    fn exercise_backend(kernel: Speckle3x3RowPairInteriorKernel, lanes: usize) {
        for width in 0..=2 * lanes + 3 {
            let storage = [
                deterministic_row(width, 0x15A4_3901),
                deterministic_row(width, 0xA7E9_102D),
                deterministic_row(width, 0xC39B_74F1),
                deterministic_row(width, 0x6D25_EA83),
            ];
            for threshold in [0, 1, 2, 7, 8, 63, 127, 128, 254, 255] {
                assert_case(kernel, lanes, storage.clone(), width, threshold, None, None);
            }
        }

        let exhaustive_threshold_widths = [
            2,
            lanes.saturating_sub(1),
            lanes,
            lanes + 1,
            lanes + 2,
            2 * lanes + 1,
            2 * lanes + 2,
            2 * lanes + 3,
        ];
        for width in exhaustive_threshold_widths {
            let storage = [
                deterministic_row(width, 0x519B_72D3),
                deterministic_row(width, 0xE6A1_0C47),
                deterministic_row(width, 0x8B37_F5A1),
                deterministic_row(width, 0x2D90_CE65),
            ];
            for threshold in u8::MIN..=u8::MAX {
                assert_case(kernel, lanes, storage.clone(), width, threshold, None, None);
            }
        }

        for width in [
            0,
            1,
            2,
            3,
            lanes.saturating_sub(1),
            lanes,
            lanes + 1,
            lanes + 2,
            2 * lanes - 1,
            2 * lanes,
            2 * lanes + 1,
            3 * lanes + 1,
            4 * lanes + 2,
        ] {
            let storage = [
                duplicate_heavy_row(width, 0),
                duplicate_heavy_row(width, 1),
                duplicate_heavy_row(width, 2),
                duplicate_heavy_row(width, 3),
            ];
            for threshold in [0, 1, 127, 128, 254, 255] {
                assert_case(kernel, lanes, storage.clone(), width, threshold, None, None);
            }
        }

        // Public leaves defensively clip mismatched validated-row contracts.
        let width = 4 * lanes + 9;
        let storage = [
            deterministic_row(width, 0x1020_3040),
            deterministic_row(width, 0x5060_7080),
            deterministic_row(width, 0x90A0_B0C0),
            deterministic_row(width, 0xD0E0_F001),
        ];
        assert_case(
            kernel,
            lanes,
            storage,
            width,
            255,
            Some([width, width - 3, width - 5, width - 1]),
            Some([width - 2, width - 7]),
        );
    }

    #[test]
    fn speckle_plan_requires_a_complete_vector_and_prefers_architecture_backends() {
        for width in 0..18 {
            assert!(
                Speckle3x3RowPairInteriorPlan::detect(width).is_none(),
                "width {width} cannot execute a complete vector"
            );
        }

        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        {
            let features = eidos_core::detected_x86_features();
            if features.sse2 {
                assert_eq!(
                    Speckle3x3RowPairInteriorPlan::detect(18)
                        .expect("SSE2 Speckle plan")
                        .backend(),
                    Speckle3x3RowPairBackend::X86Sse2
                );
                assert_eq!(
                    Speckle3x3RowPairInteriorPlan::detect(34)
                        .expect("wide x86 Speckle plan")
                        .backend(),
                    if features.avx2 {
                        Speckle3x3RowPairBackend::X86Avx2
                    } else {
                        Speckle3x3RowPairBackend::X86Sse2
                    }
                );
                return;
            }
        }

        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
        if crate::neon_ready() {
            assert_eq!(
                Speckle3x3RowPairInteriorPlan::detect(18)
                    .expect("NEON Speckle plan")
                    .backend(),
                Speckle3x3RowPairBackend::Neon
            );
        }

        // The remaining backends are only compiled where NEON is not.
        #[cfg(not(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        )))]
        {
            #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
            if crate::rvv::available() {
                assert_eq!(
                    Speckle3x3RowPairInteriorPlan::detect(18)
                        .expect("RVV Speckle plan")
                        .backend(),
                    Speckle3x3RowPairBackend::Rvv
                );
                return;
            }

            #[cfg(feature = "simd")]
            if super::super::simd::is_hardware_accelerated() {
                assert_eq!(
                    Speckle3x3RowPairInteriorPlan::detect(18)
                        .expect("portable Speckle plan")
                        .backend(),
                    Speckle3x3RowPairBackend::PortableSimd
                );
                return;
            }

            assert!(Speckle3x3RowPairInteriorPlan::detect(18).is_none());
        }
    }

    #[cfg(feature = "simd")]
    #[test]
    fn portable_simd_speckle_pair_matches_oracle() {
        exercise_backend(
            super::super::simd::speckle_3x3_row_pair_interior,
            super::super::simd::U8_LANES,
        );
    }

    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    #[test]
    fn x86_sse2_speckle_pair_matches_oracle() {
        let features = eidos_core::X86FeatureSet::detect();
        if features.sse2 {
            exercise_backend(super::super::x86::speckle_3x3_row_pair_interior_sse2, 16);
        }
    }

    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    #[test]
    fn x86_avx2_speckle_pair_matches_oracle() {
        let features = eidos_core::X86FeatureSet::detect();
        if features.avx2 {
            exercise_backend(super::super::x86::speckle_3x3_row_pair_interior_avx2, 32);
        }
    }

    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    #[test]
    fn x86_speckle_plan_selects_once_from_supplied_features() {
        use eidos_core::X86FeatureSet;

        assert!(
            super::super::x86::select_speckle_3x3_row_pair_interior(X86FeatureSet::default())
                .is_none()
        );
        let sse2 = super::super::x86::select_speckle_3x3_row_pair_interior(X86FeatureSet {
            sse2: true,
            ..X86FeatureSet::default()
        })
        .expect("SSE2 plan");
        assert!(core::ptr::fn_addr_eq(
            sse2,
            super::super::x86::speckle_3x3_row_pair_interior_sse2
                as Speckle3x3RowPairInteriorKernel
        ));
        let avx2 = super::super::x86::select_speckle_3x3_row_pair_interior(X86FeatureSet {
            sse2: true,
            avx2: true,
            ..X86FeatureSet::default()
        })
        .expect("AVX2 plan");
        assert!(core::ptr::fn_addr_eq(
            avx2,
            super::super::x86::speckle_3x3_row_pair_interior_avx2
                as Speckle3x3RowPairInteriorKernel
        ));
    }

    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    #[test]
    fn rvv_speckle_pair_matches_oracle() {
        crate::accel::conform(
            "eidos.frame.speckle_rows",
            daedalus_accel::Backend::Rvv,
            || {
                if crate::rvv::available() {
                    exercise_backend(
                        super::super::rvv::speckle_3x3_row_pair_interior,
                        super::super::rvv::U8_LANES,
                    );
                }
            },
        );
    }

    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    #[test]
    fn neon_speckle_pair_matches_oracle() {
        crate::accel::conform_all(
            &[
                ("eidos.frame.speckle_rows", daedalus_accel::Backend::Neon32),
                ("eidos.frame.speckle_rows", daedalus_accel::Backend::Neon64),
            ],
            || {
                exercise_backend(
                    super::super::neon::speckle_3x3_row_pair_interior,
                    super::super::neon::U8_LANES,
                );
            },
        );
    }
}
