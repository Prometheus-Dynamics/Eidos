use super::*;

#[cfg(not(target_pointer_width = "32"))]
const HISTOGRAM_LANES: usize = 8;

/// Identifies where the luma samples live after the histogram pass.
///
/// Native luma can be thresholded directly from the source. Packed color and
/// YUYV are materialized into the destination while their histogram is built,
/// avoiding a second luma conversion in the threshold pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GlobalThresholdLumaLocation {
    Source,
    Destination,
}

#[cfg(not(target_pointer_width = "32"))]
trait HistogramCounter: Copy {
    const ZERO: Self;

    fn increment(&mut self);
    fn as_u64(self) -> u64;
    #[cfg(feature = "rayon")]
    fn from_u64(value: u64) -> Self;
}

#[cfg(not(target_pointer_width = "32"))]
impl HistogramCounter for u32 {
    const ZERO: Self = 0;

    #[inline(always)]
    fn increment(&mut self) {
        *self += 1;
    }

    #[inline(always)]
    fn as_u64(self) -> u64 {
        u64::from(self)
    }

    #[cfg(feature = "rayon")]
    fn from_u64(value: u64) -> Self {
        value.min(u64::from(u32::MAX)) as u32
    }
}

#[cfg(not(target_pointer_width = "32"))]
impl HistogramCounter for u64 {
    const ZERO: Self = 0;

    #[inline(always)]
    fn increment(&mut self) {
        *self += 1;
    }

    #[inline(always)]
    fn as_u64(self) -> u64 {
        self
    }

    #[cfg(feature = "rayon")]
    fn from_u64(value: u64) -> Self {
        value
    }
}

#[cfg(not(target_pointer_width = "32"))]
struct SplitHistogram<Counter: HistogramCounter> {
    lanes: [[Counter; 256]; HISTOGRAM_LANES],
}

#[cfg(not(target_pointer_width = "32"))]
impl<Counter: HistogramCounter> SplitHistogram<Counter> {
    #[inline]
    fn new() -> Self {
        Self {
            lanes: [[Counter::ZERO; 256]; HISTOGRAM_LANES],
        }
    }

    #[inline(always)]
    fn add<const LANE: usize>(&mut self, value: u8) {
        self.lanes[LANE][usize::from(value)].increment();
    }

    #[inline]
    fn add_native(&mut self, values: &[u8]) {
        let mut chunks = values.chunks_exact(HISTOGRAM_LANES);
        for chunk in &mut chunks {
            self.add::<0>(chunk[0]);
            self.add::<1>(chunk[1]);
            self.add::<2>(chunk[2]);
            self.add::<3>(chunk[3]);
            self.add::<4>(chunk[4]);
            self.add::<5>(chunk[5]);
            self.add::<6>(chunk[6]);
            self.add::<7>(chunk[7]);
        }
        for (lane, &value) in chunks.remainder().iter().enumerate() {
            self.lanes[lane][usize::from(value)].increment();
        }
    }

    #[cfg(feature = "rayon")]
    fn merge(&mut self, other: &Self) {
        for (lane, other) in self.lanes.iter_mut().zip(&other.lanes) {
            for (count, other) in lane.iter_mut().zip(other) {
                *count = Counter::from_u64(count.as_u64() + other.as_u64());
            }
        }
    }

    #[inline]
    fn finish(&self, histogram: &mut [u32; 256]) {
        for (value, count) in histogram.iter_mut().enumerate() {
            let total = self.lanes[0][value].as_u64()
                + self.lanes[1][value].as_u64()
                + self.lanes[2][value].as_u64()
                + self.lanes[3][value].as_u64()
                + self.lanes[4][value].as_u64()
                + self.lanes[5][value].as_u64()
                + self.lanes[6][value].as_u64()
                + self.lanes[7][value].as_u64();
            *count = total.min(u64::from(u32::MAX)) as u32;
        }
    }
}

/// Accumulates byte counts into `histogram` using 4-byte-aligned `u32` word
/// loads (1 word load per 4 pixels, 4-way unrolled) to cut flash-XIP/PSRAM
/// read traffic and loop overhead on 32-bit MCUs while remaining fast on 64-bit.
#[inline]
pub(crate) fn accumulate_luma_bytes_direct(data: &[u8], histogram: &mut [u32; 256]) {
    // SAFETY: every bit pattern is a valid `u32`, and `align_to` splits `data`
    // into prefix, 4-byte-aligned `&[u32]` words, and suffix strictly inside `data`.
    #[allow(unsafe_code)]
    let (prefix, words, suffix) = unsafe { data.align_to::<u32>() };
    for &b in prefix {
        histogram[usize::from(b)] += 1;
    }
    for &w in words {
        let [b0, b1, b2, b3] = w.to_ne_bytes();
        histogram[usize::from(b0)] += 1;
        histogram[usize::from(b1)] += 1;
        histogram[usize::from(b2)] += 1;
        histogram[usize::from(b3)] += 1;
    }
    for &b in suffix {
        histogram[usize::from(b)] += 1;
    }
}

/// Accumulates directly into `histogram` with zero extra stack space.
/// Used on 32-bit targets (where `SplitHistogram`'s 8 KB stack table risks
/// overflowing MCU task stacks and hurts in-order cache locality) and for
/// small frames (`<= 65,536` pixels) where zeroing+merging 8 KB costs more
/// than direct accumulation.
fn build_global_threshold_histogram_direct(
    rows: &eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    histogram: &mut [u32; 256],
) -> EidosResult<GlobalThresholdLumaLocation> {
    histogram.fill(0);
    match rows.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            if let Some(data) = rows.contiguous_data() {
                accumulate_luma_bytes_direct(data, histogram);
            } else {
                let width = rows.width();
                for y in 0..rows.len() {
                    let row = rows.row(y)?;
                    let data = row.data().get(..width).ok_or(
                        EidosError::InvalidFrameDescriptor {
                            reason: "native global-threshold histogram row is shorter than visible width",
                        },
                    )?;
                    accumulate_luma_bytes_direct(data, histogram);
                }
            }
            Ok(GlobalThresholdLumaLocation::Source)
        }
        LumaSourceKind::Yuyv => {
            let width = rows.width();
            let required = width
                .checked_mul(2)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "YUYV global-threshold row byte count overflowed",
                })?;
            let mut result: EidosResult<()> = Ok(());
            dst.for_each_row_mut(|y, mut dst_row| {
                if result.is_err() {
                    return;
                }
                let outcome = (|| -> EidosResult<()> {
                    let src_row = rows.row(y)?;
                    let src = src_row.data().get(..required).ok_or(
                        EidosError::InvalidFrameDescriptor {
                            reason: "YUYV global-threshold row is shorter than visible width",
                        },
                    )?;
                    let dst = dst_row.data().get_mut(..width).ok_or(
                        EidosError::InvalidFrameDescriptor {
                            reason: "global threshold destination row is shorter than visible width",
                        },
                    )?;
                    for (pixel, out) in src.chunks_exact(2).zip(dst.iter_mut()) {
                        let v = pixel[0];
                        *out = v;
                        histogram[usize::from(v)] += 1;
                    }
                    Ok(())
                })();
                if let Err(error) = outcome {
                    result = Err(error);
                }
            });
            result?;
            Ok(GlobalThresholdLumaLocation::Destination)
        }
        LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => {
            let width = rows.width();
            let mut result: EidosResult<()> = Ok(());
            dst.for_each_row_mut(|y, mut dst_row| {
                if result.is_err() {
                    return;
                }
                let outcome = (|| -> EidosResult<()> {
                    let src_row = rows.row(y)?;
                    let dst = dst_row.data().get_mut(..width).ok_or(
                        EidosError::InvalidFrameDescriptor {
                            reason: "global threshold destination row is shorter than visible width",
                        },
                    )?;
                    let copied = src_row.copy_luma_to(dst)?;
                    if copied != width {
                        return Err(EidosError::InvalidFrameDescriptor {
                            reason: "packed global-threshold luma materialization was shorter than visible width",
                        });
                    }
                    for &v in dst.iter() {
                        histogram[usize::from(v)] += 1;
                    }
                    Ok(())
                })();
                if let Err(error) = outcome {
                    result = Err(error);
                }
            });
            result?;
            Ok(GlobalThresholdLumaLocation::Destination)
        }
    }
}

pub(crate) fn build_global_threshold_histogram(
    rows: &eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    histogram: &mut [u32; 256],
) -> EidosResult<GlobalThresholdLumaLocation> {
    #[cfg(target_pointer_width = "32")]
    {
        build_global_threshold_histogram_direct(rows, dst, histogram)
    }
    #[cfg(not(target_pointer_width = "32"))]
    {
        let pixels = rows.width().checked_mul(rows.len());
        if pixels.is_some_and(|n| n <= 65_536) {
            return build_global_threshold_histogram_direct(rows, dst, histogram);
        }
        let use_u32_counters = pixels.is_some_and(|n| n <= u32::MAX as usize);
        if use_u32_counters {
            build_global_threshold_histogram_with::<u32>(rows, dst, histogram)
        } else {
            build_global_threshold_histogram_with::<u64>(rows, dst, histogram)
        }
    }
}

#[cfg(not(target_pointer_width = "32"))]
fn build_global_threshold_histogram_with<Counter: HistogramCounter>(
    rows: &eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    histogram: &mut [u32; 256],
) -> EidosResult<GlobalThresholdLumaLocation> {
    let mut split = SplitHistogram::<Counter>::new();
    match rows.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            accumulate_native_rows(rows, &mut split)?;
            split.finish(histogram);
            Ok(GlobalThresholdLumaLocation::Source)
        }
        LumaSourceKind::Yuyv => {
            materialize_yuyv_rows(rows, dst, &mut split)?;
            split.finish(histogram);
            Ok(GlobalThresholdLumaLocation::Destination)
        }
        LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => {
            materialize_packed_rows_then_histogram(rows, dst, &mut split)?;
            split.finish(histogram);
            Ok(GlobalThresholdLumaLocation::Destination)
        }
    }
}

#[cfg(not(target_pointer_width = "32"))]
fn materialize_packed_rows_then_histogram<Counter: HistogramCounter>(
    rows: &eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    histogram: &mut SplitHistogram<Counter>,
) -> EidosResult<()> {
    let width = rows.width();
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let outcome = (|| {
            let src_row = rows.row(y)?;
            let dst =
                dst_row
                    .data()
                    .get_mut(..width)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "global threshold destination row is shorter than visible width",
                    })?;
            let copied = src_row.copy_luma_to(dst)?;
            if copied != width {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "packed global-threshold luma materialization was shorter than visible width",
                });
            }
            Ok(())
        })();
        if let Err(error) = outcome {
            result = Err(error);
        }
    });
    result?;
    dst.for_each_row_mut(|_, mut row| histogram.add_native(row.data()));
    Ok(())
}

#[cfg(not(target_pointer_width = "32"))]
fn accumulate_native_rows<Counter: HistogramCounter>(
    rows: &eidos_frame::LumaRows<'_>,
    histogram: &mut SplitHistogram<Counter>,
) -> EidosResult<()> {
    if let Some(data) = rows.contiguous_data() {
        histogram.add_native(data);
        return Ok(());
    }
    let width = rows.width();
    for y in 0..rows.len() {
        let row = rows.row(y)?;
        let data = row
            .data()
            .get(..width)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "native global-threshold histogram row is shorter than visible width",
            })?;
        histogram.add_native(data);
    }
    Ok(())
}

#[cfg(not(target_pointer_width = "32"))]
fn materialize_yuyv_rows<Counter: HistogramCounter>(
    rows: &eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    histogram: &mut SplitHistogram<Counter>,
) -> EidosResult<()> {
    let width = rows.width();
    let required = width
        .checked_mul(2)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "YUYV global-threshold row byte count overflowed",
        })?;
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let outcome = (|| {
            let src_row = rows.row(y)?;
            let src = src_row
                .data()
                .get(..required)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "YUYV global-threshold row is shorter than visible width",
                })?;
            let dst =
                dst_row
                    .data()
                    .get_mut(..width)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "global threshold destination row is shorter than visible width",
                    })?;
            materialize_yuyv_row(src, dst, histogram);
            Ok(())
        })();
        if let Err(error) = outcome {
            result = Err(error);
        }
    });
    result
}

#[cfg(not(target_pointer_width = "32"))]
#[inline]
fn materialize_yuyv_row<Counter: HistogramCounter>(
    src: &[u8],
    dst: &mut [u8],
    histogram: &mut SplitHistogram<Counter>,
) {
    let mut src_chunks = src.chunks_exact(HISTOGRAM_LANES * 2);
    let mut dst_chunks = dst.chunks_exact_mut(HISTOGRAM_LANES);
    for (src, dst) in src_chunks.by_ref().zip(dst_chunks.by_ref()) {
        let v0 = src[0];
        let v1 = src[2];
        let v2 = src[4];
        let v3 = src[6];
        let v4 = src[8];
        let v5 = src[10];
        let v6 = src[12];
        let v7 = src[14];
        dst.copy_from_slice(&[v0, v1, v2, v3, v4, v5, v6, v7]);
        histogram.add::<0>(v0);
        histogram.add::<1>(v1);
        histogram.add::<2>(v2);
        histogram.add::<3>(v3);
        histogram.add::<4>(v4);
        histogram.add::<5>(v5);
        histogram.add::<6>(v6);
        histogram.add::<7>(v7);
    }
    for (lane, (pixel, dst)) in src_chunks
        .remainder()
        .chunks_exact(2)
        .zip(dst_chunks.into_remainder())
        .enumerate()
    {
        let value = pixel[0];
        *dst = value;
        histogram.lanes[lane][usize::from(value)].increment();
    }
}

/// Thresholds luma the histogram pass materialized into `rows`, in place,
/// and returns the backend of the widest row.
pub(crate) fn threshold_materialized_luma_rows(
    level: u8,
    rows: &mut eidos_core::VisibleRowsMut<'_>,
) -> CvBackendKind {
    let mut backend = CvBackendKind::Scalar;
    rows.for_each_row_mut(|_, mut row| {
        backend = crate::luma_vector::map_in_place(crate::luma_vector::AtLeast(level), row.data());
    });
    backend
}

/// A worker's histogram shard; it merges into `sink` when its task ends.
#[cfg(all(feature = "rayon", not(target_pointer_width = "32")))]
struct HistogramShard<'a> {
    split: SplitHistogram<u32>,
    sink: &'a eidos_core::sync::Mutex<SplitHistogram<u32>>,
}

#[cfg(all(feature = "rayon", not(target_pointer_width = "32")))]
impl Drop for HistogramShard<'_> {
    fn drop(&mut self) {
        let mut sink = self
            .sink
            .lock()
            .unwrap_or_else(eidos_core::sync::PoisonError::into_inner);
        sink.merge(&self.split);
    }
}

/// Builds the histogram and thresholds the frame on the row executor, or
/// returns `None` when the automatic scheduler would stay serial. Native
/// histograms fold source rows; derived luma is materialized into the
/// destination by the histogram pass and thresholded there in place, as the
/// serial route does. Counts are integers, so shard order never matters.
#[cfg(not(all(feature = "rayon", not(target_pointer_width = "32"))))]
pub(crate) fn histogram_threshold_parallel(
    _src: &eidos_core::FrameLease,
    _rows: &eidos_frame::LumaRows<'_>,
    _dst: &mut eidos_core::FrameLease,
    _histogram: &mut [u32; 256],
    _level_for_histogram: fn(&[u32; 256]) -> u8,
) -> EidosResult<Option<(u8, eidos_frame::row_execution::ExecutionSummary)>> {
    Ok(None)
}

#[cfg(all(feature = "rayon", not(target_pointer_width = "32")))]
pub(crate) fn histogram_threshold_parallel(
    src: &eidos_core::FrameLease,
    rows: &eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    histogram: &mut [u32; 256],
    level_for_histogram: fn(&[u32; 256]) -> u8,
) -> EidosResult<Option<(u8, eidos_frame::row_execution::ExecutionSummary)>> {
    use eidos_frame::row_execution::{self, ExecutionSummary, RowExecutionWorkHint};
    let width = rows.width();
    let height = rows.len();
    let pixels = width.saturating_mul(height);
    if pixels > u32::MAX as usize || !row_execution::auto_prefers_rayon(height, pixels) {
        return Ok(None);
    }
    let mut executor;
    let level;
    if matches!(rows.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        let (split, report) = row_execution::fold_visible_rows(
            src,
            0,
            SplitHistogram::<u32>::new,
            |split, _, row| {
                split.add_native(row.get(..width).ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "native global-threshold histogram row is shorter than visible width",
                })?);
                Ok(())
            },
            |split, other| {
                split.merge(&other);
                Ok(())
            },
        )?;
        split.finish(histogram);
        executor = ExecutionSummary::from(report);
        level = level_for_histogram(histogram);
        executor.merge(threshold_luma_frame(level, rows, dst)?);
    } else {
        let sink = eidos_core::sync::Mutex::new(SplitHistogram::<u32>::new());
        let report = row_execution::for_each_visible_row_mut_with_state(
            dst,
            0,
            || HistogramShard {
                split: SplitHistogram::new(),
                sink: &sink,
            },
            |shard, y, dst_row| {
                let dst = dst_row
                    .get_mut(..width)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "global threshold destination row is shorter than visible width",
                    })?;
                if rows.row(y)?.copy_luma_to(dst)? != width {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "global-threshold luma materialization was shorter than visible width",
                    });
                }
                shard.split.add_native(dst);
                Ok(())
            },
        )?;
        sink.into_inner()
            .unwrap_or_else(eidos_core::sync::PoisonError::into_inner)
            .finish(histogram);
        executor = ExecutionSummary::from(report);
        level = level_for_histogram(histogram);
        let report = row_execution::for_each_visible_row_mut_with_hint(
            dst,
            0,
            RowExecutionWorkHint::Balanced,
            |_, row| {
                let row = &mut row[..width];
                let backend =
                    crate::luma_vector::map_in_place(crate::luma_vector::AtLeast(level), row);
                eidos_frame::backend_tally::note(backend, width);
                Ok(())
            },
        )?;
        executor.merge(report);
    }
    Ok(Some((level, executor)))
}
