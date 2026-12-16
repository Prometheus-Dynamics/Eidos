//! Row-band execution and weighted work splitting for `no_std` and `std` targets.
//!
//! Computer-vision operations whose rows are independent (or need only a
//! read-only halo, such as 3×3 Sobel, Otsu histogram + threshold, and FAST
//! corner detection) can partition `0..height` across any number of homogeneous
//! or heterogeneous execution units through [`BandExecutor`]:
//!
//! - Single-core systems use [`InlineExecutor`] (zero overhead, no allocation).
//! - Bare-metal multi-core MCUs (dual-core symmetric, quad-core, or mixed
//!   HP/LP cores) implement [`BandExecutor`] on top of their platform's core
//!   wakeup / FIFO / mailbox primitive using [`for_each_weighted_band`] and
//!   [`for_each_weighted_band_mut`] to split row ranges and mutable output
//!   slices with zero heap allocation and zero `unsafe`.
//! - Hosted `std` environments can use [`ScopedThreadExecutor`] (available with
//!   the `std` feature) or wrap an existing thread pool.

use core::ops::Range;

/// Rounds `total_rows * cum_weight / weight_sum` to the nearest row, staying
/// in 32-bit arithmetic whenever it fits so 32-bit MCUs avoid 64/128-bit
/// division helpers.
#[inline]
fn scale_rows(total_rows: usize, cum_weight: u64, weight_sum: u64) -> usize {
    if total_rows <= u32::MAX as usize && weight_sum <= u32::MAX as u64 {
        let rows32 = total_rows as u32;
        let cum32 = cum_weight as u32;
        let sum32 = weight_sum as u32;
        if let Some(num) = rows32
            .checked_mul(cum32)
            .and_then(|p| p.checked_add(sum32 / 2))
        {
            return (num / sum32) as usize;
        }
    }
    if let Some(num) = (total_rows as u64)
        .checked_mul(cum_weight)
        .and_then(|p| p.checked_add(weight_sum / 2))
    {
        return (num / weight_sum) as usize;
    }
    let rows128 = total_rows as u128;
    let cum128 = cum_weight as u128;
    let sum128 = weight_sum as u128;
    ((rows128 * cum128 + sum128 / 2) / sum128) as usize
}

/// Partitions `0..total_rows` into contiguous, disjoint, non-empty row bands
/// proportional to `weights`, calling `f(band_index, y_range)` in strictly
/// increasing row order.
///
/// Works for any number of symmetric (`&[1, 1]`, `&[1, 1, 1, 1]`) or
/// heterogeneous (`&[9, 1]`, `&[4, 4, 1]`) execution units with zero heap
/// allocation:
///
/// - If `total_rows == 0`, `f` is not called.
/// - If `weights` is empty or sums to zero, `f` is called once with `(0, 0..total_rows)`.
/// - Zero-weight entries and bands that round to zero rows (e.g. when
///   `total_rows < weights.len()`) are skipped so `band_index` is always dense
///   (`0, 1, ...`) and every emitted range is non-empty.
pub fn for_each_weighted_band(
    total_rows: usize,
    weights: &[u32],
    mut f: impl FnMut(usize, Range<usize>),
) {
    if total_rows == 0 {
        return;
    }
    let weight_sum: u64 = weights.iter().map(|&w| u64::from(w)).sum();
    if weight_sum == 0 {
        f(0, 0..total_rows);
        return;
    }

    let mut cum_weight = 0u64;
    let mut start = 0usize;
    let mut band_index = 0usize;
    for &w in weights {
        if w == 0 || start >= total_rows {
            continue;
        }
        cum_weight += u64::from(w);
        let end = if cum_weight == weight_sum {
            total_rows
        } else {
            scale_rows(total_rows, cum_weight, weight_sum).min(total_rows)
        };
        if end > start {
            f(band_index, start..end);
            band_index += 1;
            start = end;
        }
    }
}

/// Partitions `0..total_rows` and a row-major mutable output buffer `dst`
/// (`dst_stride` bytes per row) into disjoint non-empty row bands proportional
/// to `weights`, calling `f(band_index, y_range, dst_band)` in strictly
/// increasing row order.
///
/// Uses safe [`slice::split_at_mut`] with zero heap allocation so N workers can
/// write their row bands concurrently without locking or `unsafe`.
pub fn for_each_weighted_band_mut<'a>(
    total_rows: usize,
    dst_stride: usize,
    dst: &'a mut [u8],
    weights: &[u32],
    mut f: impl FnMut(usize, Range<usize>, &'a mut [u8]),
) {
    let mut remaining = dst;
    for_each_weighted_band(total_rows, weights, |band_index, range| {
        let rows = range.end - range.start;
        let slice = core::mem::take(&mut remaining);
        let take = rows.saturating_mul(dst_stride).min(slice.len());
        let (band, rest) = slice.split_at_mut(take);
        remaining = rest;
        f(band_index, range, band);
    });
}

/// Platform-agnostic row-band work executor for `no_std` and `std` callers.
///
/// Implementations partition `0..total_rows` into disjoint, contiguous,
/// non-empty bands covering every row exactly once, with `band_index` numbered
/// `0, 1, ...` in strictly increasing row order so callers can reassemble
/// ordered outputs deterministically regardless of worker completion order.
pub trait BandExecutor {
    /// Maximum number of concurrent bands this executor may dispatch (at least `1`).
    fn worker_count(&self) -> usize;

    /// Dispatches `f(band_index, y_range)` over a disjoint partition of `0..total_rows`.
    ///
    /// Must block until every band has completed before returning. If
    /// `total_rows == 0`, `f` is not called.
    fn run_bands<F>(&self, total_rows: usize, f: F)
    where
        F: Fn(usize, Range<usize>) + Sync;

    /// Dispatches `f(band_index, y_range, dst_band)` over a disjoint partition
    /// of `0..total_rows` and the corresponding slices of `dst` (`dst_stride`
    /// bytes per row).
    ///
    /// Must block until every band has completed before returning. If
    /// `total_rows == 0`, `f` is not called.
    fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
    where
        F: Fn(usize, Range<usize>, &mut [u8]) + Sync;
}

impl<E: BandExecutor + ?Sized> BandExecutor for &E {
    #[inline]
    fn worker_count(&self) -> usize {
        (**self).worker_count()
    }

    #[inline]
    fn run_bands<F>(&self, total_rows: usize, f: F)
    where
        F: Fn(usize, Range<usize>) + Sync,
    {
        (**self).run_bands(total_rows, f);
    }

    #[inline]
    fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
    where
        F: Fn(usize, Range<usize>, &mut [u8]) + Sync,
    {
        (**self).run_bands_mut(total_rows, dst_stride, dst, f);
    }
}

/// Zero-cost single-core [`BandExecutor`] that runs the entire frame inline on
/// the calling thread/core.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InlineExecutor;

impl BandExecutor for InlineExecutor {
    #[inline]
    fn worker_count(&self) -> usize {
        1
    }

    #[inline]
    fn run_bands<F>(&self, total_rows: usize, f: F)
    where
        F: Fn(usize, Range<usize>) + Sync,
    {
        if total_rows > 0 {
            f(0, 0..total_rows);
        }
    }

    #[inline]
    fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
    where
        F: Fn(usize, Range<usize>, &mut [u8]) + Sync,
    {
        if total_rows > 0 {
            let take = total_rows.saturating_mul(dst_stride).min(dst.len());
            f(0, 0..total_rows, &mut dst[..take]);
        }
    }
}

/// Hosted `std` [`BandExecutor`] backed by [`std::thread::scope`], supporting
/// any number of symmetric or weighted workers without external dependencies.
///
/// Runs band `0` on the calling thread while worker threads process bands `1..`
/// concurrently.
#[cfg(feature = "std")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScopedThreadExecutor {
    weights: alloc::vec::Vec<u32>,
}

#[cfg(feature = "std")]
impl ScopedThreadExecutor {
    /// Creates a symmetric executor with `workers` equal-weight bands
    /// (clamped to at least `1`).
    pub fn symmetric(workers: usize) -> Self {
        Self {
            weights: alloc::vec![1u32; workers.max(1)],
        }
    }

    /// Creates a weighted executor for heterogeneous workers (for example
    /// `&[9, 1]` or `&[4, 4, 1]`). Falls back to a single worker if `weights`
    /// is empty or sums to zero.
    pub fn weighted(weights: &[u32]) -> Self {
        let sum: u64 = weights.iter().map(|&w| u64::from(w)).sum();
        if sum == 0 {
            Self::symmetric(1)
        } else {
            Self {
                weights: weights.to_vec(),
            }
        }
    }

    /// Relative weights configured for this executor.
    pub fn weights(&self) -> &[u32] {
        &self.weights
    }
}

#[cfg(feature = "std")]
impl BandExecutor for ScopedThreadExecutor {
    fn worker_count(&self) -> usize {
        self.weights.iter().filter(|&&w| w > 0).count().max(1)
    }

    fn run_bands<F>(&self, total_rows: usize, f: F)
    where
        F: Fn(usize, Range<usize>) + Sync,
    {
        if total_rows == 0 {
            return;
        }
        if self.worker_count() <= 1 {
            f(0, 0..total_rows);
            return;
        }
        std::thread::scope(|s| {
            let mut first = None;
            for_each_weighted_band(total_rows, &self.weights, |idx, range| {
                if first.is_none() {
                    first = Some((idx, range));
                } else {
                    let f_ref = &f;
                    s.spawn(move || f_ref(idx, range));
                }
            });
            if let Some((idx, range)) = first {
                f(idx, range);
            }
        });
    }

    fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
    where
        F: Fn(usize, Range<usize>, &mut [u8]) + Sync,
    {
        if total_rows == 0 {
            return;
        }
        if self.worker_count() <= 1 {
            let take = total_rows.saturating_mul(dst_stride).min(dst.len());
            f(0, 0..total_rows, &mut dst[..take]);
            return;
        }
        std::thread::scope(|s| {
            let mut first = None;
            for_each_weighted_band_mut(
                total_rows,
                dst_stride,
                dst,
                &self.weights,
                |idx, range, slice| {
                    if first.is_none() {
                        first = Some((idx, range, slice));
                    } else {
                        let f_ref = &f;
                        s.spawn(move || f_ref(idx, range, slice));
                    }
                },
            );
            if let Some((idx, range, slice)) = first {
                f(idx, range, slice);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use alloc::vec::Vec;

    fn collect_bands(total_rows: usize, weights: &[u32]) -> Vec<(usize, Range<usize>)> {
        let mut out = Vec::new();
        for_each_weighted_band(total_rows, weights, |idx, r| out.push((idx, r)));
        out
    }

    #[test]
    fn weighted_bands_cover_all_rows_disjointly_and_in_order() {
        let weight_sets: &[&[u32]] = &[
            &[],
            &[0],
            &[0, 0],
            &[1],
            &[1, 1],
            &[1, 1, 1],
            &[1, 1, 1, 1],
            &[9, 1],
            &[4, 4, 1],
            &[5, 3, 1],
            &[0, 3, 0, 1, 0],
            &[u32::MAX, u32::MAX],
        ];
        for &weights in weight_sets {
            for total_rows in [0usize, 1, 2, 3, 7, 53, 240, 480, 720] {
                let bands = collect_bands(total_rows, weights);
                if total_rows == 0 {
                    assert!(bands.is_empty(), "weights={weights:?}");
                    continue;
                }
                let mut cursor = 0usize;
                for (expected_idx, (idx, range)) in bands.iter().enumerate() {
                    assert_eq!(*idx, expected_idx, "weights={weights:?} rows={total_rows}");
                    assert_eq!(range.start, cursor, "weights={weights:?} rows={total_rows}");
                    assert!(
                        range.end > range.start,
                        "empty band for weights={weights:?}"
                    );
                    cursor = range.end;
                }
                assert_eq!(cursor, total_rows, "weights={weights:?} rows={total_rows}");
            }
        }
    }

    #[test]
    fn weighted_bands_match_expected_heterogeneous_proportions() {
        assert_eq!(
            collect_bands(480, &[1, 1]),
            vec![(0, 0..240), (1, 240..480)]
        );
        assert_eq!(
            collect_bands(480, &[9, 1]),
            vec![(0, 0..432), (1, 432..480)]
        );
        assert_eq!(
            collect_bands(480, &[4, 4, 1]),
            vec![(0, 0..213), (1, 213..427), (2, 427..480)]
        );
    }

    #[test]
    fn weighted_band_mut_splits_strided_buffer_exact() {
        let (rows, stride) = (17usize, 11usize);
        let mut buf = vec![0u8; rows * stride];
        for_each_weighted_band_mut(rows, stride, &mut buf, &[5, 3, 1], |idx, range, slice| {
            assert_eq!(slice.len(), range.len() * stride);
            for (local_y, y) in range.enumerate() {
                slice[local_y * stride..(local_y + 1) * stride].fill(((idx + 1) * 10 + y) as u8);
            }
        });
        let bands = collect_bands(rows, &[5, 3, 1]);
        for (idx, range) in bands {
            for y in range {
                assert!(
                    buf[y * stride..(y + 1) * stride]
                        .iter()
                        .all(|&b| b == ((idx + 1) * 10 + y) as u8)
                );
            }
        }
    }

    #[test]
    fn inline_executor_runs_single_band() {
        let exec = InlineExecutor;
        assert_eq!(exec.worker_count(), 1);
        let mut buf = vec![0u8; 10 * 4];
        exec.run_bands_mut(10, 4, &mut buf, |idx, range, slice| {
            assert_eq!(idx, 0);
            assert_eq!(range, 0..10);
            slice.fill(0xAB);
        });
        assert!(buf.iter().all(|&b| b == 0xAB));
    }

    #[cfg(feature = "std")]
    #[test]
    fn scoped_thread_executor_handles_symmetric_and_weighted_splits() {
        for exec in [
            ScopedThreadExecutor::symmetric(1),
            ScopedThreadExecutor::symmetric(2),
            ScopedThreadExecutor::symmetric(4),
            ScopedThreadExecutor::weighted(&[9, 1]),
            ScopedThreadExecutor::weighted(&[4, 4, 1]),
        ] {
            let (rows, stride) = (97usize, 13usize);
            let mut buf = vec![0u8; rows * stride];
            exec.run_bands_mut(rows, stride, &mut buf, |_idx, range, slice| {
                for (local_y, y) in range.enumerate() {
                    slice[local_y * stride..(local_y + 1) * stride].fill(y as u8);
                }
            });
            for y in 0..rows {
                assert!(
                    buf[y * stride..(y + 1) * stride]
                        .iter()
                        .all(|&b| b == y as u8),
                    "exec={exec:?} row={y}"
                );
            }
        }
    }
}
