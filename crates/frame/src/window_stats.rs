//! Box-window mean and variance rows on the vector layer.
//!
//! Local-statistics kernels (Sauvola and Niblack thresholds, mean/stddev
//! normalizers) read, per pixel, the sum and the sum of squares of the luma
//! in a `(2 radius + 1)^2` window clipped at the frame edges. Here both come
//! from prefix rows over `x`: a window's sums are `band(x1) - band(x0)`,
//! where a band is one prefix row (column sums of a sliding row window) or
//! the difference of two integral-image rows. Everything is wrapping 32-bit
//! arithmetic, which is exact while a window's true sum of squares fits
//! `i32` ([`window_fits`]).
//!
//! [`window_row`] then runs a [`WindowRule`] on every interior pixel in
//! vector lanes and on the clipped edge pixels as scalar code, noting both
//! with [`crate::backend_tally`]. Column sums accumulate lane-parallel
//! ([`update_columns`]); prefix rows ([`prefix_rows`]) and integral rows are
//! sequential along a row and stay scalar.

#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{CvBackendKind, EidosResult, VisibleRowsMut};

use crate::backend_tally::note;
use crate::vector::{F32Of, F32x, I16x, I32Of, I32x, Lane1, U8Kernel, U8x, dispatch};
use crate::worker_scratch::WorkerScratchPool;
use crate::{LumaRows, LumaSourceKind};

/// Whether every clipped window of a `width x height` frame keeps its sum of
/// squares inside `i32`. Callers keep their scalar route otherwise.
pub fn window_fits(radius: usize, width: usize, height: usize) -> bool {
    let side = radius.saturating_mul(2).saturating_add(1);
    let count = side.min(width.max(1)) as u64 * side.min(height.max(1)) as u64;
    count * 255 * 255 <= i32::MAX as u64
}

/// Whether a scalar `u32` luma integral of the frame, read in pairs, never
/// saturates, so it agrees with the wrapping [`IntegralRows`].
pub fn integral_fits(width: usize, height: usize) -> bool {
    width as u64 * height as u64 * 255 * 2 <= u64::from(u32::MAX)
}

/// The backend [`dispatch`] selects on this build and machine. Kernels that
/// measure slower than plain loops on some backends (typically the portable
/// arrays, reported as `ScalarSpecialized`) choose their route once per
/// frame with this.
pub fn dispatched_backend() -> CvBackendKind {
    struct Probe;
    impl U8Kernel for Probe {
        type Output = ();
        fn run<V: U8x>(self) {}
    }
    dispatch(Probe).1
}

/// A per-pixel rule over a window's luma sum and sum of squares.
pub trait WindowRule: Copy {
    /// Output lanes (`0..=255`) for pixels of luma `value` whose windows of
    /// `count` pixels sum to `sum` and `squares`.
    fn lanes<V: U8x>(
        self,
        value: I32Of<V>,
        sum: I32Of<V>,
        squares: I32Of<V>,
        count: i32,
    ) -> I32Of<V>;
    /// The same rule as scalar code, for the clipped edge windows.
    fn scalar(self, value: u8, sum: u32, squares: u64, count: u32) -> u8;
}

/// `sum / count` and `(squares / count - mean^2).max(0)` in `f32` lanes,
/// the operation order of the scalar local-statistics kernels.
#[inline(always)]
pub fn mean_variance<V: U8x>(sum: I32Of<V>, squares: I32Of<V>, count: i32) -> (F32Of<V>, F32Of<V>) {
    let count = F32Of::<V>::splat(count as f32);
    let mean = sum.to_f32().div(count);
    let variance = squares
        .to_f32()
        .div(count)
        .sub(mean.mul(mean))
        .max(F32Of::<V>::splat(0.0));
    (mean, variance)
}

/// A prefix row over `x`, optionally minus a second one: `band(x) =
/// upper[x] - lower[x]`.
#[derive(Clone, Copy)]
pub struct Band<'a> {
    pub upper: &'a [i32],
    pub lower: Option<&'a [i32]>,
}

impl Band<'_> {
    fn at(self, x: usize) -> i32 {
        let lower = self.lower.map_or(0, |lower| lower[x]);
        self.upper[x].wrapping_sub(lower)
    }

    /// `band(x1) - band(x0)` for `V::LANES` pixels, in doubly widened order.
    #[inline(always)]
    fn window<V: U8x>(self, x1: usize, x0: usize) -> [[I32Of<V>; 2]; 2] {
        let mut sums = V::load_i32_wide(&self.upper[x1..]);
        sub_quarters::<V>(&mut sums, V::load_i32_wide(&self.upper[x0..]));
        if let Some(lower) = self.lower {
            sub_quarters::<V>(&mut sums, V::load_i32_wide(&lower[x1..]));
            let back = V::load_i32_wide(&lower[x0..]);
            for half in 0..2 {
                for quarter in 0..2 {
                    sums[half][quarter] = sums[half][quarter].wrapping_add(back[half][quarter]);
                }
            }
        }
        sums
    }
}

/// Widens a register twice, in the lane order of [`U8x::load_i32_wide`].
#[inline(always)]
pub fn wide_quarters<V: U8x>(value: V) -> [[I32Of<V>; 2]; 2] {
    let [low, high] = value.widen();
    [low.widen(), high.widen()]
}

/// Inverse of [`wide_quarters`], clamping every lane to `0..=255`.
#[inline(always)]
pub fn narrow_quarters<V: U8x>(quarters: [[I32Of<V>; 2]; 2]) -> V {
    let [low, high] = quarters;
    V::narrow_sat([I16x::narrow_sat(low), I16x::narrow_sat(high)])
}

#[inline(always)]
fn sub_quarters<V: U8x>(sums: &mut [[I32Of<V>; 2]; 2], other: [[I32Of<V>; 2]; 2]) {
    for half in 0..2 {
        for quarter in 0..2 {
            sums[half][quarter] = sums[half][quarter].wrapping_sub(other[half][quarter]);
        }
    }
}

/// One output row: the window sums of pixel `x` are `sums`/`squares` over
/// `x - radius..x + radius + 1` clipped to the row, times `rows` window rows.
#[derive(Clone, Copy)]
pub struct WindowRow<'a> {
    pub values: &'a [u8],
    pub sums: Band<'a>,
    pub squares: Band<'a>,
    pub radius: usize,
    pub rows: u32,
}

/// Runs `rule` over `row` into `dst` (the row's width): vector interior,
/// scalar clipped edges.
pub fn window_row<R: WindowRule>(rule: R, row: WindowRow<'_>, dst: &mut [u8]) {
    let width = dst.len();
    let radius = row.radius;
    let (left, right) = if width > radius * 2 {
        (radius, width - radius)
    } else {
        (width, width)
    };
    for x in (0..left).chain(right..width) {
        let (x0, x1) = (x.saturating_sub(radius), (x + radius + 1).min(width));
        let sum = row.sums.at(x1).wrapping_sub(row.sums.at(x0)) as u32;
        let squares = row.squares.at(x1).wrapping_sub(row.squares.at(x0)) as u32;
        let count = (x1 - x0) as u32 * row.rows;
        dst[x] = rule.scalar(row.values[x], sum, u64::from(squares), count);
    }
    if right == left {
        note(CvBackendKind::Scalar, width);
        return;
    }
    let (vector, backend) = dispatch(Interior {
        rule,
        row,
        count: ((radius * 2 + 1) as u32 * row.rows) as i32,
        start: left,
        dst: &mut dst[..right],
    });
    note(backend, vector);
    note(CvBackendKind::Scalar, width - vector);
}

struct Interior<'a, R> {
    rule: R,
    row: WindowRow<'a>,
    count: i32,
    start: usize,
    dst: &'a mut [u8],
}

impl<R: WindowRule> Interior<'_, R> {
    #[inline(always)]
    fn block<V: U8x>(&mut self, x: usize) {
        let radius = self.row.radius;
        let (x1, x0) = (x + radius + 1, x - radius);
        let sums = self.row.sums.window::<V>(x1, x0);
        let squares = self.row.squares.window::<V>(x1, x0);
        let values = wide_quarters::<V>(V::load(&self.row.values[x..]));
        let mut out = values;
        for half in 0..2 {
            for quarter in 0..2 {
                out[half][quarter] = self.rule.lanes::<V>(
                    values[half][quarter],
                    sums[half][quarter],
                    squares[half][quarter],
                    self.count,
                );
            }
        }
        narrow_quarters::<V>(out).store(&mut self.dst[x..]);
    }
}

impl<R: WindowRule> U8Kernel for Interior<'_, R> {
    /// Pixels written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let end = self.dst.len();
        let mut x = self.start;
        while x + V::LANES <= end {
            self.block::<V>(x);
            x += V::LANES;
        }
        let vector = x - self.start;
        while x < end {
            self.block::<Lane1>(x);
            x += 1;
        }
        vector
    }
}

/// Adds the luma of `add` to, and removes that of `sub` from, the column
/// sums and sums of squares. Plain loops: LLVM vectorizes them better than
/// the `i32` round trip through [`U8x::load_i32_wide`] (measured about 7x
/// faster on the portable arrays and on AVX2).
pub fn update_columns(
    sums: &mut [i32],
    squares: &mut [i32],
    add: Option<&[u8]>,
    sub: Option<&[u8]>,
) {
    let width = sums.len().min(squares.len());
    let (sums, squares) = (&mut sums[..width], &mut squares[..width]);
    if let Some(add) = add {
        for ((sum, square), &value) in sums.iter_mut().zip(squares.iter_mut()).zip(&add[..width]) {
            let value = i32::from(value);
            *sum = sum.wrapping_add(value);
            *square = square.wrapping_add(value * value);
        }
    }
    if let Some(sub) = sub {
        for ((sum, square), &value) in sums.iter_mut().zip(squares.iter_mut()).zip(&sub[..width]) {
            let value = i32::from(value);
            *sum = sum.wrapping_sub(value);
            *square = square.wrapping_sub(value * value);
        }
    }
}

/// Writes the wrapping prefix sums `sum_prefix[x] = sums[0] + .. +
/// sums[x - 1]` for `x` in `0..=sums.len()`, and likewise for `squares`.
/// Both chains run in one loop so they overlap.
pub fn prefix_rows(
    sums: &[i32],
    squares: &[i32],
    sum_prefix: &mut [i32],
    square_prefix: &mut [i32],
) {
    let width = sums.len();
    let (sums, squares) = (&sums[..width], &squares[..width]);
    let (sum_prefix, square_prefix) = (&mut sum_prefix[..=width], &mut square_prefix[..=width]);
    let (mut sum, mut square) = (0i32, 0i32);
    sum_prefix[0] = 0;
    square_prefix[0] = 0;
    for x in 0..width {
        sum = sum.wrapping_add(sums[x]);
        square = square.wrapping_add(squares[x]);
        sum_prefix[x + 1] = sum;
        square_prefix[x + 1] = square;
    }
}

/// Retained buffers of the window routes.
#[derive(Default)]
pub struct WindowStatsBuffers {
    words: Vec<i32>,
    luma: Vec<u8>,
    /// Which row each ring slot holds.
    tags: Vec<usize>,
}

impl WindowStatsBuffers {
    pub const fn new() -> Self {
        Self {
            words: Vec::new(),
            luma: Vec::new(),
            tags: Vec::new(),
        }
    }

    pub fn capacity_bytes(&self) -> usize {
        self.words
            .capacity()
            .saturating_mul(core::mem::size_of::<i32>())
            .saturating_add(self.luma.capacity())
            .saturating_add(
                self.tags
                    .capacity()
                    .saturating_mul(core::mem::size_of::<usize>()),
            )
    }

    /// Zeroed `i32` words and at least `luma` bytes.
    fn split(&mut self, words: usize, luma: usize) -> (&mut [i32], &mut [u8]) {
        Self::split_parts(&mut self.words, &mut self.luma, words, luma)
    }

    fn split_parts<'a>(
        word_buffer: &'a mut Vec<i32>,
        luma_buffer: &'a mut Vec<u8>,
        words: usize,
        luma: usize,
    ) -> (&'a mut [i32], &'a mut [u8]) {
        word_buffer.clear();
        word_buffer.resize(words, 0);
        if luma_buffer.len() < luma {
            luma_buffer.resize(luma, 0);
        }
        (word_buffer, luma_buffer)
    }

    /// [`Self::split`] and `slots` ring tags, all marked empty.
    fn split_ring(
        &mut self,
        words: usize,
        luma: usize,
        slots: usize,
    ) -> (&mut [i32], &mut [u8], &mut [usize]) {
        self.tags.clear();
        self.tags.resize(slots, usize::MAX);
        let (words, luma) = Self::split_parts(&mut self.words, &mut self.luma, words, luma);
        (words, luma, &mut self.tags)
    }
}

/// Luma rows read in order: native planes borrowed, other layouts
/// materialized into a ring of `slots` rows.
struct LumaRing<'a, 'r> {
    src: &'a LumaRows<'r>,
    ring: &'a mut [u8],
    tags: &'a mut [usize],
}

impl LumaRing<'_, '_> {
    fn native(&self) -> bool {
        matches!(
            self.src.kind(),
            LumaSourceKind::Native | LumaSourceKind::Nv12
        )
    }

    /// Materializes row `y` unless it is native or already in its slot.
    fn load(&mut self, y: usize) -> EidosResult<()> {
        if self.native() {
            return Ok(());
        }
        let width = self.src.width();
        let slot = y % self.tags.len();
        if self.tags[slot] != y {
            self.src
                .row(y)?
                .copy_luma_to(&mut self.ring[slot * width..(slot + 1) * width])?;
            self.tags[slot] = y;
        }
        Ok(())
    }

    /// Row `y`, which [`LumaRing::load`] made current.
    // Clippy's lazy-evaluation lint assumes building the error is free, but
    // EidosError has drop glue: built eagerly, every call drops it again.
    #[allow(clippy::unnecessary_lazy_evaluations)]
    fn row(&self, y: usize) -> EidosResult<&[u8]> {
        let width = self.src.width();
        if self.native() {
            return self.src.row(y)?.data().get(..width).ok_or_else(|| {
                eidos_core::EidosError::InvalidFrameDescriptor {
                    reason: "window statistics luma row is shorter than its width",
                }
            });
        }
        let slot = y % self.tags.len();
        Ok(&self.ring[slot * width..(slot + 1) * width])
    }
}

/// Runs `rule` over every pixel of `src` into `dst` with a sliding box of
/// `radius`: column sums slide down the frame one row at a time.
pub fn box_window_rows<R: WindowRule>(
    rule: R,
    radius: usize,
    src: &LumaRows<'_>,
    dst: &mut VisibleRowsMut<'_>,
    buffers: &mut WindowStatsBuffers,
) -> EidosResult<()> {
    let (width, height) = (src.width(), src.len());
    if width == 0 || height == 0 {
        return Ok(());
    }
    // The ring holds the rows entering and leaving the window and the
    // centre; native rows are read in place.
    let slots = (radius * 2 + 2).min(height);
    let native = matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12);
    let ring_len = if native { 0 } else { slots * width };
    let tag_slots = if native { 0 } else { slots };
    let (words, ring, tags) = buffers.split_ring(4 * width + 2, ring_len, tag_slots);
    let (columns, prefix) = words.split_at_mut(2 * width);
    let (sums, squares) = columns.split_at_mut(width);
    let (sum_prefix, square_prefix) = prefix.split_at_mut(width + 1);
    let mut luma = LumaRing { src, ring, tags };
    let mut summed = 0..0;
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        result = (|| {
            let window = y.saturating_sub(radius)..(y + radius + 1).min(height);
            while summed.end < window.end {
                luma.load(summed.end)?;
                let leaving = summed.start < window.start;
                if leaving {
                    luma.load(summed.start)?;
                }
                let add = luma.row(summed.end)?;
                let sub = if leaving {
                    summed.start += 1;
                    Some(luma.row(summed.start - 1)?)
                } else {
                    None
                };
                update_columns(sums, squares, Some(add), sub);
                summed.end += 1;
            }
            while summed.start < window.start {
                luma.load(summed.start)?;
                update_columns(sums, squares, None, Some(luma.row(summed.start)?));
                summed.start += 1;
            }
            prefix_rows(sums, squares, sum_prefix, square_prefix);
            luma.load(y)?;
            let dst = dst_row.data().get_mut(..width).ok_or(
                eidos_core::EidosError::InvalidFrameDescriptor {
                    reason: "window statistics destination row is shorter than its width",
                },
            )?;
            let row = WindowRow {
                values: luma.row(y)?,
                sums: Band {
                    upper: sum_prefix,
                    lower: None,
                },
                squares: Band {
                    upper: square_prefix,
                    lower: None,
                },
                radius,
                rows: window.len() as u32,
            };
            window_row(rule, row, dst);
            Ok(())
        })();
    });
    result
}

/// An integral image of luma and squared luma: `(width + 1) x (height + 1)`
/// wrapping `i32` sums of everything above and left of each corner.
pub struct IntegralRows<'a> {
    width: usize,
    height: usize,
    sums: &'a mut [i32],
    squares: &'a mut [i32],
}

impl<'a> IntegralRows<'a> {
    /// Zeroed integral planes for a `width x height` frame, and a spare
    /// row of `width` bytes.
    pub fn new(
        buffers: &'a mut WindowStatsBuffers,
        width: usize,
        height: usize,
    ) -> (Self, &'a mut [u8]) {
        let plane = (width + 1) * (height + 1);
        let (words, row) = buffers.split(plane * 2, width);
        let (sums, squares) = words.split_at_mut(plane);
        let integral = Self {
            width,
            height,
            sums,
            squares,
        };
        (integral, &mut row[..width])
    }

    /// Adds luma row `y` (rows go in order from 0).
    pub fn push_row(&mut self, y: usize, luma: &[u8]) {
        let stride = self.width + 1;
        let (above, below) = self.sums.split_at_mut((y + 1) * stride);
        let (above_squares, below_squares) = self.squares.split_at_mut((y + 1) * stride);
        // Column 0 of every integral row stays zero; columns 1..=width
        // take the row's running sums. One slice of each length up front,
        // so the loop runs without per-pixel index checks.
        let above = &above[y * stride + 1..];
        let above_squares = &above_squares[y * stride + 1..];
        let below = &mut below[1..stride];
        let below_squares = &mut below_squares[1..stride];
        let (mut sum, mut squares) = (0i32, 0i32);
        for ((((&value, below), &above), below_squares), &above_squares) in luma[..self.width]
            .iter()
            .zip(below.iter_mut())
            .zip(above)
            .zip(below_squares.iter_mut())
            .zip(above_squares)
        {
            let value = i32::from(value);
            sum = sum.wrapping_add(value);
            squares = squares.wrapping_add(value * value);
            *below = above.wrapping_add(sum);
            *below_squares = above_squares.wrapping_add(squares);
        }
    }

    /// Runs `rule` over row `y`, whose luma is `values`, into `dst`.
    pub fn window_row<'b, R: WindowRule>(
        &'b self,
        rule: R,
        radius: usize,
        y: usize,
        values: &[u8],
        dst: &mut [u8],
    ) {
        let stride = self.width + 1;
        let (y0, y1) = (y.saturating_sub(radius), (y + radius + 1).min(self.height));
        let band = |plane: &'b [i32]| Band {
            upper: &plane[y1 * stride..(y1 + 1) * stride],
            lower: Some(&plane[y0 * stride..(y0 + 1) * stride]),
        };
        let (sums, squares): (&'b [i32], &'b [i32]) = (self.sums, self.squares);
        window_row(
            rule,
            WindowRow {
                values,
                sums: band(sums),
                squares: band(squares),
                radius,
                rows: (y1 - y0) as u32,
            },
            dst,
        );
    }
}

/// Runs `rule` over every pixel of `src` into `dst` with a box of `radius`
/// read from a full-frame integral image.
pub fn integral_window_rows<R: WindowRule>(
    rule: R,
    radius: usize,
    src: &LumaRows<'_>,
    dst: &mut VisibleRowsMut<'_>,
    buffers: &mut WindowStatsBuffers,
) -> EidosResult<()> {
    let (width, height) = (src.width(), src.len());
    if width == 0 || height == 0 {
        return Ok(());
    }
    let (mut integral, spare) = IntegralRows::new(buffers, width, height);
    let mut tag = [usize::MAX];
    let mut luma = LumaRing {
        src,
        ring: spare,
        tags: &mut tag,
    };
    for y in 0..height {
        luma.load(y)?;
        integral.push_row(y, luma.row(y)?);
    }
    let mut result = Ok(());
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        result = (|| {
            luma.load(y)?;
            let dst = dst_row.data().get_mut(..width).ok_or(
                eidos_core::EidosError::InvalidFrameDescriptor {
                    reason: "window statistics destination row is shorter than its width",
                },
            )?;
            integral.window_row(rule, radius, y, luma.row(y)?, dst);
            Ok(())
        })();
    });
    result
}

/// [`box_window_rows`] on the row executor for native luma rows (callers
/// decode derived luma first, e.g. with [`crate::derived_luma`]). Each task
/// slides its own column sums down its band, starting from the window of its
/// first row; the sums are exact integers, so the output equals the serial
/// route's. Task buffers come from `pool` and return to it.
pub fn box_window_rows_parallel<R: WindowRule + Sync>(
    rule: R,
    radius: usize,
    src: &LumaRows<'_>,
    dst: &mut crate::FrameLease,
    pool: &WorkerScratchPool<Vec<i32>>,
) -> EidosResult<crate::row_execution::RowExecutionReport> {
    let (width, height) = (src.width(), src.len());
    if !matches!(src.kind(), LumaSourceKind::Native | LumaSourceKind::Nv12) {
        return Err(eidos_core::EidosError::InvalidFrameDescriptor {
            reason: "parallel window statistics require native luma rows",
        });
    }
    let row = |y: usize| {
        src.row(y)?
            .data()
            .get(..width)
            .ok_or(eidos_core::EidosError::InvalidFrameDescriptor {
                reason: "window statistics luma row is shorter than its width",
            })
    };
    crate::row_execution::for_each_visible_row_mut_with_state(
        dst,
        0,
        || (pool.take(), None::<core::ops::Range<usize>>),
        |(words, summed), y, dst_row| {
            let window = y.saturating_sub(radius)..(y + radius + 1).min(height);
            // A task's first row, or a row behind its window, starts over.
            if summed
                .as_ref()
                .is_none_or(|summed| summed.start > window.start)
            {
                words.clear();
                words.resize(4 * width + 2, 0);
                *summed = Some(window.start..window.start);
            }
            let summed = summed.as_mut().expect("summed rows set above");
            let (columns, prefix) = words.split_at_mut(2 * width);
            let (sums, squares) = columns.split_at_mut(width);
            let (sum_prefix, square_prefix) = prefix.split_at_mut(width + 1);
            while summed.end < window.end {
                let sub = if summed.start < window.start {
                    summed.start += 1;
                    Some(row(summed.start - 1)?)
                } else {
                    None
                };
                update_columns(sums, squares, Some(row(summed.end)?), sub);
                summed.end += 1;
            }
            while summed.start < window.start {
                update_columns(sums, squares, None, Some(row(summed.start)?));
                summed.start += 1;
            }
            prefix_rows(sums, squares, sum_prefix, square_prefix);
            let dst =
                dst_row
                    .get_mut(..width)
                    .ok_or(eidos_core::EidosError::InvalidFrameDescriptor {
                        reason: "window statistics destination row is shorter than its width",
                    })?;
            let window_rows = WindowRow {
                values: row(y)?,
                sums: Band {
                    upper: sum_prefix,
                    lower: None,
                },
                squares: Band {
                    upper: square_prefix,
                    lower: None,
                },
                radius,
                rows: window.len() as u32,
            };
            window_row(rule, window_rows, dst);
            Ok(())
        },
    )
}
/// Op-owned state of [`box_window_rows_parallel`]: the decoded plane of a
/// derived-luma source and the task buffers, both reused across calls.
#[derive(Default)]
pub struct ParallelWindowStats {
    luma: crate::derived_luma::DerivedLumaPlane,
    words: WorkerScratchPool<Vec<i32>>,
}

impl ParallelWindowStats {
    pub const fn new() -> Self {
        Self {
            luma: crate::derived_luma::DerivedLumaPlane::new(),
            words: WorkerScratchPool::new(),
        }
    }

    pub fn capacity_bytes(&self) -> usize {
        self.luma.capacity_bytes()
            + self
                .words
                .retained_bytes(|words| words.capacity() * core::mem::size_of::<i32>())
    }

    /// Runs `rule` over `src` into `dst` on the row executor, decoding
    /// derived luma first; `None` when the automatic scheduler would stay
    /// serial, the sums do not fit or the shapes differ, leaving the call to
    /// the serial route.
    pub fn run<R: WindowRule + Sync>(
        &mut self,
        rule: R,
        radius: usize,
        src: &LumaRows<'_>,
        dst: &mut crate::FrameLease,
    ) -> EidosResult<Option<crate::row_execution::ExecutionSummary>> {
        let (width, height) = (src.width(), src.len());
        let shape = dst.plane_shape(0)?;
        if shape.height != height
            || shape.row_bytes != width
            || !window_fits(radius, width, height)
            || !crate::row_execution::auto_prefers_rayon(height, width.saturating_mul(height))
        {
            return Ok(None);
        }
        let mut executor = self
            .luma
            .decode(src, crate::row_execution::RowExecutionWorkHint::Balanced)?;
        if let Some(decoded) = self.luma.rows()? {
            executor.merge(box_window_rows_parallel(
                rule,
                radius,
                &decoded,
                dst,
                &self.words,
            )?);
        } else {
            executor.merge(box_window_rows_parallel(
                rule,
                radius,
                src,
                dst,
                &self.words,
            )?);
        }
        Ok(Some(executor))
    }
    /// [`Self::run`] for an in-place luma frame: its rows are first copied
    /// into the op-owned plane, which the windows then read.
    pub fn run_in_place<R: WindowRule + Sync>(
        &mut self,
        rule: R,
        radius: usize,
        frame: &mut crate::FrameLease,
    ) -> EidosResult<Option<crate::row_execution::ExecutionSummary>> {
        let src = crate::luma_source(frame, crate::LumaPolicy::PreferNative)?.rows()?;
        let (width, height) = (src.width(), src.len());
        if !window_fits(radius, width, height)
            || !crate::row_execution::auto_prefers_rayon(height, width.saturating_mul(height))
        {
            return Ok(None);
        }
        let mut executor = self.luma.copy(&src)?;
        drop(src);
        let Some(rows) = self.luma.rows()? else {
            return Ok(None);
        };
        executor.merge(box_window_rows_parallel(
            rule,
            radius,
            &rows,
            frame,
            &self.words,
        )?);
        Ok(Some(executor))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::vector::for_each_backend;

    /// A Sauvola-shaped rule, scalar form written with `f32` operators.
    #[derive(Clone, Copy)]
    struct Deviation;

    impl WindowRule for Deviation {
        #[inline(always)]
        fn lanes<V: U8x>(
            self,
            value: I32Of<V>,
            sum: I32Of<V>,
            squares: I32Of<V>,
            count: i32,
        ) -> I32Of<V> {
            let (mean, variance) = mean_variance::<V>(sum, squares, count);
            let threshold = mean.add(F32Of::<V>::splat(0.3).mul(variance.sqrt()));
            value
                .to_f32()
                .ge_mask(threshold)
                .and(I32Of::<V>::splat(255))
        }

        fn scalar(self, value: u8, sum: u32, squares: u64, count: u32) -> u8 {
            let count = count as f32;
            let mean = sum as f32 / count;
            let variance = (squares as f32 / count - mean * mean).max(0.0);
            if f32::from(value) >= mean + 0.3 * variance.sqrt() {
                255
            } else {
                0
            }
        }
    }

    fn row(width: usize, seed: usize) -> Vec<u8> {
        (0..width)
            .map(|x| match (x * 5 + seed) % 5 {
                0 => 0,
                1 => 255,
                _ => (x * 37 + seed * 11) as u8,
            })
            .collect()
    }

    /// Runs [`Interior`] into a fresh row and returns it.
    struct OwnedInterior<'a> {
        row: WindowRow<'a>,
        width: usize,
    }

    impl U8Kernel for OwnedInterior<'_> {
        type Output = Vec<u8>;
        fn run<V: U8x>(self) -> Vec<u8> {
            let radius = self.row.radius;
            let mut dst = vec![0u8; self.width - radius];
            Interior {
                rule: Deviation,
                row: self.row,
                count: ((radius * 2 + 1) as u32 * self.row.rows) as i32,
                start: radius,
                dst: &mut dst,
            }
            .run::<V>();
            dst.split_off(radius)
        }
    }

    #[test]
    fn window_interiors_match_the_scalar_rule_on_every_backend() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.frame.window_stats_rows",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.frame.window_stats_rows",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.frame.window_stats_rows",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.frame.window_stats_rows",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.frame.window_stats_rows",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                for width in (1..70).chain([257]) {
                    for radius in [0, 1, 3, 8] {
                        if width <= radius * 2 {
                            continue;
                        }
                        let values = row(width, radius);
                        let entering = row(width, radius + 3);
                        let columns: Vec<i32> =
                            entering.iter().map(|&v| i32::from(v) * 5).collect();
                        let squares: Vec<i32> =
                            entering.iter().map(|&v| i32::from(v).pow(2) * 5).collect();
                        let (mut sum_prefix, mut square_prefix) =
                            (vec![0; width + 1], vec![0; width + 1]);
                        prefix_rows(&columns, &squares, &mut sum_prefix, &mut square_prefix);
                        let window = WindowRow {
                            values: &values,
                            sums: Band {
                                upper: &sum_prefix,
                                lower: None,
                            },
                            squares: Band {
                                upper: &square_prefix,
                                lower: None,
                            },
                            radius,
                            rows: 5,
                        };
                        let expected: Vec<u8> = (radius..width - radius)
                            .map(|x| {
                                let span = x - radius..x + radius + 1;
                                let sum: i32 = columns[span.clone()].iter().sum();
                                let total: i32 = squares[span].iter().sum();
                                let count = (radius * 2 + 1) as u32 * 5;
                                Deviation.scalar(values[x], sum as u32, total as u64, count)
                            })
                            .collect();
                        for (backend, actual) in
                            for_each_backend(|| OwnedInterior { row: window, width })
                        {
                            assert_eq!(actual, expected, "{backend:?} {width} r{radius}");
                        }
                        // The same windows as the difference of two integral rows.
                        let offset = |prefix: &[i32]| -> (Vec<i32>, Vec<i32>) {
                            let lower: Vec<i32> = (0..prefix.len())
                                .map(|x| (x as i32).wrapping_mul(0x3f1f_2e5d))
                                .collect();
                            let upper = prefix
                                .iter()
                                .zip(&lower)
                                .map(|(value, lower)| value.wrapping_add(*lower))
                                .collect();
                            (upper, lower)
                        };
                        let (sum_upper, sum_lower) = offset(&sum_prefix);
                        let (square_upper, square_lower) = offset(&square_prefix);
                        let banded = WindowRow {
                            sums: Band {
                                upper: &sum_upper,
                                lower: Some(&sum_lower),
                            },
                            squares: Band {
                                upper: &square_upper,
                                lower: Some(&square_lower),
                            },
                            ..window
                        };
                        for (backend, actual) in
                            for_each_backend(|| OwnedInterior { row: banded, width })
                        {
                            assert_eq!(actual, expected, "{backend:?} {width} r{radius} banded");
                        }
                    }
                }
            },
        );
    }
}
