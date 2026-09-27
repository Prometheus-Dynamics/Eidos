use super::*;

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

trait HistogramCounter: Copy {
    const ZERO: Self;

    fn increment(&mut self);
    fn as_u64(self) -> u64;
}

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
}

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
}

struct SplitHistogram<Counter: HistogramCounter> {
    lanes: [[Counter; 256]; HISTOGRAM_LANES],
}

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

pub(crate) fn build_global_threshold_histogram(
    rows: eidos_frame::LumaRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
    histogram: &mut [u32; 256],
) -> EidosResult<GlobalThresholdLumaLocation> {
    let use_u32_counters = rows
        .width()
        .checked_mul(rows.len())
        .is_some_and(|pixels| pixels <= u32::MAX as usize);
    if use_u32_counters {
        build_global_threshold_histogram_with::<u32>(rows, dst, histogram)
    } else {
        build_global_threshold_histogram_with::<u64>(rows, dst, histogram)
    }
}

fn build_global_threshold_histogram_with<Counter: HistogramCounter>(
    rows: eidos_frame::LumaRows<'_>,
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
        LumaSourceKind::PackedColor(_) => {
            materialize_packed_rows_then_histogram(rows, dst, &mut split)?;
            split.finish(histogram);
            Ok(GlobalThresholdLumaLocation::Destination)
        }
    }
}

fn materialize_packed_rows_then_histogram<Counter: HistogramCounter>(
    rows: eidos_frame::LumaRows<'_>,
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

fn accumulate_native_rows<Counter: HistogramCounter>(
    rows: eidos_frame::LumaRows<'_>,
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

fn materialize_yuyv_rows<Counter: HistogramCounter>(
    rows: eidos_frame::LumaRows<'_>,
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
