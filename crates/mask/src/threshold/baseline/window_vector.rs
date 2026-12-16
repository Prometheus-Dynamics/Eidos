//! Local-window thresholds on the shared vector lanes.
//!
//! Column sums over the vertical window are kept as two byte planes (low and
//! high byte) so the u8-only lane layer can load and store them; they must
//! fit 15 bits. Box windows slide the planes by the entering and leaving
//! luma rows; the radius-3 binomial window rebuilds them from its seven
//! weighted rows. A [`WindowRule`] then compares every interior pixel against
//! its horizontal window sum in 32-bit lanes, and the pixels at each row
//! edge, whose window is clipped, run the rule's scalar form. Both forms are
//! the scalar threshold's exact integer rule.

#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{CvBackendKind, EidosError, EidosResult, VisibleRowsMut};
use eidos_frame::backend_tally::note;
use eidos_frame::vector::{I16x, I32Of, I32x, Lane1, U8Kernel, U8x, dispatch};
use eidos_frame::{LumaRows, LumaSourceKind};

/// The largest box radius whose column sums fit the 15-bit planes.
pub(crate) const MAX_PLANE_RADIUS: usize = 63;

/// A local-window threshold rule: exact on 32-bit lanes and as scalar code.
pub(crate) trait WindowRule: Copy {
    /// All-ones lanes where the output pixel is on (`255`).
    fn on<V: U8x>(self, value: I32Of<V>, sum: I32Of<V>, count: i32) -> I32Of<V>;
    fn scalar(self, value: u8, sum: u32, count: u32) -> u8;
    /// Lanes xored into the result (`0xFF` inverts the polarity).
    fn invert(self) -> u8 {
        0
    }
    /// Whether a window of total weight `count` stays inside `i32` lanes.
    fn fits(self, count: usize) -> bool;
}

/// Scratch bytes the window rows need for `src`: the two planes, plus the
/// materialized luma of YUYV and packed color.
pub(crate) fn window_threshold_buffer_len(src: &LumaRows<'_>) -> usize {
    let planes = src.width().saturating_mul(2);
    match src.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => planes,
        _ => planes.saturating_add(src.width().saturating_mul(src.len())),
    }
}

/// Whether [`box_threshold_rows`] can run `rule` at `radius`.
pub(crate) fn box_threshold_supported<R: WindowRule>(rule: R, radius: usize) -> bool {
    let side = radius * 2 + 1;
    radius <= MAX_PLANE_RADIUS && rule.fits(side * side)
}

/// Whether a whole `(2 radius + 1)`-column box window sums in 16-bit lanes
/// before the widening to 32 bits.
pub(crate) fn box_sums_fit_i16(radius: usize) -> bool {
    let side = radius * 2 + 1;
    side * side * 255 <= i16::MAX as usize
}

/// Whether [`binomial3_threshold_rows`] can run `rule`.
pub(crate) fn binomial3_threshold_supported<R: WindowRule>(rule: R) -> bool {
    rule.fits(64 * 64)
}

/// Luma rows the window reads: native planes directly, other layouts
/// materialized once into the scratch buffer.
struct LumaSpan<'a, 'b> {
    src: &'a LumaRows<'b>,
    luma: Option<&'a [u8]>,
}

impl<'a, 'b> LumaSpan<'a, 'b> {
    /// Materializes rows `rows` when `src` is not native luma.
    fn new(
        src: &'a LumaRows<'b>,
        rows: core::ops::Range<usize>,
        luma: &'a mut [u8],
    ) -> EidosResult<Self> {
        if matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
            return Ok(Self { src, luma: None });
        }
        let width = src.width();
        for y in rows {
            src.row(y)?
                .copy_luma_to(&mut luma[y * width..(y + 1) * width])?;
        }
        Ok(Self {
            src,
            luma: Some(luma),
        })
    }

    fn row(&self, y: usize) -> EidosResult<&[u8]> {
        let width = self.src.width();
        match self.luma {
            Some(luma) => Ok(&luma[y * width..(y + 1) * width]),
            None => {
                self.src
                    .row(y)?
                    .data()
                    .get(..width)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "window threshold source row is shorter than its width",
                    })
            }
        }
    }
}

fn row_range(rows: core::ops::Range<usize>, height: usize) -> core::ops::Range<usize> {
    let start = rows.start.min(height);
    start..rows.end.min(height).max(start)
}

/// The luma span and column-sum planes one call works on.
struct WindowRows<'a, 'b> {
    span: LumaSpan<'a, 'b>,
    lo: &'a mut [u8],
    hi: &'a mut [u8],
    height: usize,
}

impl<'a, 'b> WindowRows<'a, 'b> {
    /// Splits `buffer` into zeroed planes and the luma of rows `luma_rows`.
    fn new(
        src: &'a LumaRows<'b>,
        luma_rows: core::ops::Range<usize>,
        buffer: &'a mut [u8],
    ) -> EidosResult<Self> {
        let height = src.len();
        let (planes, luma) = buffer.split_at_mut(src.width() * 2);
        let (lo, hi) = planes.split_at_mut(src.width());
        lo.fill(0);
        hi.fill(0);
        Ok(Self {
            span: LumaSpan::new(src, luma_rows, luma)?,
            lo,
            hi,
            height,
        })
    }

    /// The planes left in `buffer` by an earlier call over the same `src`,
    /// not zeroed. Native and NV12 luma only: other layouts are
    /// materialized by [`Self::new`], which needs every row.
    fn resume(src: &'a LumaRows<'b>, buffer: &'a mut [u8]) -> EidosResult<Self> {
        let height = src.len();
        let (planes, luma) = buffer.split_at_mut(src.width() * 2);
        let (lo, hi) = planes.split_at_mut(src.width());
        Ok(Self {
            span: LumaSpan::new(src, 0..0, luma)?,
            lo,
            hi,
            height,
        })
    }

    /// Slides the box planes from rows `summed` to the window of row `y`,
    /// then thresholds row `y` into `dst`.
    fn box_row<R: WindowRule>(
        &mut self,
        rule: R,
        radius: usize,
        summed: &mut core::ops::Range<usize>,
        y: usize,
        dst: &mut [u8],
    ) -> EidosResult<()> {
        let window = y.saturating_sub(radius)..(y + radius + 1).min(self.height);
        while summed.end < window.end {
            let add = self.span.row(summed.end)?;
            let sub = if summed.start < window.start {
                summed.start += 1;
                Some(self.span.row(summed.start - 1)?)
            } else {
                None
            };
            update_columns(self.lo, self.hi, Some(add), sub);
            summed.end += 1;
        }
        while summed.start < window.start {
            update_columns(self.lo, self.hi, None, Some(self.span.row(summed.start)?));
            summed.start += 1;
        }
        let taps = BoxTaps { radius };
        let values = self.span.row(y)?;
        threshold_row(
            rule,
            taps,
            window.len() as u32,
            self.lo,
            self.hi,
            values,
            dst,
        );
        Ok(())
    }

    /// Rebuilds the binomial planes for row `y` and thresholds it into `dst`.
    fn binomial3_row<R: WindowRule>(
        &mut self,
        rule: R,
        y: usize,
        dst: &mut [u8],
    ) -> EidosResult<()> {
        let values = self.span.row(y)?;
        // Rows outside the frame keep weight 0 and read the centre row.
        let mut rows = [values; 7];
        let mut weights = [0i16; 7];
        for (tap, (row, weight)) in rows.iter_mut().zip(&mut weights).enumerate() {
            if let Some(yy) = (y + tap).checked_sub(3).filter(|&yy| yy < self.height) {
                *row = self.span.row(yy)?;
                *weight = BINOMIAL3[tap] as i16;
            }
        }
        weighted_columns(self.lo, self.hi, rows, weights);
        let vertical = weights.iter().map(|&w| w as u32).sum();
        threshold_row(rule, Binomial3Taps, vertical, self.lo, self.hi, values, dst);
        Ok(())
    }
}

/// Runs `row(y, dst)` over the rows of `dst` in `rows`, stopping at the
/// first error.
fn for_each_output_row(
    dst: &mut VisibleRowsMut<'_>,
    width: usize,
    rows: core::ops::Range<usize>,
    mut row: impl FnMut(usize, &mut [u8]) -> EidosResult<()>,
) -> EidosResult<()> {
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() || !rows.contains(&y) {
            return;
        }
        result = match dst_row.data().get_mut(..width) {
            Some(dst) => row(y, dst),
            None => Err(EidosError::InvalidFrameDescriptor {
                reason: "window threshold destination row is shorter than its width",
            }),
        };
    });
    result
}

/// Thresholds rows `rows` of `src` into `dst` with `rule` over the
/// `(2 radius + 1)^2` box, clipped at the frame edges. `buffer` holds at
/// least [`window_threshold_buffer_len`] bytes.
pub(crate) fn box_threshold_rows<R: WindowRule>(
    rule: R,
    radius: usize,
    src: LumaRows<'_>,
    dst: &mut VisibleRowsMut<'_>,
    rows: core::ops::Range<usize>,
    buffer: &mut [u8],
) -> EidosResult<()> {
    let (width, height) = (src.width(), src.len());
    let rows = row_range(rows, height);
    if rows.is_empty() || width == 0 {
        return Ok(());
    }
    let first = rows.start.saturating_sub(radius);
    let mut window = WindowRows::new(&src, first..(rows.end + radius).min(height), buffer)?;
    let mut summed = first..first;
    for_each_output_row(dst, width, rows, |y, dst| {
        window.box_row(rule, radius, &mut summed, y, dst)
    })
}

/// Scratch bytes [`box_threshold_compact_runs`] needs for `src`: the window
/// planes plus one output row.
pub(crate) fn window_threshold_runs_buffer_len(src: &LumaRows<'_>) -> usize {
    window_threshold_buffer_len(src).saturating_add(src.width())
}

/// [`box_threshold_rows`] emitting each row's foreground runs into `dst`
/// instead of writing a mask: the same row kernel thresholds into a one-row
/// buffer that is cut into runs, so the runs are exactly those of the mask
/// [`box_threshold_rows`] writes. `dst` must already be sized to `src`;
/// `buffer` holds at least [`window_threshold_runs_buffer_len`] bytes.
pub(crate) fn box_threshold_compact_runs<R: WindowRule>(
    rule: R,
    radius: usize,
    src: LumaRows<'_>,
    dst: &mut crate::CompactRunImage,
    buffer: &mut [u8],
    diagnostics: &mut crate::AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    let (width, height) = (src.width(), src.len());
    if height == 0 || width == 0 {
        return Ok(());
    }
    let (row, planes) = buffer.split_at_mut(width);
    let mut window = WindowRows::new(&src, 0..height, planes)?;
    let mut summed = 0..0;
    for y in 0..height {
        dst.begin_row(y);
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = eidos_core::time::Instant::now();
        window.box_row(rule, radius, &mut summed, y, row)?;
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let runs_start = eidos_core::time::Instant::now();
        crate::types::append_mask_row_compact_runs(row, width, dst);
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            // The window's box sums and threshold are one pass here.
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(runs_start.duration_since(threshold_start).as_nanos());
            diagnostics.runs_ns = diagnostics
                .runs_ns
                .saturating_add(runs_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
    }
    Ok(())
}

/// Where a top-to-bottom [`box_threshold_compact_runs`] pass stands: rows
/// `0..next_y` of the destination are finished, and once `started` the
/// planes in the caller's buffer hold the box sums of source rows `summed`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct WindowRunsCursor {
    pub(crate) next_y: usize,
    summed: core::ops::Range<usize>,
    started: bool,
}

/// Runs [`box_threshold_compact_runs`] over every row whose window lies in
/// source rows `0..rows_ready`, from where `cursor` stands; `buffer` carries
/// the planes between calls. Luma that is not native or NV12 is
/// materialized whole, so it waits until every row is ready. Each row is
/// the one the whole-frame pass writes: the same planes and row kernel.
/// The whole-frame pass keeps its own loop, so its code is unchanged.
#[allow(clippy::too_many_arguments)]
pub(crate) fn box_threshold_compact_runs_advance<R: WindowRule>(
    rule: R,
    radius: usize,
    src: LumaRows<'_>,
    rows_ready: usize,
    cursor: &mut WindowRunsCursor,
    dst: &mut crate::CompactRunImage,
    buffer: &mut [u8],
    diagnostics: &mut crate::AdaptiveMeanThresholdDiagnostics,
) -> EidosResult<()> {
    #[cfg(not(all(feature = "metrics", feature = "threshold-substage-timing")))]
    let _ = diagnostics;
    let (width, height) = (src.width(), src.len());
    let rows_ready = rows_ready.min(height);
    if height == 0 || width == 0 || cursor.next_y >= height {
        return Ok(());
    }
    // The window of row `y` ends before this source row.
    let window_end = |y: usize| (y + radius + 1).min(height);
    if window_end(cursor.next_y) > rows_ready {
        return Ok(());
    }
    let native = matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12);
    if !native && rows_ready < height {
        return Ok(());
    }
    let (row, planes) = buffer.split_at_mut(width);
    let mut window = if cursor.started {
        WindowRows::resume(&src, planes)?
    } else {
        cursor.started = true;
        WindowRows::new(&src, 0..height, planes)?
    };
    let mut y = cursor.next_y;
    while y < height && window_end(y) <= rows_ready {
        dst.begin_row(y);
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let threshold_start = eidos_core::time::Instant::now();
        window.box_row(rule, radius, &mut cursor.summed, y, row)?;
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        let runs_start = eidos_core::time::Instant::now();
        crate::types::append_mask_row_compact_runs(row, width, dst);
        dst.end_row(y);
        #[cfg(all(feature = "metrics", feature = "threshold-substage-timing"))]
        {
            // The window's box sums and threshold are one pass here.
            diagnostics.threshold_rows_ns = diagnostics
                .threshold_rows_ns
                .saturating_add(runs_start.duration_since(threshold_start).as_nanos());
            diagnostics.runs_ns = diagnostics
                .runs_ns
                .saturating_add(runs_start.elapsed().as_nanos());
            diagnostics.rows_processed = diagnostics.rows_processed.saturating_add(1);
        }
        y += 1;
    }
    cursor.next_y = y;
    Ok(())
}

/// Thresholds `src` into `dst` with `rule` over the radius-3 binomial window
/// (weights `1 6 15 20 15 6 1` on both axes), clipped and renormalized at
/// the frame edges. `buffer` holds at least [`window_threshold_buffer_len`]
/// bytes.
pub(crate) fn binomial3_threshold_rows<R: WindowRule>(
    rule: R,
    src: LumaRows<'_>,
    dst: &mut VisibleRowsMut<'_>,
    buffer: &mut [u8],
) -> EidosResult<()> {
    let (width, height) = (src.width(), src.len());
    if height == 0 || width == 0 {
        return Ok(());
    }
    let mut window = WindowRows::new(&src, 0..height, buffer)?;
    for_each_output_row(dst, width, 0..height, |y, dst| {
        window.binomial3_row(rule, y, dst)
    })
}

/// [`box_threshold_rows`] (`binomial` false) or [`binomial3_threshold_rows`]
/// (`binomial` true, `radius` ignored) on the row executor for native luma
/// rows; callers decode derived luma first. Each task slides its own planes
/// down its band from the window of its first row, so every row sees the
/// serial route's exact sums. Task planes come from `pool` and return to it.
pub(crate) fn window_threshold_parallel<R: WindowRule + Sync>(
    rule: R,
    radius: usize,
    binomial: bool,
    src: LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    pool: &eidos_frame::worker_scratch::WorkerScratchPool<Vec<u8>>,
) -> EidosResult<eidos_frame::row_execution::RowExecutionReport> {
    let (width, height) = (src.width(), src.len());
    if !matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "parallel window threshold requires native luma rows",
        });
    }
    eidos_frame::row_execution::for_each_visible_row_mut_with_state(
        dst,
        0,
        || {
            (
                pool.take_for_task(|| Vec::with_capacity(width * 2), |_| true),
                None::<core::ops::Range<usize>>,
            )
        },
        |(planes, summed), y, dst_row| {
            let first = y.saturating_sub(radius);
            // A task's first row, or a row behind its window, starts over.
            if summed.as_ref().is_none_or(|summed| summed.start > first) {
                planes.clear();
                planes.resize(width * 2, 0);
                *summed = Some(first..first);
            }
            let summed = summed.as_mut().expect("summed rows set above");
            let (lo, hi) = planes.split_at_mut(width);
            let mut window = WindowRows {
                span: LumaSpan {
                    src: &src,
                    luma: None,
                },
                lo,
                hi,
                height,
            };
            let dst = dst_row
                .get_mut(..width)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "window threshold destination row is shorter than its width",
                })?;
            if binomial {
                window.binomial3_row(rule, y, dst)
            } else {
                window.box_row(rule, radius, summed, y, dst)
            }
        },
    )
}
const BINOMIAL3: [u32; 7] = [1, 6, 15, 20, 15, 6, 1];

/// Adds `add` to and subtracts `sub` from the column-sum planes.
fn update_columns(lo: &mut [u8], hi: &mut [u8], add: Option<&[u8]>, sub: Option<&[u8]>) {
    struct Update<'a> {
        lo: &'a mut [u8],
        hi: &'a mut [u8],
        add: Option<&'a [u8]>,
        sub: Option<&'a [u8]>,
    }
    impl Update<'_> {
        #[inline(always)]
        fn block<V: U8x>(&mut self, x: usize) {
            let mut sums = load_sums::<V>(self.lo, self.hi, x);
            if let Some(add) = self.add {
                let add = V::load(&add[x..]).widen();
                sums = [sums[0].wrapping_add(add[0]), sums[1].wrapping_add(add[1])];
            }
            if let Some(sub) = self.sub {
                let sub = V::load(&sub[x..]).widen();
                sums = [sums[0].wrapping_sub(sub[0]), sums[1].wrapping_sub(sub[1])];
            }
            store_sums::<V>(self.lo, self.hi, x, sums);
        }
    }
    impl U8Kernel for Update<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(mut self) {
            let width = self.lo.len();
            let full = width / V::LANES * V::LANES;
            for x in (0..full).step_by(V::LANES) {
                self.block::<V>(x);
            }
            for x in full..width {
                self.block::<Lane1>(x);
            }
        }
    }
    dispatch(Update { lo, hi, add, sub });
}

/// Writes `sum(weights[i] * rows[i])` into the column-sum planes.
fn weighted_columns(lo: &mut [u8], hi: &mut [u8], rows: [&[u8]; 7], weights: [i16; 7]) {
    struct Weighted<'a> {
        lo: &'a mut [u8],
        hi: &'a mut [u8],
        rows: [&'a [u8]; 7],
        weights: [i16; 7],
    }
    impl Weighted<'_> {
        #[inline(always)]
        fn block<V: U8x>(&mut self, x: usize) {
            let mut sums = [<V::I16 as I16x>::splat(0); 2];
            for (row, &weight) in self.rows.iter().zip(&self.weights) {
                let weight = <V::I16 as I16x>::splat(weight);
                let values = V::load(&row[x..]).widen();
                sums = [
                    sums[0].wrapping_add(values[0].wrapping_mul(weight)),
                    sums[1].wrapping_add(values[1].wrapping_mul(weight)),
                ];
            }
            store_sums::<V>(self.lo, self.hi, x, sums);
        }
    }
    impl U8Kernel for Weighted<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(mut self) {
            let width = self.lo.len();
            let full = width / V::LANES * V::LANES;
            for x in (0..full).step_by(V::LANES) {
                self.block::<V>(x);
            }
            for x in full..width {
                self.block::<Lane1>(x);
            }
        }
    }
    dispatch(Weighted {
        lo,
        hi,
        rows,
        weights,
    });
}

/// The column sums of `V::LANES` columns from `x`, as 16-bit lanes.
#[inline(always)]
fn load_sums<V: U8x>(lo: &[u8], hi: &[u8], x: usize) -> [V::I16; 2] {
    let (lo, hi) = (V::load(&lo[x..]).widen(), V::load(&hi[x..]).widen());
    [hi[0].shl::<8>().or(lo[0]), hi[1].shl::<8>().or(lo[1])]
}

/// Stores 15-bit column sums back as low and high bytes.
#[inline(always)]
fn store_sums<V: U8x>(lo: &mut [u8], hi: &mut [u8], x: usize, sums: [V::I16; 2]) {
    let byte = <V::I16 as I16x>::splat(0xFF);
    V::narrow_sat([sums[0].and(byte), sums[1].and(byte)]).store(&mut lo[x..]);
    V::narrow_sat([sums[0].shr::<8>(), sums[1].shr::<8>()]).store(&mut hi[x..]);
}

#[inline(always)]
fn column_sum(lo: &[u8], hi: &[u8], x: usize) -> u32 {
    u32::from(lo[x]) | u32::from(hi[x]) << 8
}

#[inline(always)]
fn add_i32<V: U8x>(sums: &mut [[I32Of<V>; 2]; 2], part: [V::I16; 2]) {
    for (sum, part) in sums.iter_mut().zip(part) {
        let wide = part.widen();
        *sum = [sum[0].wrapping_add(wide[0]), sum[1].wrapping_add(wide[1])];
    }
}

/// A horizontal window over the column-sum planes.
trait Taps: Copy {
    fn radius(self) -> usize;
    fn weight(self, tap: usize) -> u32;
    /// Whether every tap weighs one, so clipped edge windows slide.
    fn uniform(self) -> bool {
        false
    }
    /// Window sums of `V::LANES` pixels whose windows start at column `x`.
    fn sums<V: U8x>(self, lo: &[u8], hi: &[u8], x: usize) -> [[I32Of<V>; 2]; 2];
}

#[derive(Clone, Copy)]
struct BoxTaps {
    radius: usize,
}

impl Taps for BoxTaps {
    fn radius(self) -> usize {
        self.radius
    }

    fn weight(self, _: usize) -> u32 {
        1
    }

    fn uniform(self) -> bool {
        true
    }

    #[inline(always)]
    fn sums<V: U8x>(self, lo: &[u8], hi: &[u8], x: usize) -> [[I32Of<V>; 2]; 2] {
        // Columns hold at most `side * 255`; `group` of them still fit
        // 16-bit lanes before widening.
        let side = self.radius * 2 + 1;
        let group = (i16::MAX as usize / (side * 255)).max(1);
        let mut sums = [[I32Of::<V>::splat(0); 2]; 2];
        let mut tap = 0;
        while tap < side {
            let end = (tap + group).min(side);
            let mut partial = load_sums::<V>(lo, hi, x + tap);
            for column in tap + 1..end {
                let next = load_sums::<V>(lo, hi, x + column);
                partial = [
                    partial[0].wrapping_add(next[0]),
                    partial[1].wrapping_add(next[1]),
                ];
            }
            add_i32::<V>(&mut sums, partial);
            tap = end;
        }
        sums
    }
}

#[derive(Clone, Copy)]
struct Binomial3Taps;

impl Taps for Binomial3Taps {
    fn radius(self) -> usize {
        3
    }

    fn weight(self, tap: usize) -> u32 {
        BINOMIAL3[tap]
    }

    #[inline(always)]
    fn sums<V: U8x>(self, lo: &[u8], hi: &[u8], x: usize) -> [[I32Of<V>; 2]; 2] {
        // Columns hold at most `64 * 255`, so each symmetric pair still
        // fits 16-bit lanes; the weights apply at 32 bits.
        let mut sums = [[I32Of::<V>::splat(0); 2]; 2];
        add_weighted_pair::<V>(&mut sums, lo, hi, x, 0, 1);
        add_weighted_pair::<V>(&mut sums, lo, hi, x, 1, 6);
        add_weighted_pair::<V>(&mut sums, lo, hi, x, 2, 15);
        let centre = load_sums::<V>(lo, hi, x + 3);
        add_weighted::<V>(&mut sums, centre, 20);
        sums
    }
}

/// Adds `weight * (column[left] + column[6 - left])` to `sums`.
#[inline(always)]
fn add_weighted_pair<V: U8x>(
    sums: &mut [[I32Of<V>; 2]; 2],
    lo: &[u8],
    hi: &[u8],
    x: usize,
    left: usize,
    weight: i32,
) {
    let (a, b) = (
        load_sums::<V>(lo, hi, x + left),
        load_sums::<V>(lo, hi, x + 6 - left),
    );
    add_weighted::<V>(
        sums,
        [a[0].wrapping_add(b[0]), a[1].wrapping_add(b[1])],
        weight,
    );
}

#[inline(always)]
fn add_weighted<V: U8x>(sums: &mut [[I32Of<V>; 2]; 2], part: [V::I16; 2], weight: i32) {
    let weight = I32Of::<V>::splat(weight);
    for (sum, part) in sums.iter_mut().zip(part) {
        let wide = part.widen();
        *sum = [
            sum[0].wrapping_add(wide[0].wrapping_mul(weight)),
            sum[1].wrapping_add(wide[1].wrapping_mul(weight)),
        ];
    }
}

/// One output row: vector interior, scalar clipped edges. `vertical` is
/// the total weight of the rows in the planes.
fn threshold_row<R: WindowRule, T: Taps>(
    rule: R,
    taps: T,
    vertical: u32,
    lo: &[u8],
    hi: &[u8],
    values: &[u8],
    dst: &mut [u8],
) {
    let width = dst.len();
    let radius = taps.radius();
    let (left, right) = if width > radius * 2 {
        (radius, width - radius)
    } else {
        (width, width)
    };
    if taps.uniform() && width > radius * 2 {
        // Clipped box windows slide: each left-edge window gains its right
        // column and each right-edge window loses its left one.
        let mut sum: u32 = (0..radius.min(width))
            .map(|xx| column_sum(lo, hi, xx))
            .sum();
        for x in 0..left {
            if x + radius < width {
                sum += column_sum(lo, hi, x + radius);
            }
            let count = (x + radius + 1).min(width) as u32;
            dst[x] = rule.scalar(values[x], sum, (count * vertical).max(1));
        }
        if right < width {
            let first = right.saturating_sub(radius);
            let mut sum: u32 = (first..width).map(|xx| column_sum(lo, hi, xx)).sum();
            for x in right..width {
                let x0 = x.saturating_sub(radius);
                if x0 > first && x > right {
                    sum -= column_sum(lo, hi, x0 - 1);
                }
                let count = (width - x0) as u32;
                dst[x] = rule.scalar(values[x], sum, (count * vertical).max(1));
            }
        }
    } else {
        for x in (0..left).chain(right..width) {
            let (x0, x1) = (x.saturating_sub(radius), (x + radius + 1).min(width));
            let (mut sum, mut weight) = (0, 0);
            for xx in x0..x1 {
                let w = taps.weight(xx + radius - x);
                sum += w * column_sum(lo, hi, xx);
                weight += w;
            }
            dst[x] = rule.scalar(values[x], sum, (weight * vertical).max(1));
        }
    }
    note(CvBackendKind::Scalar, width - (right - left));
    if right == left {
        return;
    }

    struct Interior<'a, R, T> {
        rule: R,
        taps: T,
        count: i32,
        lo: &'a [u8],
        hi: &'a [u8],
        values: &'a [u8],
        dst: &'a mut [u8],
    }
    impl<R: WindowRule, T: Taps> Interior<'_, R, T> {
        /// The rule's 16-bit mask for one widened half of the lanes.
        #[inline(always)]
        fn half<V: U8x>(&self, values: V::I16, sums: [I32Of<V>; 2]) -> V::I16 {
            let values = values.widen();
            I16x::narrow_sat([
                self.rule.on::<V>(values[0], sums[0], self.count),
                self.rule.on::<V>(values[1], sums[1], self.count),
            ])
        }

        /// Output lanes for interior pixels `x..x + V::LANES`, whose windows
        /// start at plane column `x`.
        #[inline(always)]
        fn block<V: U8x>(&mut self, x: usize) {
            let sums = self.taps.sums::<V>(self.lo, self.hi, x);
            let values = V::load(&self.values[x..]).widen();
            let on = [
                self.half::<V>(values[0], sums[0]),
                self.half::<V>(values[1], sums[1]),
            ];
            V::narrow_mask(on)
                .xor(V::splat(self.rule.invert()))
                .store(&mut self.dst[x..]);
        }
    }
    impl<R: WindowRule, T: Taps> U8Kernel for Interior<'_, R, T> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(mut self) {
            // Each output reads only the planes and values, so a short tail
            // reruns the register that ends the row instead of single lanes,
            // whose windows cost a full tap sum each.
            let width = self.dst.len();
            let (blocks, tail) = crate::luma_vector::block_starts(width, V::LANES);
            for x in blocks {
                self.block::<V>(x);
            }
            for x in tail {
                self.block::<Lane1>(x);
            }
        }
    }
    let full_weight: u32 = (0..=radius * 2).map(|tap| taps.weight(tap)).sum();
    let ((), backend) = dispatch(Interior {
        rule,
        taps,
        count: (full_weight * vertical).max(1) as i32,
        lo,
        hi,
        values: &values[left..right],
        dst: &mut dst[left..right],
    });
    note(backend, right - left);
}

/// The adaptive-mean rule: on where `value + offset` is at least the window
/// mean rounded to nearest, i.e. `sum + count / 2 < (value + offset + 1) *
/// count`; a negative `value + offset` makes the right side non-positive.
#[derive(Clone, Copy)]
pub(crate) struct MeanRule {
    pub(crate) offset: i16,
    pub(crate) polarity: crate::ThresholdPolarity,
}

impl WindowRule for MeanRule {
    #[inline(always)]
    fn on<V: U8x>(self, value: I32Of<V>, sum: I32Of<V>, count: i32) -> I32Of<V> {
        let k = I32Of::<V>::splat;
        let upper = value
            .wrapping_add(k(i32::from(self.offset) + 1))
            .wrapping_mul(k(count));
        upper.gt_mask(sum.wrapping_add(k(count / 2)))
    }

    fn scalar(self, value: u8, sum: u32, count: u32) -> u8 {
        super::mean_threshold_value(value, sum, count, self.offset, self.polarity)
    }

    fn invert(self) -> u8 {
        super::threshold_polarity_value(0, self.polarity)
    }

    fn fits(self, count: usize) -> bool {
        // `(255 + offset + 1) * count` and `255 * count + count / 2`.
        (256 + i64::from(self.offset).abs()) * count as i64 <= i64::from(i32::MAX)
    }
}

/// The Bradley-Roth rule: on where `value * count * 1000 > sum * keep_milli`.
#[derive(Clone, Copy)]
pub(crate) struct BradleyRothRule {
    pub(crate) keep_milli: i32,
}

impl WindowRule for BradleyRothRule {
    #[inline(always)]
    fn on<V: U8x>(self, value: I32Of<V>, sum: I32Of<V>, count: i32) -> I32Of<V> {
        let k = I32Of::<V>::splat;
        value
            .wrapping_mul(k(count * 1000))
            .gt_mask(sum.wrapping_mul(k(self.keep_milli)))
    }

    fn scalar(self, value: u8, sum: u32, count: u32) -> u8 {
        let lhs = u64::from(value) * u64::from(count) * 1000;
        let rhs = u64::from(sum) * self.keep_milli as u64;
        if lhs <= rhs { 0 } else { 255 }
    }

    fn fits(self, count: usize) -> bool {
        255 * 1000 * count as i64 <= i64::from(i32::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ThresholdPolarity;
    use eidos_frame::{LumaPolicy, luma_source};
    use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};

    /// The rule over the weighted window straight from the definition;
    /// `weights` has `2r + 1` entries and applies on both axes.
    fn reference<R: WindowRule>(rule: R, weights: &[u32], luma: &[Vec<u8>]) -> Vec<Vec<u8>> {
        let radius = weights.len() / 2;
        let height = luma.len();
        let width = luma.first().map_or(0, Vec::len);
        (0..height)
            .map(|y| {
                (0..width)
                    .map(|x| {
                        let (mut sum, mut count) = (0, 0);
                        for yy in y.saturating_sub(radius)..(y + radius + 1).min(height) {
                            for xx in x.saturating_sub(radius)..(x + radius + 1).min(width) {
                                let w = weights[yy + radius - y] * weights[xx + radius - x];
                                sum += w * u32::from(luma[yy][xx]);
                                count += w;
                            }
                        }
                        rule.scalar(luma[y][x], sum, count)
                    })
                    .collect()
            })
            .collect()
    }

    fn check<R: WindowRule>(
        rule: R,
        radius: Option<usize>,
        format: FixtureFormat,
        width: usize,
        height: usize,
    ) {
        let size = FixtureSize {
            width: width as u32,
            height: height as u32,
        };
        let mut src = FrameFixture::new(size).format(format).build().expect("src");
        src.visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                for (x, value) in row.data().iter_mut().enumerate() {
                    // Mostly extremes, so windows reach all-0 and all-255 sums.
                    *value = match (x * 7 + y * 13) % 5 {
                        0 => 0,
                        1 | 2 => 255,
                        _ => (x * 37 + y * 101) as u8,
                    };
                }
            });
        let source = luma_source(&src, LumaPolicy::PreferNative).expect("source");
        let rows = source.rows().expect("rows");
        let luma: Vec<Vec<u8>> = (0..height)
            .map(|y| {
                let row = rows.row(y).expect("row");
                (0..width).map(|x| row.value(x).expect("value")).collect()
            })
            .collect();
        let mut dst = FrameFixture::new(size).build_mask().expect("dst");
        let mut buffer = vec![0u8; window_threshold_buffer_len(&rows)];
        let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0).expect("dst rows");
        let weights = match radius {
            Some(radius) => {
                box_threshold_rows(rule, radius, rows, &mut dst_rows, 0..height, &mut buffer)
                    .expect("box threshold");
                vec![1; radius * 2 + 1]
            }
            None => {
                binomial3_threshold_rows(rule, rows, &mut dst_rows, &mut buffer)
                    .expect("binomial threshold");
                BINOMIAL3.to_vec()
            }
        };
        let actual: Vec<Vec<u8>> = (0..height)
            .map(|y| {
                let rows = dst.as_frame().visible_rows(0).expect("dst rows");
                rows.row(y).expect("row").data()[..width].to_vec()
            })
            .collect();
        assert_eq!(
            actual,
            reference(rule, &weights, &luma),
            "{format:?} {width}x{height} radius {radius:?}"
        );
    }

    #[test]
    fn window_rows_match_the_scalar_rules_for_every_layout_tail_and_edge() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.mask.threshold_adaptive_gaussian",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.mask.threshold_adaptive_gaussian",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.mask.threshold_adaptive_gaussian",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.mask.threshold_adaptive_gaussian",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.mask.threshold_adaptive_gaussian",
                    daedalus_accel::Backend::X86Sse2,
                ),
                (
                    "eidos.mask.threshold_adaptive_mean_radius8",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.mask.threshold_adaptive_mean_radius8",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.mask.threshold_adaptive_mean_radius8",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.mask.threshold_adaptive_mean_radius8",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.mask.threshold_adaptive_mean_radius8",
                    daedalus_accel::Backend::X86Sse2,
                ),
                (
                    "eidos.mask.threshold_bradley_roth",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.mask.threshold_bradley_roth",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.mask.threshold_bradley_roth",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.mask.threshold_bradley_roth",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.mask.threshold_bradley_roth",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                let rules = [
                    MeanRule {
                        offset: 5,
                        polarity: ThresholdPolarity::Binary,
                    },
                    MeanRule {
                        offset: -300,
                        polarity: ThresholdPolarity::BinaryInv,
                    },
                    MeanRule {
                        offset: 255,
                        polarity: ThresholdPolarity::Binary,
                    },
                    MeanRule {
                        offset: 0,
                        polarity: ThresholdPolarity::BinaryInv,
                    },
                ];
                for format in [
                    FixtureFormat::R8,
                    FixtureFormat::Yuyv,
                    FixtureFormat::Rgb3,
                    FixtureFormat::Bgra,
                ] {
                    for width in (1..70).chain([257]) {
                        let height = 1 + width % 19;
                        for rule in rules {
                            check(rule, None, format, width, height);
                            for radius in [1, 3, 8] {
                                check(rule, Some(radius), format, width, height);
                            }
                        }
                        for keep_milli in [0, 850, 1000] {
                            for radius in [1, 3, 8] {
                                let rule = BradleyRothRule { keep_milli };
                                check(rule, Some(radius), format, width, height);
                            }
                        }
                    }
                }
                check(
                    MeanRule {
                        offset: 5,
                        polarity: ThresholdPolarity::Binary,
                    },
                    Some(MAX_PLANE_RADIUS),
                    FixtureFormat::R8,
                    300,
                    140,
                );
            },
        );
    }
}
