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

//! Shared contract and generic schedule for feature-gated Median 5x5 leaves.
//!
//! Every leaf runs the retained sorted-column algorithm of
//! [`super::median_5x5_u8_clamp_row_pair_sorted_columns`]: one vertical pass
//! writes ten clamp-padded rank planes, then one selector pass reads five
//! overlapping blocks from each plane. Only the lane type changes, so the
//! scalar function stays the correctness oracle and the fallback for rows a
//! leaf cannot cover.

/// A selected adjacent-row Median 5x5 leaf.
///
/// The six source rows correspond to vertical positions `y - 2` through
/// `y + 3`; `dst0` receives row `y` and `dst1` row `y + 1`. A leaf writes
/// every visible byte of both rows, including clamp borders, and returns
/// `true`. It returns `false` without writing when the rows are narrower than
/// one vector, the two destinations clip to different widths, or `scratch` is
/// smaller than [`median_5x5_row_pair_scratch_bytes`].
///
/// # Safety
///
/// The caller must select a leaf whose required CPU target features are
/// available. Every extent is validated by the leaf.
pub type Median5x5RowPairKernel = for<'src, 'dst, 'scratch> unsafe fn(
    rows: [&'src [u8]; 6],
    width: usize,
    dst0: &'dst mut [u8],
    dst1: &'dst mut [u8],
    scratch: &'scratch mut [u8],
) -> bool;

/// Backend selected for an adjacent-row Median 5x5 plan.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Median5x5RowPairBackend {
    X86Sse2,
    X86Avx2,
    Neon,
    /// RVV 1.0, when the running core has V.
    Rvv,
    PortableSimd,
}

/// Bytes of caller-owned scratch one row-pair call needs at `width`.
#[must_use]
pub fn median_5x5_row_pair_scratch_bytes(width: usize) -> Option<usize> {
    width.checked_add(4)?.checked_mul(10)
}

/// A target-feature-safe Median 5x5 row-pair plan.
///
/// Construction performs runtime feature detection once. Execution is then a
/// direct function-pointer call with no feature probes in the row loop.
#[derive(Clone, Copy)]
pub struct Median5x5RowPairPlan {
    kernel: Median5x5RowPairKernel,
    backend: Median5x5RowPairBackend,
}

impl Median5x5RowPairPlan {
    /// Selects the strongest backend that can process at least one complete
    /// vector at `width`.
    #[must_use]
    pub fn detect(width: usize) -> Option<Self> {
        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        {
            let features = eidos_core::detected_x86_features();
            if width >= 32 && features.avx2 {
                return Some(Self {
                    kernel: super::x86::median_5x5_row_pair_avx2,
                    backend: Median5x5RowPairBackend::X86Avx2,
                });
            }
            if width >= 16 && features.sse2 {
                return Some(Self {
                    kernel: super::x86::median_5x5_row_pair_sse2,
                    backend: Median5x5RowPairBackend::X86Sse2,
                });
            }
        }

        #[cfg(all(
            feature = "neon",
            any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
        ))]
        if width >= 16 && crate::neon_ready() {
            return Some(Self {
                kernel: super::neon::median_5x5_row_pair,
                backend: Median5x5RowPairBackend::Neon,
            });
        }

        #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
        if width >= 16 && crate::rvv::available() {
            return Some(Self {
                kernel: super::rvv::median_5x5_row_pair,
                backend: Median5x5RowPairBackend::Rvv,
            });
        }

        #[cfg(feature = "simd")]
        if width >= 16 && super::simd::is_hardware_accelerated() {
            return Some(Self {
                kernel: super::simd::median_5x5_row_pair,
                backend: Median5x5RowPairBackend::PortableSimd,
            });
        }

        let _ = width;
        None
    }

    #[must_use]
    pub const fn backend(self) -> Median5x5RowPairBackend {
        self.backend
    }

    /// Writes both destination rows. Rows the selected leaf cannot cover use
    /// the retained scalar sorted-column route, so the result is always
    /// byte-identical to [`super::median_5x5_u8_clamp_row_pair_sorted_columns`].
    #[inline(always)]
    pub fn execute(
        self,
        rows: [&[u8]; 6],
        width: usize,
        dst0: &mut [u8],
        dst1: &mut [u8],
        scratch: &mut [u8],
    ) {
        // `detect` is the only public constructor and proves the selected
        // leaf's target-feature precondition once for this copyable plan.
        let written = unsafe { (self.kernel)(rows, width, &mut *dst0, &mut *dst1, &mut *scratch) };
        if !written {
            super::median_5x5_u8_clamp_row_pair_sorted_columns(rows, width, dst0, dst1, scratch);
        }
    }
}

/// One vector of independent unsigned-byte lanes.
///
/// Implementations wrap architecture intrinsics whose target features are
/// guaranteed only inside the owning leaf, so [`row_pair`] is `unsafe`.
pub(super) trait Median5Lanes: Copy {
    const LANES: usize;

    /// # Safety
    ///
    /// `ptr` must be valid for `LANES` byte reads.
    unsafe fn load(ptr: *const u8) -> Self;

    /// # Safety
    ///
    /// `ptr` must be valid for `LANES` byte writes.
    unsafe fn store(ptr: *mut u8, value: Self);

    fn min(self, other: Self) -> Self;

    fn max(self, other: Self) -> Self;
}

/// Runs the sorted-column schedule for one adjacent row pair.
///
/// # Safety
///
/// The target features required by `V`'s intrinsics must be available.
#[inline(always)]
pub(super) unsafe fn row_pair<V: Median5Lanes>(
    rows: [&[u8]; 6],
    width: usize,
    dst0: &mut [u8],
    dst1: &mut [u8],
    scratch: &mut [u8],
) -> bool {
    let clip = |rows: &[&[u8]], dst_len: usize| {
        rows.iter()
            .fold(width.min(dst_len), |len, row| len.min(row.len()))
    };
    let len = clip(&rows[..5], dst0.len());
    if len != clip(&rows[1..], dst1.len()) || len < V::LANES {
        return false;
    }
    let stride = len + 4;
    let Some(rank_bytes) = median_5x5_row_pair_scratch_bytes(len) else {
        return false;
    };
    let Some(scratch) = scratch.get_mut(..rank_bytes) else {
        return false;
    };
    let mut planes = scratch.chunks_exact_mut(stride);
    let mut next_plane = || planes.next().expect("ten validated rank planes");
    let ranks0: [&mut [u8]; 5] = core::array::from_fn(|_| next_plane());
    let ranks1: [&mut [u8]; 5] = core::array::from_fn(|_| next_plane());

    let rank0 = ranks0.map(|plane| plane.as_mut_ptr());
    let rank1 = ranks1.map(|plane| plane.as_mut_ptr());
    let sources = rows.map(|row| row.as_ptr());

    // SAFETY: every source row holds at least `len` bytes, every rank plane
    // holds `len + 4` bytes, and `block_starts` admits only `x + LANES <=
    // len`, so vertical reads end at `len` and rank writes at `len + 2`.
    let (full_blocks, final_block) = block_starts::<V>(len);
    for block in 0..full_blocks {
        unsafe { write_vertical_pair::<V>(sources, rank0, rank1, block * V::LANES) };
    }
    if let Some(x) = final_block {
        unsafe { write_vertical_pair::<V>(sources, rank0, rank1, x) };
    }

    for plane in rank0.into_iter().chain(rank1) {
        // SAFETY: each plane holds `len + 4 >= 20` bytes.
        unsafe {
            *plane = *plane.add(2);
            *plane.add(1) = *plane.add(2);
            *plane.add(len + 2) = *plane.add(len + 1);
            *plane.add(len + 3) = *plane.add(len + 1);
        }
    }

    let (select0, out0) = (rank0.map(<*mut u8>::cast_const), dst0.as_mut_ptr());
    let (select1, out1) = (rank1.map(<*mut u8>::cast_const), dst1.as_mut_ptr());
    // SAFETY: selector reads end at `x + LANES + 4 <= len + 4` and each
    // destination holds at least `len` bytes.
    for (ranks, out) in [(select0, out0), (select1, out1)] {
        for block in 0..full_blocks {
            unsafe { select_block::<V>(ranks, block * V::LANES, out) };
        }
        if let Some(x) = final_block {
            unsafe { select_block::<V>(ranks, x, out) };
        }
    }
    true
}

/// Returns the number of complete blocks and, when columns remain, the start
/// of one overlapped final block that keeps them on the same exact schedule.
///
/// Callers loop over these directly: a closure would be compiled without the
/// leaf's target features, leaving every intrinsic behind a call.
#[inline(always)]
fn block_starts<V: Median5Lanes>(len: usize) -> (usize, Option<usize>) {
    let full_blocks = len / V::LANES;
    let final_block = (!len.is_multiple_of(V::LANES)).then(|| len - V::LANES);
    (full_blocks, final_block)
}

#[inline(always)]
unsafe fn write_vertical_pair<V: Median5Lanes>(
    rows: [*const u8; 6],
    ranks0: [*mut u8; 5],
    ranks1: [*mut u8; 5],
    x: usize,
) {
    unsafe {
        let shared = sort4([
            V::load(rows[1].add(x)),
            V::load(rows[2].add(x)),
            V::load(rows[3].add(x)),
            V::load(rows[4].add(x)),
        ]);
        let sorted0 = insert_sorted4(shared, V::load(rows[0].add(x)));
        for (plane, value) in ranks0.into_iter().zip(sorted0) {
            V::store(plane.add(x + 2), value);
        }
        let sorted1 = insert_sorted4(shared, V::load(rows[5].add(x)));
        for (plane, value) in ranks1.into_iter().zip(sorted1) {
            V::store(plane.add(x + 2), value);
        }
    }
}

#[inline(always)]
unsafe fn select_block<V: Median5Lanes>(ranks: [*const u8; 5], x: usize, dst: *mut u8) {
    unsafe {
        let (rank0_second, rank0_maximum) = top2(window::<V>(ranks[0], x));
        let (rank1_third, rank1_second, rank1_maximum) = top3(window::<V>(ranks[1], x));
        let mut lower = rank0_second.max(rank1_third);
        let mut upper = rank1_maximum;

        let (rank2_second_min, rank2_median, rank2_second_max) = middle3(window::<V>(ranks[2], x));
        lower = lower.max(rank2_second_min);
        upper = upper.min(rank2_second_max);

        let (rank3_minimum, rank3_second, rank3_third) = bottom3(window::<V>(ranks[3], x));
        lower = lower.max(rank3_minimum);
        upper = upper.min(rank3_third);

        let (rank4_minimum, rank4_second) = bottom2(window::<V>(ranks[4], x));
        upper = upper.min(rank4_second);

        let middle = median5([
            rank0_maximum,
            rank1_second,
            rank2_median,
            rank3_second,
            rank4_minimum,
        ]);
        V::store(dst.add(x), median3(lower, middle, upper));
    }
}

/// Loads the five horizontally shifted blocks that one output block needs.
#[inline(always)]
unsafe fn window<V: Median5Lanes>(plane: *const u8, x: usize) -> [V; 5] {
    unsafe {
        [
            V::load(plane.add(x)),
            V::load(plane.add(x + 1)),
            V::load(plane.add(x + 2)),
            V::load(plane.add(x + 3)),
            V::load(plane.add(x + 4)),
        ]
    }
}

#[inline(always)]
fn min_max<V: Median5Lanes>(a: V, b: V) -> (V, V) {
    (a.min(b), a.max(b))
}

#[inline(always)]
fn sort4<V: Median5Lanes>([a, b, c, d]: [V; 4]) -> [V; 4] {
    let (a, b) = min_max(a, b);
    let (c, d) = min_max(c, d);
    let (a, c) = min_max(a, c);
    let (b, d) = min_max(b, d);
    let (b, c) = min_max(b, c);
    [a, b, c, d]
}

#[inline(always)]
fn insert_sorted4<V: Median5Lanes>([rank0, rank1, rank2, rank3]: [V; 4], value: V) -> [V; 5] {
    let (rank0, carry) = min_max(rank0, value);
    let (rank1, carry) = min_max(rank1, carry);
    let (rank2, carry) = min_max(rank2, carry);
    let (rank3, rank4) = min_max(rank3, carry);
    [rank0, rank1, rank2, rank3, rank4]
}

#[inline(always)]
fn top2<V: Median5Lanes>([a, b, c, d, e]: [V; 5]) -> (V, V) {
    let (low0, high0) = min_max(a, b);
    let (low1, high1) = min_max(c, d);
    let (lower_high, maximum4) = min_max(high0, high1);
    let second4 = lower_high.max(low0.max(low1));
    let (lower_maximum, maximum) = min_max(maximum4, e);
    (second4.max(lower_maximum), maximum)
}

#[inline(always)]
fn top3<V: Median5Lanes>([a, b, c, d, e]: [V; 5]) -> (V, V, V) {
    let (a, b) = min_max(a, b);
    let (c, d) = min_max(c, d);
    let c = a.max(c);
    let (b, d) = min_max(b, d);
    let (b, c) = min_max(b, c);
    let e = e.max(b);
    let (third, e) = min_max(e, c);
    let (second, maximum) = min_max(e, d);
    (third, second, maximum)
}

#[inline(always)]
fn middle3<V: Median5Lanes>([a, b, c, d, e]: [V; 5]) -> (V, V, V) {
    let (a, b) = min_max(a, b);
    let (c, d) = min_max(c, d);
    let (a, c) = min_max(a, c);
    let (b, d) = min_max(b, d);
    let (b, c) = min_max(b, c);
    let e = e.max(a);
    let (second_min, e) = min_max(e, b);
    let (median, e) = min_max(e, c);
    (second_min, median, e.min(d))
}

#[inline(always)]
fn bottom3<V: Median5Lanes>([a, b, c, d, e]: [V; 5]) -> (V, V, V) {
    let (a, b) = min_max(a, b);
    let (c, d) = min_max(c, d);
    let (a, c) = min_max(a, c);
    let b = b.min(d);
    let (b, c) = min_max(b, c);
    let e = e.min(c);
    let (e, third) = min_max(e, b);
    let (minimum, second) = min_max(a, e);
    (minimum, second, third)
}

#[inline(always)]
fn bottom2<V: Median5Lanes>([a, b, c, d, e]: [V; 5]) -> (V, V) {
    let (low0, high0) = min_max(a, b);
    let (low1, high1) = min_max(c, d);
    let (minimum4, higher_low) = min_max(low0, low1);
    let second4 = higher_low.min(high0.min(high1));
    let (minimum, higher_minimum) = min_max(minimum4, e);
    (minimum, second4.min(higher_minimum))
}

#[inline(always)]
fn median5<V: Median5Lanes>([a, b, c, d, e]: [V; 5]) -> V {
    let (a, b) = min_max(a, b);
    let (d, e) = min_max(d, e);
    let d = a.max(d);
    let b = b.min(e);
    let (b, c) = min_max(b, c);
    let c = c.min(d);
    b.max(c)
}

#[inline(always)]
fn median3<V: Median5Lanes>(a: V, b: V, c: V) -> V {
    let (low, high) = min_max(a, b);
    low.max(high.min(c))
}

#[cfg(test)]
mod tests {
    use super::{
        Median5x5RowPairBackend, Median5x5RowPairKernel, Median5x5RowPairPlan,
        median_5x5_row_pair_scratch_bytes,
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

    fn brute_force_median(rows: [&[u8]; 5], len: usize, x: usize) -> u8 {
        let mut values = [0u8; 25];
        let mut index = 0;
        for row in rows {
            for dx in 0..5 {
                let xx = (x + dx).saturating_sub(2).min(len - 1);
                values[index] = row[xx];
                index += 1;
            }
        }
        values.sort_unstable();
        values[12]
    }

    fn assert_case(
        kernel: Median5x5RowPairKernel,
        lanes: usize,
        storage: &[Vec<u8>; 6],
        width: usize,
    ) {
        let before = storage.clone();
        let rows: [&[u8]; 6] = core::array::from_fn(|index| &storage[index][..width]);
        let mut dst0 = vec![DST_GUARD; width + 41];
        let mut dst1 = vec![DST_GUARD; width + 41];
        let mut scratch =
            vec![0x5C; median_5x5_row_pair_scratch_bytes(width).expect("scratch size")];
        let written = unsafe {
            kernel(
                rows,
                width,
                &mut dst0[..width],
                &mut dst1[..width],
                &mut scratch,
            )
        };
        assert_eq!(written, width >= lanes, "width {width}");
        if written {
            for x in 0..width {
                let first = [rows[0], rows[1], rows[2], rows[3], rows[4]];
                let second = [rows[1], rows[2], rows[3], rows[4], rows[5]];
                assert_eq!(dst0[x], brute_force_median(first, width, x), "row 0 x={x}");
                assert_eq!(dst1[x], brute_force_median(second, width, x), "row 1 x={x}");
            }
        } else {
            assert!(dst0[..width].iter().all(|&value| value == DST_GUARD));
            assert!(dst1[..width].iter().all(|&value| value == DST_GUARD));
        }
        assert!(dst0[width..].iter().all(|&value| value == DST_GUARD));
        assert!(dst1[width..].iter().all(|&value| value == DST_GUARD));
        assert_eq!(storage, &before, "backend modified source storage");
    }

    fn exercise_backend(kernel: Median5x5RowPairKernel, lanes: usize) {
        for width in 0..=3 * lanes + 5 {
            let random = core::array::from_fn(|row| {
                deterministic_row(width, 0x15A4_3901 ^ (row as u32).wrapping_mul(0x9E37_79B9))
            });
            assert_case(kernel, lanes, &random, width);
            let duplicates = core::array::from_fn(|row| duplicate_heavy_row(width, row));
            assert_case(kernel, lanes, &duplicates, width);
        }

        // Clamped frame edges pass the same row several times.
        let width = 2 * lanes + 7;
        let edge = deterministic_row(width, 0x6D25_EA83);
        let inner = deterministic_row(width, 0xC39B_74F1);
        let rows = [
            &edge[..width],
            &edge[..width],
            &edge[..width],
            &inner[..width],
            &inner[..width],
            &edge[..width],
        ];
        let mut dst0 = vec![DST_GUARD; width];
        let mut dst1 = vec![DST_GUARD; width];
        let mut scratch = vec![0; median_5x5_row_pair_scratch_bytes(width).expect("scratch size")];
        assert!(unsafe { kernel(rows, width, &mut dst0, &mut dst1, &mut scratch) });
        for x in 0..width {
            assert_eq!(
                dst0[x],
                brute_force_median([rows[0], rows[1], rows[2], rows[3], rows[4]], width, x)
            );
            assert_eq!(
                dst1[x],
                brute_force_median([rows[1], rows[2], rows[3], rows[4], rows[5]], width, x)
            );
        }

        // Mismatched clipping and undersized scratch decline without writing.
        let storage: [Vec<u8>; 6] =
            core::array::from_fn(|row| deterministic_row(width, row as u32 + 1));
        let rows: [&[u8]; 6] = core::array::from_fn(|index| &storage[index][..width]);
        let mut dst0 = vec![DST_GUARD; width];
        let mut dst1 = vec![DST_GUARD; width - 1];
        assert!(!unsafe { kernel(rows, width, &mut dst0, &mut dst1, &mut scratch) });
        let mut dst1 = vec![DST_GUARD; width];
        let mut short =
            vec![0; median_5x5_row_pair_scratch_bytes(width).expect("scratch size") - 1];
        assert!(!unsafe { kernel(rows, width, &mut dst0, &mut dst1, &mut short) });
        assert!(dst0.iter().chain(&dst1).all(|&value| value == DST_GUARD));
    }

    #[test]
    fn plan_execute_matches_scalar_route_at_every_width() {
        for width in 0..80 {
            let storage: [Vec<u8>; 6] =
                core::array::from_fn(|row| deterministic_row(width, 0xA7E9_102D + row as u32));
            let rows: [&[u8]; 6] = core::array::from_fn(|index| &storage[index][..width]);
            let mut scratch =
                vec![0; median_5x5_row_pair_scratch_bytes(width).expect("scratch size")];
            let mut expected0 = vec![0; width];
            let mut expected1 = vec![0; width];
            super::super::median_5x5_u8_clamp_row_pair_sorted_columns(
                rows,
                width,
                &mut expected0,
                &mut expected1,
                &mut scratch,
            );
            let Some(plan) = Median5x5RowPairPlan::detect(width) else {
                continue;
            };
            let mut actual0 = vec![0; width];
            let mut actual1 = vec![0; width];
            plan.execute(rows, width, &mut actual0, &mut actual1, &mut scratch);
            assert_eq!(actual0, expected0, "width {width}");
            assert_eq!(actual1, expected1, "width {width}");
        }
    }

    #[test]
    fn median5_plan_requires_a_complete_vector_and_prefers_architecture_backends() {
        for width in 0..16 {
            assert!(
                Median5x5RowPairPlan::detect(width).is_none(),
                "width {width}"
            );
        }

        #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
        {
            let features = eidos_core::detected_x86_features();
            if features.sse2 {
                assert_eq!(
                    Median5x5RowPairPlan::detect(16)
                        .expect("SSE2 median plan")
                        .backend(),
                    Median5x5RowPairBackend::X86Sse2
                );
                assert_eq!(
                    Median5x5RowPairPlan::detect(32)
                        .expect("wide x86 median plan")
                        .backend(),
                    if features.avx2 {
                        Median5x5RowPairBackend::X86Avx2
                    } else {
                        Median5x5RowPairBackend::X86Sse2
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
                Median5x5RowPairPlan::detect(16)
                    .expect("NEON median plan")
                    .backend(),
                Median5x5RowPairBackend::Neon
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
                    Median5x5RowPairPlan::detect(16)
                        .expect("RVV median plan")
                        .backend(),
                    Median5x5RowPairBackend::Rvv
                );
                return;
            }

            #[cfg(feature = "simd")]
            if super::super::simd::is_hardware_accelerated() {
                assert_eq!(
                    Median5x5RowPairPlan::detect(16)
                        .expect("portable median plan")
                        .backend(),
                    Median5x5RowPairBackend::PortableSimd
                );
                return;
            }

            assert!(Median5x5RowPairPlan::detect(16).is_none());
        }
    }

    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
    #[test]
    fn rvv_median5_pair_matches_oracle() {
        crate::accel::conform(
            "eidos.frame.median_rows",
            daedalus_accel::Backend::Rvv,
            || {
                if crate::rvv::available() {
                    exercise_backend(
                        super::super::rvv::median_5x5_row_pair,
                        super::super::rvv::U8_LANES,
                    );
                }
            },
        );
    }

    #[cfg(feature = "simd")]
    #[test]
    fn portable_simd_median5_pair_matches_oracle() {
        exercise_backend(
            super::super::simd::median_5x5_row_pair,
            super::super::simd::U8_LANES,
        );
    }

    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    #[test]
    fn x86_sse2_median5_pair_matches_oracle() {
        if eidos_core::X86FeatureSet::detect().sse2 {
            exercise_backend(super::super::x86::median_5x5_row_pair_sse2, 16);
        }
    }

    #[cfg(all(feature = "x86", any(target_arch = "x86", target_arch = "x86_64")))]
    #[test]
    fn x86_avx2_median5_pair_matches_oracle() {
        if eidos_core::X86FeatureSet::detect().avx2 {
            exercise_backend(super::super::x86::median_5x5_row_pair_avx2, 32);
        }
    }

    #[cfg(all(
        feature = "neon",
        any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
    ))]
    #[test]
    fn neon_median5_pair_matches_oracle() {
        crate::accel::conform(
            "eidos.frame.median_rows",
            crate::accel::neon_backend(),
            || {
                exercise_backend(
                    super::super::neon::median_5x5_row_pair,
                    super::super::neon::U8_LANES,
                );
            },
        );
    }
}
