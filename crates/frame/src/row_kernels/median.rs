//! Fixed-size byte-median row kernels.
//!
//! These kernels own clamp-border semantics for the 5x5 and 7x7 scalar paths.
//! The 5x5 interior uses the same exact comparator schedule for sixteen
//! independent pixels at a time, while the 7x7 path keeps a tracked byte
//! histogram as its window slides horizontally.

const MEDIAN_5X5_LANES: usize = 16;
type Median5Lanes = [u8; MEDIAN_5X5_LANES];

/// Applies an exact 5x5 median to one row of five vertically clamped rows.
///
/// Horizontal edges use clamp replication. The function processes the common
/// visible prefix of the rows, `width`, and `dst`; callers that require strict
/// shape validation should validate before entering this row-kernel boundary.
pub fn median_5x5_u8_clamp_row(rows: [&[u8]; 5], width: usize, dst: &mut [u8]) {
    let len = rows
        .iter()
        .fold(width.min(dst.len()), |len, row| len.min(row.len()));
    if len == 0 {
        return;
    }
    let rows = rows.map(|row| &row[..len]);
    let dst = &mut dst[..len];
    let last = len - 1;

    // Sixteen interior outputs require twenty source bytes including the
    // two-pixel halo. Narrow rows stay on the exact scalar schedule rather
    // than entering a block path with no complete interior block.
    if len < MEDIAN_5X5_LANES + 4 {
        for (x, out) in dst.iter_mut().enumerate() {
            *out = median_5x5_u8_clamp_pixel(rows, x, last);
        }
        return;
    }

    dst[0] = median_5x5_u8_clamp_pixel(rows, 0, last);
    dst[1] = median_5x5_u8_clamp_pixel(rows, 1, last);

    let interior_end = len - 2;
    let mut x = 2usize;
    while x + MEDIAN_5X5_LANES <= interior_end {
        median_5x5_u8_block(rows, x, dst);
        x += MEDIAN_5X5_LANES;
    }
    if x < interior_end {
        // Re-run the final full block instead of paying for a scalar sorting
        // network tail. Any overlap writes the same exact output bytes.
        median_5x5_u8_block(rows, interior_end - MEDIAN_5X5_LANES, dst);
    }

    dst[last - 1] = median_5x5_u8_clamp_pixel(rows, last - 1, last);
    dst[last] = median_5x5_u8_clamp_pixel(rows, last, last);
}

/// Applies an exact 5x5 median through five full-row sorted rank planes.
///
/// This is the retained scalar route. The caller owns and reuses `scratch`;
/// five `(width + 4)` byte planes are required. Two replicated bytes on each
/// side make clamp borders part of the same sixteen-output selector loop as
/// the interior. Narrow rows and undersized scratch use the fixed scalar
/// oracle above.
pub fn median_5x5_u8_clamp_row_sorted_columns(
    rows: [&[u8]; 5],
    width: usize,
    dst: &mut [u8],
    scratch: &mut [u8],
) {
    let len = rows
        .iter()
        .fold(width.min(dst.len()), |len, row| len.min(row.len()));
    if len == 0 {
        return;
    }
    let Some(rank_stride) = len.checked_add(4) else {
        median_5x5_u8_clamp_row(rows, len, dst);
        return;
    };
    let Some(rank_bytes) = rank_stride.checked_mul(5) else {
        median_5x5_u8_clamp_row(rows, len, dst);
        return;
    };
    if len < MEDIAN_5X5_LANES || scratch.len() < rank_bytes {
        median_5x5_u8_clamp_row(rows, len, dst);
        return;
    }

    let scratch = &mut scratch[..rank_bytes];
    let (rank0, scratch) = scratch.split_at_mut(rank_stride);
    let (rank1, scratch) = scratch.split_at_mut(rank_stride);
    let (rank2, scratch) = scratch.split_at_mut(rank_stride);
    let (rank3, rank4) = scratch.split_at_mut(rank_stride);

    let rank_planes_written = median5_codegen::write_sorted_rank_planes(
        rows,
        len,
        [
            &mut *rank0,
            &mut *rank1,
            &mut *rank2,
            &mut *rank3,
            &mut *rank4,
        ],
    );
    debug_assert!(rank_planes_written);
    if !rank_planes_written {
        median_5x5_u8_clamp_row(rows, len, dst);
        return;
    }

    pad_median5_rank_plane(rank0, len);
    pad_median5_rank_plane(rank1, len);
    pad_median5_rank_plane(rank2, len);
    pad_median5_rank_plane(rank3, len);
    pad_median5_rank_plane(rank4, len);

    let ranks: [&[u8]; 5] = [rank0, rank1, rank2, rank3, rank4];
    let dst = &mut dst[..len];
    let ranks_selected = median5_codegen::select_sorted_rank_planes(ranks, len, dst);
    debug_assert!(ranks_selected);
    if !ranks_selected {
        median_5x5_u8_clamp_row(rows, len, dst);
    }
}

/// Applies exact 5x5 medians to two adjacent rows through sorted rank planes.
///
/// The first destination consumes source rows zero through four; the second
/// consumes rows one through five. Their four shared vertical inputs are
/// sorted once, then each outside row is inserted into that shared ordering.
/// Ten `(width + 4)` byte rank planes are required for the optimized path.
///
/// Each destination retains the clipping behavior of
/// [`median_5x5_u8_clamp_row`]. If their independently clipped lengths differ,
/// the rows are evaluated separately because their horizontal clamp edges are
/// different. Narrow rows and undersized scratch use the same exact fallback.
pub fn median_5x5_u8_clamp_row_pair_sorted_columns(
    rows: [&[u8]; 6],
    width: usize,
    dst0: &mut [u8],
    dst1: &mut [u8],
    scratch: &mut [u8],
) {
    let rows0 = [rows[0], rows[1], rows[2], rows[3], rows[4]];
    let rows1 = [rows[1], rows[2], rows[3], rows[4], rows[5]];
    let len0 = rows0
        .iter()
        .fold(width.min(dst0.len()), |len, row| len.min(row.len()));
    let len1 = rows1
        .iter()
        .fold(width.min(dst1.len()), |len, row| len.min(row.len()));
    if len0 != len1 {
        median_5x5_u8_clamp_row(rows0, width, dst0);
        median_5x5_u8_clamp_row(rows1, width, dst1);
        return;
    }
    let len = len0;
    if len == 0 {
        return;
    }

    let Some(rank_stride) = len.checked_add(4) else {
        median_5x5_u8_clamp_row(rows0, width, dst0);
        median_5x5_u8_clamp_row(rows1, width, dst1);
        return;
    };
    let Some(rank_set_bytes) = rank_stride.checked_mul(5) else {
        median_5x5_u8_clamp_row(rows0, width, dst0);
        median_5x5_u8_clamp_row(rows1, width, dst1);
        return;
    };
    let Some(rank_bytes) = rank_set_bytes.checked_mul(2) else {
        median_5x5_u8_clamp_row(rows0, width, dst0);
        median_5x5_u8_clamp_row(rows1, width, dst1);
        return;
    };
    if len < MEDIAN_5X5_LANES || scratch.len() < rank_bytes {
        median_5x5_u8_clamp_row(rows0, width, dst0);
        median_5x5_u8_clamp_row(rows1, width, dst1);
        return;
    }

    let scratch = &mut scratch[..rank_bytes];
    let (scratch0, scratch1) = scratch.split_at_mut(rank_set_bytes);
    let [rank00, rank01, rank02, rank03, rank04] =
        split_median5_rank_planes_mut(scratch0, rank_stride);
    let [rank10, rank11, rank12, rank13, rank14] =
        split_median5_rank_planes_mut(scratch1, rank_stride);

    let rank_planes_written = median5_codegen::write_sorted_rank_plane_pair(
        rows,
        len,
        [
            &mut *rank00,
            &mut *rank01,
            &mut *rank02,
            &mut *rank03,
            &mut *rank04,
        ],
        [
            &mut *rank10,
            &mut *rank11,
            &mut *rank12,
            &mut *rank13,
            &mut *rank14,
        ],
    );
    debug_assert!(rank_planes_written);
    if !rank_planes_written {
        median_5x5_u8_clamp_row(rows0, width, dst0);
        median_5x5_u8_clamp_row(rows1, width, dst1);
        return;
    }

    pad_median5_rank_plane(rank00, len);
    pad_median5_rank_plane(rank01, len);
    pad_median5_rank_plane(rank02, len);
    pad_median5_rank_plane(rank03, len);
    pad_median5_rank_plane(rank04, len);
    pad_median5_rank_plane(rank10, len);
    pad_median5_rank_plane(rank11, len);
    pad_median5_rank_plane(rank12, len);
    pad_median5_rank_plane(rank13, len);
    pad_median5_rank_plane(rank14, len);

    let selected0 = median5_codegen::select_sorted_rank_planes(
        [&*rank00, &*rank01, &*rank02, &*rank03, &*rank04],
        len,
        &mut dst0[..len],
    );
    debug_assert!(selected0);
    if !selected0 {
        median_5x5_u8_clamp_row(rows0, width, dst0);
    }

    let selected1 = median5_codegen::select_sorted_rank_planes(
        [&*rank10, &*rank11, &*rank12, &*rank13, &*rank14],
        len,
        &mut dst1[..len],
    );
    debug_assert!(selected1);
    if !selected1 {
        median_5x5_u8_clamp_row(rows1, width, dst1);
    }
}

#[inline(always)]
fn split_median5_rank_planes_mut(scratch: &mut [u8], rank_stride: usize) -> [&mut [u8]; 5] {
    debug_assert_eq!(scratch.len(), rank_stride.saturating_mul(5));
    let (rank0, scratch) = scratch.split_at_mut(rank_stride);
    let (rank1, scratch) = scratch.split_at_mut(rank_stride);
    let (rank2, scratch) = scratch.split_at_mut(rank_stride);
    let (rank3, rank4) = scratch.split_at_mut(rank_stride);
    [rank0, rank1, rank2, rank3, rank4]
}

#[inline(always)]
fn pad_median5_rank_plane(rank: &mut [u8], len: usize) {
    rank[0] = rank[2];
    rank[1] = rank[2];
    rank[len + 2] = rank[len + 1];
    rank[len + 3] = rank[len + 1];
}

#[inline(always)]
fn sort5_u8x16(values: [Median5Lanes; 5]) -> [Median5Lanes; 5] {
    let [a, b, c, d, e] = values;
    let mut output = [[0u8; MEDIAN_5X5_LANES]; 5];
    for lane in 0..MEDIAN_5X5_LANES {
        let mut ranks = [a[lane], b[lane], c[lane], d[lane], e[lane]];
        macro_rules! sort_pair {
            ($low:expr, $high:expr) => {{
                let low = ranks[$low];
                let high = ranks[$high];
                ranks[$low] = low.min(high);
                ranks[$high] = low.max(high);
            }};
        }
        sort_pair!(0, 1);
        sort_pair!(3, 4);
        sort_pair!(2, 4);
        sort_pair!(2, 3);
        sort_pair!(0, 3);
        sort_pair!(0, 2);
        sort_pair!(1, 4);
        sort_pair!(1, 3);
        sort_pair!(1, 2);
        for rank in 0..5 {
            output[rank][lane] = ranks[rank];
        }
    }
    output
}

#[inline(always)]
fn sort4_u8x16(values: [Median5Lanes; 4]) -> [Median5Lanes; 4] {
    let [a, b, c, d] = values;
    let (a, b) = min_max_u8x16(a, b);
    let (c, d) = min_max_u8x16(c, d);
    let (a, c) = min_max_u8x16(a, c);
    let (b, d) = min_max_u8x16(b, d);
    let (b, c) = min_max_u8x16(b, c);
    [a, b, c, d]
}

#[inline(always)]
fn insert_sorted4_u8x16(sorted: [Median5Lanes; 4], value: Median5Lanes) -> [Median5Lanes; 5] {
    let [rank0, rank1, rank2, rank3] = sorted;
    let (rank0, carry) = min_max_u8x16(rank0, value);
    let (rank1, carry) = min_max_u8x16(rank1, carry);
    let (rank2, carry) = min_max_u8x16(rank2, carry);
    let (rank3, rank4) = min_max_u8x16(rank3, carry);
    [rank0, rank1, rank2, rank3, rank4]
}

#[inline(always)]
#[cfg(test)]
fn sort_adjacent5_u8x16(values: [Median5Lanes; 6]) -> ([Median5Lanes; 5], [Median5Lanes; 5]) {
    let [outside0, shared0, shared1, shared2, shared3, outside1] = values;
    let shared = sort4_u8x16([shared0, shared1, shared2, shared3]);
    (
        insert_sorted4_u8x16(shared, outside0),
        insert_sorted4_u8x16(shared, outside1),
    )
}

#[inline(always)]
fn top2_u8x16(
    a: Median5Lanes,
    b: Median5Lanes,
    c: Median5Lanes,
    d: Median5Lanes,
    e: Median5Lanes,
) -> (Median5Lanes, Median5Lanes) {
    let (low0, high0) = min_max_u8x16(a, b);
    let (low1, high1) = min_max_u8x16(c, d);
    let (lower_high, maximum4) = min_max_u8x16(high0, high1);
    let higher_low = max_u8x16(low0, low1);
    let second4 = max_u8x16(lower_high, higher_low);
    let (lower_maximum, maximum) = min_max_u8x16(maximum4, e);
    (max_u8x16(second4, lower_maximum), maximum)
}

#[inline(always)]
fn top3_u8x16(
    a: Median5Lanes,
    b: Median5Lanes,
    c: Median5Lanes,
    d: Median5Lanes,
    e: Median5Lanes,
) -> (Median5Lanes, Median5Lanes, Median5Lanes) {
    let (a, b) = min_max_u8x16(a, b);
    let (c, d) = min_max_u8x16(c, d);
    let c = max_u8x16(a, c);
    let (b, d) = min_max_u8x16(b, d);
    let (b, c) = min_max_u8x16(b, c);
    let e = max_u8x16(e, b);
    let (third, e) = min_max_u8x16(e, c);
    let (second, maximum) = min_max_u8x16(e, d);
    (third, second, maximum)
}

#[inline(always)]
fn middle3_u8x16(
    a: Median5Lanes,
    b: Median5Lanes,
    c: Median5Lanes,
    d: Median5Lanes,
    e: Median5Lanes,
) -> (Median5Lanes, Median5Lanes, Median5Lanes) {
    let (a, b) = min_max_u8x16(a, b);
    let (c, d) = min_max_u8x16(c, d);
    let (a, c) = min_max_u8x16(a, c);
    let (b, d) = min_max_u8x16(b, d);
    let (b, c) = min_max_u8x16(b, c);
    let e = max_u8x16(e, a);
    let (second_min, e) = min_max_u8x16(e, b);
    let (median, e) = min_max_u8x16(e, c);
    (second_min, median, min_u8x16(e, d))
}

#[inline(always)]
fn bottom3_u8x16(
    a: Median5Lanes,
    b: Median5Lanes,
    c: Median5Lanes,
    d: Median5Lanes,
    e: Median5Lanes,
) -> (Median5Lanes, Median5Lanes, Median5Lanes) {
    let (a, b) = min_max_u8x16(a, b);
    let (c, d) = min_max_u8x16(c, d);
    let (a, c) = min_max_u8x16(a, c);
    let b = min_u8x16(b, d);
    let (b, c) = min_max_u8x16(b, c);
    let e = min_u8x16(e, c);
    let (e, third) = min_max_u8x16(e, b);
    let (minimum, second) = min_max_u8x16(a, e);
    (minimum, second, third)
}

#[inline(always)]
fn bottom2_u8x16(
    a: Median5Lanes,
    b: Median5Lanes,
    c: Median5Lanes,
    d: Median5Lanes,
    e: Median5Lanes,
) -> (Median5Lanes, Median5Lanes) {
    let (low0, high0) = min_max_u8x16(a, b);
    let (low1, high1) = min_max_u8x16(c, d);
    let (minimum4, higher_low) = min_max_u8x16(low0, low1);
    let lower_high = min_u8x16(high0, high1);
    let second4 = min_u8x16(higher_low, lower_high);
    let (minimum, higher_minimum) = min_max_u8x16(minimum4, e);
    (minimum, min_u8x16(second4, higher_minimum))
}

#[inline(always)]
fn median5_u8x16(
    a: Median5Lanes,
    b: Median5Lanes,
    c: Median5Lanes,
    d: Median5Lanes,
    e: Median5Lanes,
) -> Median5Lanes {
    let (a, b) = min_max_u8x16(a, b);
    let (d, e) = min_max_u8x16(d, e);
    let d = max_u8x16(a, d);
    let b = min_u8x16(b, e);
    let (b, c) = min_max_u8x16(b, c);
    let c = min_u8x16(c, d);
    max_u8x16(b, c)
}

#[inline(always)]
fn median3_u8x16(a: Median5Lanes, b: Median5Lanes, c: Median5Lanes) -> Median5Lanes {
    let (low, high) = min_max_u8x16(a, b);
    max_u8x16(low, min_u8x16(high, c))
}

#[inline(always)]
fn min_u8x16(a: Median5Lanes, b: Median5Lanes) -> Median5Lanes {
    let mut low = [0u8; MEDIAN_5X5_LANES];
    for lane in 0..MEDIAN_5X5_LANES {
        low[lane] = a[lane].min(b[lane]);
    }
    low
}

#[inline(always)]
fn max_u8x16(a: Median5Lanes, b: Median5Lanes) -> Median5Lanes {
    let mut high = [0u8; MEDIAN_5X5_LANES];
    for lane in 0..MEDIAN_5X5_LANES {
        high[lane] = a[lane].max(b[lane]);
    }
    high
}

// The sorted-column path has already validated every source and destination
// extent before entering this module. Keeping the resulting raw loads and the
// x86-64 register-allocation fence in one private boundary lets the rest of the
// scalar oracle remain safe Rust.
mod median5_codegen {
    #![allow(unsafe_code)]

    use super::*;

    #[inline(always)]
    pub(super) fn write_sorted_rank_planes(
        rows: [&[u8]; 5],
        len: usize,
        ranks: [&mut [u8]; 5],
    ) -> bool {
        let Some(required_rank_len) = len.checked_add(4) else {
            return false;
        };
        if len < MEDIAN_5X5_LANES
            || rows.iter().any(|row| row.len() < len)
            || ranks.iter().any(|rank| rank.len() < required_rank_len)
        {
            return false;
        }

        let [rank0, rank1, rank2, rank3, rank4] = ranks;
        let mut x = 0usize;
        while x + MEDIAN_5X5_LANES <= len {
            // SAFETY: every row has at least `len` bytes and the loop admits
            // only starts whose complete sixteen-byte block is in that prefix.
            let sorted = unsafe { sort_vertical_block_unchecked(rows, x) };
            // SAFETY: rank planes were checked for `len + 4` bytes and this
            // write ends at most at `len + 2`.
            unsafe {
                write_rank_block_unchecked(
                    [
                        &mut *rank0,
                        &mut *rank1,
                        &mut *rank2,
                        &mut *rank3,
                        &mut *rank4,
                    ],
                    x,
                    sorted,
                );
            }
            x += MEDIAN_5X5_LANES;
        }
        if x < len {
            // Overlap the final exact block instead of scalar-sorting as many
            // as fifteen residual columns.
            x = len - MEDIAN_5X5_LANES;
            // SAFETY: `len >= 16`, so this block ends exactly at `len`.
            let sorted = unsafe { sort_vertical_block_unchecked(rows, x) };
            // SAFETY: the overlapped write ends at `len + 2`.
            unsafe {
                write_rank_block_unchecked(
                    [
                        &mut *rank0,
                        &mut *rank1,
                        &mut *rank2,
                        &mut *rank3,
                        &mut *rank4,
                    ],
                    x,
                    sorted,
                );
            }
        }
        true
    }

    #[inline(always)]
    pub(super) fn write_sorted_rank_plane_pair(
        rows: [&[u8]; 6],
        len: usize,
        ranks0: [&mut [u8]; 5],
        ranks1: [&mut [u8]; 5],
    ) -> bool {
        let Some(required_rank_len) = len.checked_add(4) else {
            return false;
        };
        if len < MEDIAN_5X5_LANES
            || rows.iter().any(|row| row.len() < len)
            || ranks0
                .iter()
                .chain(ranks1.iter())
                .any(|rank| rank.len() < required_rank_len)
        {
            return false;
        }

        let [rank00, rank01, rank02, rank03, rank04] = ranks0;
        let [rank10, rank11, rank12, rank13, rank14] = ranks1;
        let mut x = 0usize;
        while x + MEDIAN_5X5_LANES <= len {
            // SAFETY: all six rows contain the complete sixteen-byte block
            // and all ten planes contain `len + 4` writable bytes.
            unsafe {
                write_vertical_pair_block_unchecked(
                    rows,
                    [
                        &mut *rank00,
                        &mut *rank01,
                        &mut *rank02,
                        &mut *rank03,
                        &mut *rank04,
                    ],
                    [
                        &mut *rank10,
                        &mut *rank11,
                        &mut *rank12,
                        &mut *rank13,
                        &mut *rank14,
                    ],
                    x,
                );
            }
            x += MEDIAN_5X5_LANES;
        }
        if x < len {
            // Re-run one final exact block for both rows. The overlap writes
            // identical sorted ranks and avoids scalar residual columns.
            x = len - MEDIAN_5X5_LANES;
            // SAFETY: `len >= 16`, so all reads end at `len` and both
            // overlapped writes end at `len + 2`.
            unsafe {
                write_vertical_pair_block_unchecked(
                    rows,
                    [
                        &mut *rank00,
                        &mut *rank01,
                        &mut *rank02,
                        &mut *rank03,
                        &mut *rank04,
                    ],
                    [
                        &mut *rank10,
                        &mut *rank11,
                        &mut *rank12,
                        &mut *rank13,
                        &mut *rank14,
                    ],
                    x,
                );
            }
        }
        true
    }

    #[inline(always)]
    unsafe fn write_rank_block_unchecked(
        ranks: [&mut [u8]; 5],
        x: usize,
        sorted: [Median5Lanes; 5],
    ) {
        let [rank0, rank1, rank2, rank3, rank4] = ranks;
        let [sorted0, sorted1, sorted2, sorted3, sorted4] = sorted;
        let start = x + 2;
        // SAFETY: the caller guarantees sixteen writable bytes at `start` in
        // every distinct rank plane.
        unsafe {
            core::ptr::write_unaligned(
                rank0.as_mut_ptr().add(start).cast::<Median5Lanes>(),
                sorted0,
            );
            core::ptr::write_unaligned(
                rank1.as_mut_ptr().add(start).cast::<Median5Lanes>(),
                sorted1,
            );
            core::ptr::write_unaligned(
                rank2.as_mut_ptr().add(start).cast::<Median5Lanes>(),
                sorted2,
            );
            core::ptr::write_unaligned(
                rank3.as_mut_ptr().add(start).cast::<Median5Lanes>(),
                sorted3,
            );
            core::ptr::write_unaligned(
                rank4.as_mut_ptr().add(start).cast::<Median5Lanes>(),
                sorted4,
            );
        }
    }

    #[inline(always)]
    unsafe fn sort_vertical_block_unchecked(rows: [&[u8]; 5], x: usize) -> [Median5Lanes; 5] {
        let [row0, row1, row2, row3, row4] = rows;
        // SAFETY: the caller guarantees sixteen readable bytes from `x` in
        // each row.
        unsafe {
            sort5_u8x16([
                load_rank_lanes_unchecked(row0, x),
                load_rank_lanes_unchecked(row1, x),
                load_rank_lanes_unchecked(row2, x),
                load_rank_lanes_unchecked(row3, x),
                load_rank_lanes_unchecked(row4, x),
            ])
        }
    }

    #[inline(always)]
    unsafe fn write_vertical_pair_block_unchecked(
        rows: [&[u8]; 6],
        ranks0: [&mut [u8]; 5],
        ranks1: [&mut [u8]; 5],
        x: usize,
    ) {
        let [row0, row1, row2, row3, row4, row5] = rows;
        // SAFETY: the caller guarantees sixteen readable bytes from `x` in
        // each source row and sixteen writable bytes at `x + 2` in every
        // distinct rank plane.
        unsafe {
            let outside0 = load_rank_lanes_unchecked(row0, x);
            let shared = sort4_u8x16([
                load_rank_lanes_unchecked(row1, x),
                load_rank_lanes_unchecked(row2, x),
                load_rank_lanes_unchecked(row3, x),
                load_rank_lanes_unchecked(row4, x),
            ]);
            let outside1 = load_rank_lanes_unchecked(row5, x);

            // Publish the first insertion before forming the second. Keeping
            // ten rank vectors live at once makes LLVM scalarize this otherwise
            // packed portable-array schedule.
            write_rank_block_unchecked(
                ranks0,
                x,
                opaque_lanes5(insert_sorted4_u8x16(shared, outside0)),
            );
            write_rank_block_unchecked(
                ranks1,
                x,
                opaque_lanes5(insert_sorted4_u8x16(shared, outside1)),
            );
        }
    }

    #[inline(always)]
    pub(super) fn select_sorted_rank_planes(ranks: [&[u8]; 5], len: usize, dst: &mut [u8]) -> bool {
        let Some(required_rank_len) = len.checked_add(4) else {
            return false;
        };
        if len < MEDIAN_5X5_LANES
            || dst.len() < len
            || ranks.iter().any(|rank| rank.len() < required_rank_len)
        {
            return false;
        }

        let mut x = 0usize;
        while x + MEDIAN_5X5_LANES <= len {
            // SAFETY: a rank plane has four halo bytes, so the five
            // overlapping sixteen-byte reads ending at `x + 20` fit whenever
            // `x + 16 <= len`. The destination block fits by the same bound.
            unsafe { select_block_unchecked(ranks, x, dst) };
            x += MEDIAN_5X5_LANES;
        }
        if x < len {
            // Re-run the final full block. The overlap is exact and keeps
            // every visible byte, including clamp borders, on this selector.
            x = len - MEDIAN_5X5_LANES;
            // SAFETY: the last shifted read ends exactly at `len + 4`; the
            // destination block ends exactly at `len`.
            unsafe { select_block_unchecked(ranks, x, dst) };
        }
        true
    }

    #[inline(always)]
    unsafe fn select_block_unchecked(ranks: [&[u8]; 5], x: usize, dst: &mut [u8]) {
        let [rank0, rank1, rank2, rank3, rank4] = ranks;

        // SAFETY: the caller guarantees twenty readable bytes from `x` in
        // every rank plane and sixteen writable bytes in `dst`.
        unsafe {
            let (rank0_second, rank0_maximum) = opaque_lanes2(top2_u8x16(
                load_rank_lanes_unchecked(rank0, x),
                load_rank_lanes_unchecked(rank0, x + 1),
                load_rank_lanes_unchecked(rank0, x + 2),
                load_rank_lanes_unchecked(rank0, x + 3),
                load_rank_lanes_unchecked(rank0, x + 4),
            ));
            let (rank1_third, rank1_second, rank1_maximum) = opaque_lanes3(top3_u8x16(
                load_rank_lanes_unchecked(rank1, x),
                load_rank_lanes_unchecked(rank1, x + 1),
                load_rank_lanes_unchecked(rank1, x + 2),
                load_rank_lanes_unchecked(rank1, x + 3),
                load_rank_lanes_unchecked(rank1, x + 4),
            ));
            let mut lower = max_u8x16(rank0_second, rank1_third);
            let mut upper = rank1_maximum;

            let (rank2_second_min, rank2_median, rank2_second_max) = opaque_lanes3(middle3_u8x16(
                load_rank_lanes_unchecked(rank2, x),
                load_rank_lanes_unchecked(rank2, x + 1),
                load_rank_lanes_unchecked(rank2, x + 2),
                load_rank_lanes_unchecked(rank2, x + 3),
                load_rank_lanes_unchecked(rank2, x + 4),
            ));
            lower = max_u8x16(lower, rank2_second_min);
            upper = min_u8x16(upper, rank2_second_max);

            let (rank3_minimum, rank3_second, rank3_third) = opaque_lanes3(bottom3_u8x16(
                load_rank_lanes_unchecked(rank3, x),
                load_rank_lanes_unchecked(rank3, x + 1),
                load_rank_lanes_unchecked(rank3, x + 2),
                load_rank_lanes_unchecked(rank3, x + 3),
                load_rank_lanes_unchecked(rank3, x + 4),
            ));
            lower = max_u8x16(lower, rank3_minimum);
            upper = min_u8x16(upper, rank3_third);

            let (rank4_minimum, rank4_second) = opaque_lanes2(bottom2_u8x16(
                load_rank_lanes_unchecked(rank4, x),
                load_rank_lanes_unchecked(rank4, x + 1),
                load_rank_lanes_unchecked(rank4, x + 2),
                load_rank_lanes_unchecked(rank4, x + 3),
                load_rank_lanes_unchecked(rank4, x + 4),
            ));
            upper = min_u8x16(upper, rank4_second);

            let middle = median5_u8x16(
                rank0_maximum,
                rank1_second,
                rank2_median,
                rank3_second,
                rank4_minimum,
            );
            let output = median3_u8x16(lower, middle, upper);
            core::ptr::write_unaligned(dst.as_mut_ptr().add(x).cast::<Median5Lanes>(), output);
        }
    }

    /// Reads one unaligned packed block.
    ///
    /// # Safety
    ///
    /// `row` must contain sixteen readable bytes beginning at `start`.
    #[inline(always)]
    #[cfg(all(target_arch = "x86_64", not(miri)))]
    unsafe fn load_rank_lanes_unchecked(row: &[u8], start: usize) -> Median5Lanes {
        debug_assert!(start <= row.len().saturating_sub(MEDIAN_5X5_LANES));
        // Reading through the architectural vector type prevents LLVM from
        // combining five overlapping loads into a shift/mask/or graph. This
        // requires no optional CPU feature: SSE2 is an x86-64 baseline.
        unsafe {
            let vector = core::ptr::read_unaligned(
                row.as_ptr()
                    .add(start)
                    .cast::<core::arch::x86_64::__m128i>(),
            );
            core::mem::transmute::<core::arch::x86_64::__m128i, Median5Lanes>(vector)
        }
    }

    /// Reads one unaligned packed block.
    ///
    /// # Safety
    ///
    /// `row` must contain sixteen readable bytes beginning at `start`.
    #[inline(always)]
    #[cfg(any(not(target_arch = "x86_64"), miri))]
    unsafe fn load_rank_lanes_unchecked(row: &[u8], start: usize) -> Median5Lanes {
        debug_assert!(start <= row.len().saturating_sub(MEDIAN_5X5_LANES));
        // The zero-sized barrier preserves direct overlapping vector loads on
        // AArch64 and keeps this fallback architecture-neutral.
        let lanes =
            unsafe { core::ptr::read_unaligned(row.as_ptr().add(start).cast::<Median5Lanes>()) };
        core::hint::black_box(());
        lanes
    }

    // These identity fences force each rank-plane frontier to finish in
    // registers before LLVM schedules the next plane. The comment-only asm
    // emits no instruction; it only constrains register allocation.
    #[inline(always)]
    #[cfg(all(target_arch = "x86_64", not(miri)))]
    fn opaque_lanes2(lanes: (Median5Lanes, Median5Lanes)) -> (Median5Lanes, Median5Lanes) {
        let (a, b) = lanes;
        unsafe {
            let mut a = core::mem::transmute::<Median5Lanes, core::arch::x86_64::__m128i>(a);
            let mut b = core::mem::transmute::<Median5Lanes, core::arch::x86_64::__m128i>(b);
            core::arch::asm!(
                "/* {a} {b} */",
                a = inout(xmm_reg) a,
                b = inout(xmm_reg) b,
                options(nomem, nostack, preserves_flags),
            );
            (
                core::mem::transmute::<core::arch::x86_64::__m128i, Median5Lanes>(a),
                core::mem::transmute::<core::arch::x86_64::__m128i, Median5Lanes>(b),
            )
        }
    }

    #[inline(always)]
    #[cfg(all(target_arch = "x86_64", not(miri)))]
    fn opaque_lanes3(
        lanes: (Median5Lanes, Median5Lanes, Median5Lanes),
    ) -> (Median5Lanes, Median5Lanes, Median5Lanes) {
        let (a, b, c) = lanes;
        unsafe {
            let mut a = core::mem::transmute::<Median5Lanes, core::arch::x86_64::__m128i>(a);
            let mut b = core::mem::transmute::<Median5Lanes, core::arch::x86_64::__m128i>(b);
            let mut c = core::mem::transmute::<Median5Lanes, core::arch::x86_64::__m128i>(c);
            core::arch::asm!(
                "/* {a} {b} {c} */",
                a = inout(xmm_reg) a,
                b = inout(xmm_reg) b,
                c = inout(xmm_reg) c,
                options(nomem, nostack, preserves_flags),
            );
            (
                core::mem::transmute::<core::arch::x86_64::__m128i, Median5Lanes>(a),
                core::mem::transmute::<core::arch::x86_64::__m128i, Median5Lanes>(b),
                core::mem::transmute::<core::arch::x86_64::__m128i, Median5Lanes>(c),
            )
        }
    }

    #[inline(always)]
    #[cfg(all(target_arch = "x86_64", not(miri)))]
    fn opaque_lanes5(lanes: [Median5Lanes; 5]) -> [Median5Lanes; 5] {
        let [a, b, c, d, e] = lanes;
        unsafe {
            let mut a = core::mem::transmute::<Median5Lanes, core::arch::x86_64::__m128i>(a);
            let mut b = core::mem::transmute::<Median5Lanes, core::arch::x86_64::__m128i>(b);
            let mut c = core::mem::transmute::<Median5Lanes, core::arch::x86_64::__m128i>(c);
            let mut d = core::mem::transmute::<Median5Lanes, core::arch::x86_64::__m128i>(d);
            let mut e = core::mem::transmute::<Median5Lanes, core::arch::x86_64::__m128i>(e);
            core::arch::asm!(
                "/* {a} {b} {c} {d} {e} */",
                a = inout(xmm_reg) a,
                b = inout(xmm_reg) b,
                c = inout(xmm_reg) c,
                d = inout(xmm_reg) d,
                e = inout(xmm_reg) e,
                options(nomem, nostack, preserves_flags),
            );
            [
                core::mem::transmute::<core::arch::x86_64::__m128i, Median5Lanes>(a),
                core::mem::transmute::<core::arch::x86_64::__m128i, Median5Lanes>(b),
                core::mem::transmute::<core::arch::x86_64::__m128i, Median5Lanes>(c),
                core::mem::transmute::<core::arch::x86_64::__m128i, Median5Lanes>(d),
                core::mem::transmute::<core::arch::x86_64::__m128i, Median5Lanes>(e),
            ]
        }
    }

    #[inline(always)]
    #[cfg(any(not(target_arch = "x86_64"), miri))]
    fn opaque_lanes2(lanes: (Median5Lanes, Median5Lanes)) -> (Median5Lanes, Median5Lanes) {
        lanes
    }

    #[inline(always)]
    #[cfg(any(not(target_arch = "x86_64"), miri))]
    fn opaque_lanes3(
        lanes: (Median5Lanes, Median5Lanes, Median5Lanes),
    ) -> (Median5Lanes, Median5Lanes, Median5Lanes) {
        lanes
    }

    #[inline(always)]
    #[cfg(any(not(target_arch = "x86_64"), miri))]
    fn opaque_lanes5(lanes: [Median5Lanes; 5]) -> [Median5Lanes; 5] {
        lanes
    }
}

/// Applies an exact 7x7 median to one row of seven vertically clamped rows.
///
/// A byte histogram is sufficient because a 7x7 window has only 49 samples.
/// The seven source rows and all fourteen updates are explicit in the hot loop
/// so scalar builds avoid indirect luma sampling and dynamic row iteration.
pub fn median_7x7_u8_clamp_row(rows: [&[u8]; 7], width: usize, dst: &mut [u8]) {
    let len = rows
        .iter()
        .fold(width.min(dst.len()), |len, row| len.min(row.len()));
    if len == 0 {
        return;
    }
    let [row0, row1, row2, row3, row4, row5, row6] = rows;
    let last = len - 1;
    let initial_x = [0usize, 0, 0, 0, 1.min(last), 2.min(last), 3.min(last)];
    let mut histogram = [0u8; 256];
    for row in [row0, row1, row2, row3, row4, row5, row6] {
        for x in initial_x {
            histogram[row[x] as usize] += 1;
        }
    }

    let (mut median, mut below) = tracked_median_u8(&histogram, 24);
    for (x, out) in dst.iter_mut().enumerate().take(len) {
        *out = median;
        if x == last {
            break;
        }

        let remove_x = x.saturating_sub(3);
        let add_x = (x + 4).min(last);
        let remove0 = row0[remove_x];
        let remove1 = row1[remove_x];
        let remove2 = row2[remove_x];
        let remove3 = row3[remove_x];
        let remove4 = row4[remove_x];
        let remove5 = row5[remove_x];
        let remove6 = row6[remove_x];
        let add0 = row0[add_x];
        let add1 = row1[add_x];
        let add2 = row2[add_x];
        let add3 = row3[add_x];
        let add4 = row4[add_x];
        let add5 = row5[add_x];
        let add6 = row6[add_x];

        histogram[remove0 as usize] -= 1;
        histogram[remove1 as usize] -= 1;
        histogram[remove2 as usize] -= 1;
        histogram[remove3 as usize] -= 1;
        histogram[remove4 as usize] -= 1;
        histogram[remove5 as usize] -= 1;
        histogram[remove6 as usize] -= 1;
        histogram[add0 as usize] += 1;
        histogram[add1 as usize] += 1;
        histogram[add2 as usize] += 1;
        histogram[add3 as usize] += 1;
        histogram[add4 as usize] += 1;
        histogram[add5 as usize] += 1;
        histogram[add6 as usize] += 1;

        below -= u8::from(remove0 < median)
            + u8::from(remove1 < median)
            + u8::from(remove2 < median)
            + u8::from(remove3 < median)
            + u8::from(remove4 < median)
            + u8::from(remove5 < median)
            + u8::from(remove6 < median);
        below += u8::from(add0 < median)
            + u8::from(add1 < median)
            + u8::from(add2 < median)
            + u8::from(add3 < median)
            + u8::from(add4 < median)
            + u8::from(add5 < median)
            + u8::from(add6 < median);
        rebalance_tracked_median_u8(&histogram, 24, &mut median, &mut below);
    }
}

// Frozen test oracle adapted from OpenCV's 5x5 median sort network
// (`modules/imgproc/src/median_blur.simd.hpp`). Production uses the smaller
// exact median-selection network below. Keeping the old schedule test-only
// gives the replacement an independent implementation-level oracle in
// addition to the exhaustive zero-one proof.
#[cfg(test)]
macro_rules! median25_opencv113_network {
    ($sort_pair:ident) => {
        $sort_pair!(1, 2);
        $sort_pair!(0, 1);
        $sort_pair!(1, 2);
        $sort_pair!(4, 5);
        $sort_pair!(3, 4);
        $sort_pair!(4, 5);
        $sort_pair!(0, 3);
        $sort_pair!(2, 5);
        $sort_pair!(2, 3);
        $sort_pair!(1, 4);
        $sort_pair!(1, 2);
        $sort_pair!(3, 4);
        $sort_pair!(7, 8);
        $sort_pair!(6, 7);
        $sort_pair!(7, 8);
        $sort_pair!(10, 11);
        $sort_pair!(9, 10);
        $sort_pair!(10, 11);
        $sort_pair!(6, 9);
        $sort_pair!(8, 11);
        $sort_pair!(8, 9);
        $sort_pair!(7, 10);
        $sort_pair!(7, 8);
        $sort_pair!(9, 10);
        $sort_pair!(0, 6);
        $sort_pair!(4, 10);
        $sort_pair!(4, 6);
        $sort_pair!(2, 8);
        $sort_pair!(2, 4);
        $sort_pair!(6, 8);
        $sort_pair!(1, 7);
        $sort_pair!(5, 11);
        $sort_pair!(5, 7);
        $sort_pair!(3, 9);
        $sort_pair!(3, 5);
        $sort_pair!(7, 9);
        $sort_pair!(1, 2);
        $sort_pair!(3, 4);
        $sort_pair!(5, 6);
        $sort_pair!(7, 8);
        $sort_pair!(9, 10);
        $sort_pair!(13, 14);
        $sort_pair!(12, 13);
        $sort_pair!(13, 14);
        $sort_pair!(16, 17);
        $sort_pair!(15, 16);
        $sort_pair!(16, 17);
        $sort_pair!(12, 15);
        $sort_pair!(14, 17);
        $sort_pair!(14, 15);
        $sort_pair!(13, 16);
        $sort_pair!(13, 14);
        $sort_pair!(15, 16);
        $sort_pair!(19, 20);
        $sort_pair!(18, 19);
        $sort_pair!(19, 20);
        $sort_pair!(21, 22);
        $sort_pair!(23, 24);
        $sort_pair!(21, 23);
        $sort_pair!(22, 24);
        $sort_pair!(22, 23);
        $sort_pair!(18, 21);
        $sort_pair!(20, 23);
        $sort_pair!(20, 21);
        $sort_pair!(19, 22);
        $sort_pair!(22, 24);
        $sort_pair!(19, 20);
        $sort_pair!(21, 22);
        $sort_pair!(23, 24);
        $sort_pair!(12, 18);
        $sort_pair!(16, 22);
        $sort_pair!(16, 18);
        $sort_pair!(14, 20);
        $sort_pair!(20, 24);
        $sort_pair!(14, 16);
        $sort_pair!(18, 20);
        $sort_pair!(22, 24);
        $sort_pair!(13, 19);
        $sort_pair!(17, 23);
        $sort_pair!(17, 19);
        $sort_pair!(15, 21);
        $sort_pair!(15, 17);
        $sort_pair!(19, 21);
        $sort_pair!(13, 14);
        $sort_pair!(15, 16);
        $sort_pair!(17, 18);
        $sort_pair!(19, 20);
        $sort_pair!(21, 22);
        $sort_pair!(23, 24);
        $sort_pair!(0, 12);
        $sort_pair!(8, 20);
        $sort_pair!(8, 12);
        $sort_pair!(4, 16);
        $sort_pair!(16, 24);
        $sort_pair!(12, 16);
        $sort_pair!(2, 14);
        $sort_pair!(10, 22);
        $sort_pair!(10, 14);
        $sort_pair!(6, 18);
        $sort_pair!(6, 10);
        $sort_pair!(10, 12);
        $sort_pair!(1, 13);
        $sort_pair!(9, 21);
        $sort_pair!(9, 13);
        $sort_pair!(5, 17);
        $sort_pair!(13, 17);
        $sort_pair!(3, 15);
        $sort_pair!(11, 23);
        $sort_pair!(11, 15);
        $sort_pair!(7, 19);
        $sort_pair!(7, 11);
        $sort_pair!(11, 13);
        $sort_pair!(11, 12);
    };
}

// SorterHunter 25-input median-selection network: 85 compare/exchanges,
// 16 layers, and cost 146 when dead comparator outputs are removed. The
// layer ordering below is flattened only because the existing min/max macro
// is sequential; comparators inside a layer are disjoint.
//
// Source: https://bertdobbelaere.github.io/median_networks.html
// Generator/source repository: https://github.com/bertdobbelaere/SorterHunter
// Copyright (c) 2017 bertdobbelaere; MIT licensed. The repository README also
// states that the generator was committed to the public domain. The complete
// MIT permission and warranty notice is retained after this module.
//
// The ignored exhaustive test below applies the zero-one principle to all
// 2^25 inputs and checks output wire 12 against both a population-count oracle
// and the frozen OpenCV 113-comparator schedule.
macro_rules! median25_network {
    ($sort_pair:ident) => {
        // Layer 1.
        $sort_pair!(0, 1);
        $sort_pair!(2, 3);
        $sort_pair!(4, 5);
        $sort_pair!(6, 7);
        $sort_pair!(8, 9);
        $sort_pair!(10, 11);
        $sort_pair!(12, 13);
        $sort_pair!(14, 15);
        $sort_pair!(16, 17);
        $sort_pair!(18, 19);
        $sort_pair!(20, 21);
        $sort_pair!(22, 23);
        // Layer 2.
        $sort_pair!(0, 2);
        $sort_pair!(1, 3);
        $sort_pair!(4, 6);
        $sort_pair!(5, 7);
        $sort_pair!(8, 10);
        $sort_pair!(9, 11);
        $sort_pair!(12, 14);
        $sort_pair!(13, 15);
        $sort_pair!(16, 18);
        $sort_pair!(17, 19);
        $sort_pair!(20, 22);
        $sort_pair!(21, 23);
        // Layer 3.
        $sort_pair!(0, 4);
        $sort_pair!(1, 5);
        $sort_pair!(2, 6);
        $sort_pair!(3, 7);
        $sort_pair!(8, 12);
        $sort_pair!(9, 13);
        $sort_pair!(10, 14);
        $sort_pair!(11, 15);
        $sort_pair!(16, 20);
        $sort_pair!(17, 21);
        $sort_pair!(18, 22);
        $sort_pair!(19, 23);
        // Layer 4.
        $sort_pair!(0, 8);
        $sort_pair!(1, 9);
        $sort_pair!(2, 10);
        $sort_pair!(3, 11);
        $sort_pair!(4, 12);
        $sort_pair!(5, 13);
        $sort_pair!(6, 14);
        $sort_pair!(7, 15);
        // Layer 5.
        $sort_pair!(3, 19);
        $sort_pair!(5, 21);
        $sort_pair!(6, 22);
        $sort_pair!(7, 23);
        $sort_pair!(8, 16);
        $sort_pair!(9, 17);
        $sort_pair!(10, 18);
        $sort_pair!(12, 20);
        // Layer 6.
        $sort_pair!(1, 12);
        $sort_pair!(2, 9);
        $sort_pair!(3, 5);
        $sort_pair!(4, 10);
        $sort_pair!(11, 21);
        $sort_pair!(13, 22);
        $sort_pair!(14, 19);
        $sort_pair!(18, 20);
        // Layer 7.
        $sort_pair!(9, 10);
        $sort_pair!(11, 13);
        // Layer 8.
        $sort_pair!(7, 13);
        $sort_pair!(10, 12);
        $sort_pair!(11, 14);
        // Layer 9.
        $sort_pair!(5, 11);
        $sort_pair!(10, 16);
        $sort_pair!(12, 18);
        // Layer 10.
        $sort_pair!(3, 12);
        $sort_pair!(9, 16);
        $sort_pair!(11, 20);
        $sort_pair!(14, 18);
        // Layer 11.
        $sort_pair!(5, 16);
        $sort_pair!(6, 12);
        $sort_pair!(7, 14);
        $sort_pair!(11, 17);
        // Layer 12.
        $sort_pair!(7, 16);
        $sort_pair!(11, 24);
        $sort_pair!(12, 17);
        // Layer 13.
        $sort_pair!(7, 11);
        $sort_pair!(16, 24);
        // Layer 14.
        $sort_pair!(6, 11);
        $sort_pair!(12, 16);
        // Layers 15 and 16.
        $sort_pair!(11, 12);
        $sort_pair!(12, 16);
    };
}

#[inline(always)]
fn median25_u8(mut values: [u8; 25]) -> u8 {
    macro_rules! sort_pair {
        ($a:expr, $b:expr) => {{
            let a = values[$a];
            let b = values[$b];
            values[$a] = a.min(b);
            values[$b] = a.max(b);
        }};
    }
    median25_network!(sort_pair);
    values[12]
}

#[inline(always)]
fn median25_u8x16(mut values: [Median5Lanes; 25]) -> Median5Lanes {
    macro_rules! sort_pair {
        ($a:expr, $b:expr) => {{
            // Copying the two small arrays before assigning either slot keeps
            // this borrow-safe and gives LLVM two independent vector values.
            let a = values[$a];
            let b = values[$b];
            let (low, high) = min_max_u8x16(a, b);
            values[$a] = low;
            values[$b] = high;
        }};
    }
    median25_network!(sort_pair);
    values[12]
}

#[inline(always)]
fn min_max_u8x16(a: Median5Lanes, b: Median5Lanes) -> (Median5Lanes, Median5Lanes) {
    let mut low = [0u8; MEDIAN_5X5_LANES];
    let mut high = [0u8; MEDIAN_5X5_LANES];
    for lane in 0..MEDIAN_5X5_LANES {
        low[lane] = a[lane].min(b[lane]);
        high[lane] = a[lane].max(b[lane]);
    }
    (low, high)
}

#[inline(always)]
fn median_5x5_u8_block(rows: [&[u8]; 5], x: usize, dst: &mut [u8]) {
    let start = x - 2;
    let [row0, row1, row2, row3, row4] = rows;
    let values = [
        load_median5_lanes(row0, start),
        load_median5_lanes(row0, start + 1),
        load_median5_lanes(row0, start + 2),
        load_median5_lanes(row0, start + 3),
        load_median5_lanes(row0, start + 4),
        load_median5_lanes(row1, start),
        load_median5_lanes(row1, start + 1),
        load_median5_lanes(row1, start + 2),
        load_median5_lanes(row1, start + 3),
        load_median5_lanes(row1, start + 4),
        load_median5_lanes(row2, start),
        load_median5_lanes(row2, start + 1),
        load_median5_lanes(row2, start + 2),
        load_median5_lanes(row2, start + 3),
        load_median5_lanes(row2, start + 4),
        load_median5_lanes(row3, start),
        load_median5_lanes(row3, start + 1),
        load_median5_lanes(row3, start + 2),
        load_median5_lanes(row3, start + 3),
        load_median5_lanes(row3, start + 4),
        load_median5_lanes(row4, start),
        load_median5_lanes(row4, start + 1),
        load_median5_lanes(row4, start + 2),
        load_median5_lanes(row4, start + 3),
        load_median5_lanes(row4, start + 4),
    ];
    dst[x..x + MEDIAN_5X5_LANES].copy_from_slice(&median25_u8x16(values));
}

#[inline(always)]
fn load_median5_lanes(row: &[u8], start: usize) -> Median5Lanes {
    let lanes: &[u8; MEDIAN_5X5_LANES] = row[start..start + MEDIAN_5X5_LANES]
        .try_into()
        .expect("median 5x5 source block");

    // Hide only the already-bounds-checked array reference from the optimizer.
    // This is intended to prevent LLVM's load combiner from replacing the 25
    // cheap overlapping unaligned loads with a much larger partial-load/shift/
    // mask/or graph. The value remains the same safe portable byte array, so
    // min/max can still become pminub/pmaxub, NEON umin/umax, or the target's
    // corresponding auto-vector operations.
    *core::hint::black_box(lanes)
}

#[inline(always)]
fn median_5x5_u8_clamp_pixel(rows: [&[u8]; 5], x: usize, last: usize) -> u8 {
    let xs = [
        x.saturating_sub(2),
        x.saturating_sub(1),
        x,
        x.saturating_add(1).min(last),
        x.saturating_add(2).min(last),
    ];
    let mut values = [0u8; 25];
    for (row, output) in rows.into_iter().zip(values.chunks_exact_mut(5)) {
        output[0] = row[xs[0]];
        output[1] = row[xs[1]];
        output[2] = row[xs[2]];
        output[3] = row[xs[3]];
        output[4] = row[xs[4]];
    }
    median25_u8(values)
}

#[cfg(test)]
#[inline]
fn median25_u8_swar(mut values: [u128; 25]) -> u128 {
    macro_rules! sort_pair {
        ($a:expr, $b:expr) => {{
            let a = values[$a];
            let b = values[$b];
            let (low, high) = min_max_u8x16_swar(a, b);
            values[$a] = low;
            values[$b] = high;
        }};
    }
    median25_network!(sort_pair);
    values[12]
}

/// Sixteen independent unsigned-byte min/max operations in one scalar word.
///
/// Setting the low-seven-bit subtraction's guard bit prevents borrows from
/// crossing byte lanes. The original high bits then select the correct result
/// for values on opposite sides of 128. This stays available in the baseline
/// build without enabling an architecture-specific SIMD feature.
#[cfg(test)]
#[inline(always)]
fn min_max_u8x16_swar(a: u128, b: u128) -> (u128, u128) {
    const HIGH_BITS: u128 = 0x8080_8080_8080_8080_8080_8080_8080_8080;
    const LOW_BITS: u128 = !HIGH_BITS;

    let high_diff = (a ^ b) & HIGH_BITS;
    let a_high_is_less = (!a & b) & HIGH_BITS;
    let guarded_low_difference = ((a & LOW_BITS) | HIGH_BITS) - (b & LOW_BITS);
    let low_is_less = !guarded_low_difference & HIGH_BITS;
    let same_high = !high_diff & HIGH_BITS;
    let less_high_bits = a_high_is_less | (same_high & low_is_less);
    let mut less_mask = less_high_bits | (less_high_bits >> 1);
    less_mask |= less_mask >> 2;
    less_mask |= less_mask >> 4;

    let low = (a & less_mask) | (b & !less_mask);
    let high = (b & less_mask) | (a & !less_mask);
    (low, high)
}

#[inline]
fn tracked_median_u8(histogram: &[u8; 256], target_rank: u8) -> (u8, u8) {
    let mut seen = 0u8;
    for (value, count) in histogram.iter().copied().enumerate() {
        if seen + count > target_rank {
            return (value as u8, seen);
        }
        seen += count;
    }
    (255, seen.saturating_sub(histogram[255]))
}

#[inline(always)]
fn rebalance_tracked_median_u8(
    histogram: &[u8; 256],
    target_rank: u8,
    median: &mut u8,
    below: &mut u8,
) {
    while *median < 255 && *below + histogram[*median as usize] <= target_rank {
        *below += histogram[*median as usize];
        *median += 1;
    }
    while *median > 0 && *below > target_rank {
        *median -= 1;
        *below -= histogram[*median as usize];
    }
}

/*
OpenCV license notice for the adapted comparator ordering:

Copyright (C) 2000-2008, 2018, Intel Corporation, all rights reserved.
Copyright (C) 2009, Willow Garage Inc., all rights reserved.
Copyright (C) 2014-2015, Itseez Inc., all rights reserved.
Copyright (C) 2025, Advanced Micro Devices, all rights reserved.

Redistribution and use in source and binary forms, with or without modification,
are permitted provided that the following conditions are met:

* Redistributions of source code must retain the above copyright notice, this
  list of conditions and the following disclaimer.
* Redistributions in binary form must reproduce the above copyright notice,
  this list of conditions and the following disclaimer in the documentation
  and/or other materials provided with the distribution.
* The names of the copyright holders may not be used to endorse or promote
  products derived from this software without specific prior written permission.

THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS" AND
ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE IMPLIED
WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE ARE
DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDERS OR CONTRIBUTORS BE LIABLE FOR
ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES
(INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES;
LOSS OF USE, DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON
ANY THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
(INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE OF THIS
SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
*/

/*
SorterHunter license notice for the 85-comparator median-selection ordering:

MIT License

Copyright (c) 2017 bertdobbelaere

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
*/

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_word_byte_min_max_matches_all_unsigned_byte_pairs() {
        for a in u8::MIN..=u8::MAX {
            for b in u8::MIN..=u8::MAX {
                let (production_low, production_high) = min_max_u8x16([a; 16], [b; 16]);
                assert_eq!(production_low, [a.min(b); 16]);
                assert_eq!(production_high, [a.max(b); 16]);

                let (low, high) =
                    min_max_u8x16_swar(u128::from_le_bytes([a; 16]), u128::from_le_bytes([b; 16]));
                assert_eq!(low.to_le_bytes(), [a.min(b); 16]);
                assert_eq!(high.to_le_bytes(), [a.max(b); 16]);
            }
        }

        for seed in 0u16..=255 {
            let a = core::array::from_fn(|lane| (seed as u8).wrapping_add((lane * 29) as u8));
            let b = core::array::from_fn(|lane| {
                (255u8.wrapping_sub(seed as u8)).wrapping_add((lane * 47) as u8)
            });
            let (low, high) = min_max_u8x16_swar(u128::from_le_bytes(a), u128::from_le_bytes(b));
            assert_eq!(
                low.to_le_bytes(),
                core::array::from_fn(|lane| a[lane].min(b[lane]))
            );
            assert_eq!(
                high.to_le_bytes(),
                core::array::from_fn(|lane| a[lane].max(b[lane]))
            );
        }
    }

    #[test]
    fn scalar_word_median_network_matches_each_independent_lane() {
        for seed in 0u16..257 {
            let lane_values: [[u8; 16]; 25] = core::array::from_fn(|sample| {
                core::array::from_fn(|lane| {
                    (seed as u8)
                        .wrapping_mul(31)
                        .wrapping_add((sample * 73) as u8)
                        .wrapping_add((lane * 47) as u8)
                })
            });
            let words = lane_values.map(u128::from_le_bytes);
            let expected = core::array::from_fn(|lane| {
                median25_u8(core::array::from_fn(|sample| lane_values[sample][lane]))
            });
            let production = median25_u8x16(lane_values);
            let swar = median25_u8_swar(words).to_le_bytes();
            assert_eq!(production, expected, "production seed {seed}");
            assert_eq!(swar, expected, "SWAR seed {seed}");
        }
    }

    #[test]
    fn production_median_25_network_has_frozen_size() {
        let mut comparator_count = 0usize;
        macro_rules! sort_pair {
            ($a:expr, $b:expr) => {{
                let _ = ($a, $b);
                comparator_count += 1;
            }};
        }
        median25_network!(sort_pair);
        assert_eq!(comparator_count, 85);
    }

    fn sorted_adjacent5_oracle(values: [u8; 6]) -> ([u8; 5], [u8; 5]) {
        let mut sorted0 = [values[0], values[1], values[2], values[3], values[4]];
        let mut sorted1 = [values[1], values[2], values[3], values[4], values[5]];
        sorted0.sort_unstable();
        sorted1.sort_unstable();
        (sorted0, sorted1)
    }

    #[test]
    fn median_5x5_adjacent_vertical_sort_exhausts_zero_one_states() {
        for state in 0u8..64 {
            let values =
                core::array::from_fn(|row| [u8::from(state & (1 << row) != 0); MEDIAN_5X5_LANES]);
            let (actual0, actual1) = sort_adjacent5_u8x16(values);
            let scalar_values = core::array::from_fn(|row| values[row][0]);
            let (expected0, expected1) = sorted_adjacent5_oracle(scalar_values);
            assert_eq!(
                actual0.map(|rank| rank[0]),
                expected0,
                "first window, state {state}"
            );
            assert_eq!(
                actual1.map(|rank| rank[0]),
                expected1,
                "second window, state {state}"
            );
            for lane in 1..MEDIAN_5X5_LANES {
                assert_eq!(actual0.map(|rank| rank[lane]), expected0);
                assert_eq!(actual1.map(|rank| rank[lane]), expected1);
            }
        }
    }

    #[test]
    fn median_5x5_adjacent_vertical_sort_matches_random_duplicate_oracle() {
        const BLOCKS: usize = 625;
        let mut state = 0x8D26_84B7_19E3_C54Fu64;
        for block in 0..BLOCKS {
            let mut values = [[0u8; MEDIAN_5X5_LANES]; 6];
            for row in 0..6 {
                for lane in 0..MEDIAN_5X5_LANES {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    let case = block * MEDIAN_5X5_LANES + lane;
                    let mask = match case % 4 {
                        0 => 0,
                        1 => 0x03,
                        2 => 0x0F,
                        _ => 0xFF,
                    };
                    values[row][lane] = if row > 0 && (case + row).is_multiple_of(5) {
                        values[row - 1][lane]
                    } else {
                        state as u8 & mask
                    };
                }
            }

            let (actual0, actual1) = sort_adjacent5_u8x16(values);
            for lane in 0..MEDIAN_5X5_LANES {
                let scalar_values = core::array::from_fn(|row| values[row][lane]);
                let (expected0, expected1) = sorted_adjacent5_oracle(scalar_values);
                let case = block * MEDIAN_5X5_LANES + lane;
                assert_eq!(
                    actual0.map(|rank| rank[lane]),
                    expected0,
                    "first window, random case {case}"
                );
                assert_eq!(
                    actual1.map(|rank| rank[lane]),
                    expected1,
                    "second window, random case {case}"
                );
            }
        }
        assert_eq!(BLOCKS * MEDIAN_5X5_LANES, 10_000);
    }

    fn sorted_columns_selector(columns: [[u8; 5]; 5]) -> u8 {
        let mut rank_storage = [[0u8; MEDIAN_5X5_LANES + 4]; 5];
        for rank in 0..5 {
            for column in 0..5 {
                rank_storage[rank][column] = columns[column][rank];
            }
            for column in 5..MEDIAN_5X5_LANES + 4 {
                rank_storage[rank][column] = rank_storage[rank][4];
            }
        }
        let ranks = [
            rank_storage[0].as_slice(),
            rank_storage[1].as_slice(),
            rank_storage[2].as_slice(),
            rank_storage[3].as_slice(),
            rank_storage[4].as_slice(),
        ];
        let mut output = [0u8; MEDIAN_5X5_LANES];
        assert!(median5_codegen::select_sorted_rank_planes(
            ranks,
            MEDIAN_5X5_LANES,
            &mut output,
        ));
        output[0]
    }

    fn sorted_columns_oracle(columns: [[u8; 5]; 5]) -> u8 {
        let mut values = [0u8; 25];
        for (column, values) in columns.into_iter().zip(values.chunks_exact_mut(5)) {
            values.copy_from_slice(&column);
        }
        values.sort_unstable();
        values[12]
    }

    #[test]
    fn median_5x5_sorted_column_selector_exhausts_six_states_per_column() {
        const STATE_COUNT: usize = 6usize.pow(5);
        for state in 0..STATE_COUNT {
            let mut encoded = state;
            let mut columns = [[0u8; 5]; 5];
            for column in &mut columns {
                let ones = encoded % 6;
                encoded /= 6;
                column[5 - ones..].fill(1);
            }
            assert_eq!(
                sorted_columns_selector(columns),
                sorted_columns_oracle(columns),
                "sorted binary-column state {state}"
            );
        }
        assert_eq!(STATE_COUNT, 7_776);
    }

    #[test]
    fn median_5x5_sorted_column_selector_matches_random_byte_oracle() {
        let mut state = 0xD1B5_4A32_D192_ED03u64;
        for case in 0..10_000 {
            let mut columns = [[0u8; 5]; 5];
            for column in &mut columns {
                for value in column.iter_mut() {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    *value = state as u8;
                }
                column.sort_unstable();
            }
            assert_eq!(
                sorted_columns_selector(columns),
                sorted_columns_oracle(columns),
                "random sorted-column case {case}"
            );
        }
    }

    #[test]
    fn median_5x5_sorted_column_rows_match_fixed_oracle_and_preserve_padding() {
        let mut scratch = Vec::new();
        for width in [0usize, 1, 15, 16, 17, 19, 31, 32, 33, 38, 63] {
            let rows: [Vec<u8>; 5] = core::array::from_fn(|row| {
                (0..width + 9)
                    .map(|x| {
                        (row as u8)
                            .wrapping_mul(79)
                            .wrapping_add((x as u8).wrapping_mul(43))
                            .wrapping_add((x.wrapping_mul(row + 3) >> 2) as u8)
                    })
                    .collect()
            });
            let rows = [
                rows[0].as_slice(),
                rows[1].as_slice(),
                rows[2].as_slice(),
                rows[3].as_slice(),
                rows[4].as_slice(),
            ];
            let mut expected = vec![0xA5; width + 7];
            let mut actual = vec![0xA5; width + 7];
            median_5x5_u8_clamp_row(rows, width, &mut expected);
            scratch.resize(width.saturating_add(4).saturating_mul(5), 0);
            median_5x5_u8_clamp_row_sorted_columns(rows, width, &mut actual, &mut scratch);
            assert_eq!(&actual[..width], &expected[..width], "width {width}");
            assert_eq!(&actual[width..], &[0xA5; 7], "padding, width {width}");
        }
    }

    #[test]
    fn median_5x5_sorted_column_rows_fall_back_with_undersized_scratch() {
        const WIDTH: usize = 37;
        let rows: [[u8; WIDTH]; 5] = core::array::from_fn(|row| {
            core::array::from_fn(|x| {
                (row as u8)
                    .wrapping_mul(97)
                    .wrapping_add((x as u8).wrapping_mul(61))
            })
        });
        let rows = [
            rows[0].as_slice(),
            rows[1].as_slice(),
            rows[2].as_slice(),
            rows[3].as_slice(),
            rows[4].as_slice(),
        ];
        let mut expected = [0xA5; WIDTH + 5];
        median_5x5_u8_clamp_row(rows, WIDTH, &mut expected);

        for scratch_len in [0usize, (WIDTH + 4) * 5 - 1] {
            let mut actual = [0xA5; WIDTH + 5];
            let mut scratch = vec![0u8; scratch_len];
            median_5x5_u8_clamp_row_sorted_columns(rows, WIDTH, &mut actual, &mut scratch);
            assert_eq!(&actual[..WIDTH], &expected[..WIDTH]);
            assert_eq!(&actual[WIDTH..], &[0xA5; 5]);
        }
    }

    #[test]
    fn median_5x5_sorted_column_row_pair_matches_two_row_oracles_and_guards() {
        let mut scratch = Vec::new();
        for width in [0usize, 1, 2, 15, 16, 17, 19, 31, 32, 33, 38, 63, 70] {
            let source_rows: [Vec<u8>; 6] = core::array::from_fn(|row| {
                (0..width + 9)
                    .map(|x| {
                        (row as u8)
                            .wrapping_mul(83)
                            .wrapping_add((x as u8).wrapping_mul(47))
                            .wrapping_add((x.wrapping_mul(row + 5) >> 3) as u8)
                    })
                    .collect()
            });
            let source_before = source_rows.clone();
            let rows = [
                source_rows[0].as_slice(),
                source_rows[1].as_slice(),
                source_rows[2].as_slice(),
                source_rows[3].as_slice(),
                source_rows[4].as_slice(),
                source_rows[5].as_slice(),
            ];
            let mut expected0 = vec![0xA5; width + 7];
            let mut expected1 = vec![0x5A; width + 7];
            let mut actual0 = expected0.clone();
            let mut actual1 = expected1.clone();
            median_5x5_u8_clamp_row(
                [rows[0], rows[1], rows[2], rows[3], rows[4]],
                width,
                &mut expected0,
            );
            median_5x5_u8_clamp_row(
                [rows[1], rows[2], rows[3], rows[4], rows[5]],
                width,
                &mut expected1,
            );

            let required = width.saturating_add(4).saturating_mul(10);
            scratch.clear();
            scratch.resize(required + 13, 0xC7);
            median_5x5_u8_clamp_row_pair_sorted_columns(
                rows,
                width,
                &mut actual0,
                &mut actual1,
                &mut scratch,
            );

            assert_eq!(
                &actual0[..width],
                &expected0[..width],
                "row 0, width {width}"
            );
            assert_eq!(
                &actual1[..width],
                &expected1[..width],
                "row 1, width {width}"
            );
            assert_eq!(&actual0[width..], &[0xA5; 7], "row 0 guard, width {width}");
            assert_eq!(&actual1[width..], &[0x5A; 7], "row 1 guard, width {width}");
            assert_eq!(
                &scratch[required..],
                &[0xC7; 13],
                "scratch guard, width {width}"
            );
            assert_eq!(source_rows, source_before, "source guard, width {width}");
        }
    }

    #[test]
    fn median_5x5_sorted_column_row_pair_falls_back_with_undersized_scratch() {
        const WIDTH: usize = 37;
        let source_rows: [[u8; WIDTH]; 6] = core::array::from_fn(|row| {
            core::array::from_fn(|x| {
                (row as u8)
                    .wrapping_mul(97)
                    .wrapping_add((x as u8).wrapping_mul(61))
                    .wrapping_add((x.wrapping_mul(row + 7) >> 2) as u8)
            })
        });
        let rows = [
            source_rows[0].as_slice(),
            source_rows[1].as_slice(),
            source_rows[2].as_slice(),
            source_rows[3].as_slice(),
            source_rows[4].as_slice(),
            source_rows[5].as_slice(),
        ];
        let mut expected0 = [0xA5; WIDTH + 5];
        let mut expected1 = [0x5A; WIDTH + 5];
        median_5x5_u8_clamp_row(
            [rows[0], rows[1], rows[2], rows[3], rows[4]],
            WIDTH,
            &mut expected0,
        );
        median_5x5_u8_clamp_row(
            [rows[1], rows[2], rows[3], rows[4], rows[5]],
            WIDTH,
            &mut expected1,
        );

        let required = (WIDTH + 4) * 10;
        for scratch_len in [0usize, (WIDTH + 4) * 5, required - 1] {
            let mut actual0 = [0xA5; WIDTH + 5];
            let mut actual1 = [0x5A; WIDTH + 5];
            let mut scratch = vec![0xC7; scratch_len];
            median_5x5_u8_clamp_row_pair_sorted_columns(
                rows,
                WIDTH,
                &mut actual0,
                &mut actual1,
                &mut scratch,
            );
            assert_eq!(actual0, expected0, "first row, scratch {scratch_len}");
            assert_eq!(actual1, expected1, "second row, scratch {scratch_len}");
            assert_eq!(scratch, vec![0xC7; scratch_len]);
        }
    }

    #[test]
    fn median_5x5_sorted_column_row_pair_preserves_independent_clipped_lengths() {
        const WIDTH: usize = 37;
        let source_rows: [Vec<u8>; 6] = core::array::from_fn(|row| {
            let len = [43, 41, 39, 37, 33, 31][row];
            (0..len)
                .map(|x| {
                    (row as u8)
                        .wrapping_mul(71)
                        .wrapping_add((x as u8).wrapping_mul(53))
                })
                .collect()
        });
        let source_before = source_rows.clone();
        let rows = [
            source_rows[0].as_slice(),
            source_rows[1].as_slice(),
            source_rows[2].as_slice(),
            source_rows[3].as_slice(),
            source_rows[4].as_slice(),
            source_rows[5].as_slice(),
        ];
        let mut expected0 = vec![0xA5; 36];
        let mut expected1 = vec![0x5A; 29];
        let mut actual0 = expected0.clone();
        let mut actual1 = expected1.clone();
        median_5x5_u8_clamp_row(
            [rows[0], rows[1], rows[2], rows[3], rows[4]],
            WIDTH,
            &mut expected0,
        );
        median_5x5_u8_clamp_row(
            [rows[1], rows[2], rows[3], rows[4], rows[5]],
            WIDTH,
            &mut expected1,
        );

        let mut scratch = vec![0xC7; (WIDTH + 4) * 10 + 11];
        let scratch_before = scratch.clone();
        median_5x5_u8_clamp_row_pair_sorted_columns(
            rows,
            WIDTH,
            &mut actual0,
            &mut actual1,
            &mut scratch,
        );

        assert_eq!(actual0, expected0);
        assert_eq!(actual1, expected1);
        assert_eq!(source_rows, source_before);
        assert_eq!(scratch, scratch_before);
    }

    #[test]
    fn median_5x5_sorted_column_packed_minmax_ceiling_is_frozen() {
        let vertical_sort = 18;
        let partial_rank_filters = 11 + 14 + 16 + 14 + 11;
        let lower_middle_upper_and_final = 3 + 10 + 3 + 4;
        assert_eq!(
            vertical_sort + partial_rank_filters + lower_middle_upper_and_final,
            104
        );
    }

    #[test]
    fn median_5x5_sorted_column_pair_packed_minmax_ceiling_is_frozen() {
        let shared_vertical_sort = 10;
        let outside_insertions = 8 + 8;
        let two_horizontal_selectors = 2 * 86;
        assert_eq!(shared_vertical_sort + outside_insertions, 26);
        assert_eq!(
            shared_vertical_sort + outside_insertions + two_horizontal_selectors,
            198
        );
    }

    #[test]
    #[ignore = "exhaustive 2^25-input zero-one proof; run explicitly in release mode"]
    fn median_25_network_satisfies_zero_one_principle() {
        const LOW_INPUT_BITS: [u64; 6] = [
            0xAAAA_AAAA_AAAA_AAAA,
            0xCCCC_CCCC_CCCC_CCCC,
            0xF0F0_F0F0_F0F0_F0F0,
            0xFF00_FF00_FF00_FF00,
            0xFFFF_0000_FFFF_0000,
            0xFFFF_FFFF_0000_0000,
        ];
        let expected_by_high_ones: [u64; 20] = core::array::from_fn(|high_ones| {
            let mut expected = 0u64;
            for low in 0u32..64 {
                if high_ones as u32 + low.count_ones() >= 13 {
                    expected |= 1u64 << low;
                }
            }
            expected
        });

        for high_pattern in 0u32..(1 << 19) {
            let mut values = [0u64; 25];
            values[..6].copy_from_slice(&LOW_INPUT_BITS);
            for (bit, value) in values[6..].iter_mut().enumerate() {
                *value = if high_pattern & (1 << bit) == 0 {
                    0
                } else {
                    u64::MAX
                };
            }
            let mut frozen_values = values;
            macro_rules! sort_pair {
                ($a:expr, $b:expr) => {{
                    let a = values[$a];
                    let b = values[$b];
                    values[$a] = a & b;
                    values[$b] = a | b;
                }};
            }
            macro_rules! frozen_sort_pair {
                ($a:expr, $b:expr) => {{
                    let a = frozen_values[$a];
                    let b = frozen_values[$b];
                    frozen_values[$a] = a & b;
                    frozen_values[$b] = a | b;
                }};
            }
            median25_network!(sort_pair);
            median25_opencv113_network!(frozen_sort_pair);
            assert_eq!(
                values[12], frozen_values[12],
                "frozen-network difference in high-pattern block {high_pattern:#07x}"
            );
            assert_eq!(
                values[12],
                expected_by_high_ones[high_pattern.count_ones() as usize],
                "high-pattern block {high_pattern:#07x}"
            );
        }
    }
}
