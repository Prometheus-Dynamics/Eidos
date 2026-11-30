//! Fused separable byte-domain rectangular morphology.
//!
//! A rectangle min/max separates into a vertical min/max over `2r + 1`
//! rows followed by a horizontal one, both lane-wise over row slices.
//! Binary erosion is `min(window) != 0` and dilation `max(window) != 0`;
//! grayscale erosion and dilation keep the min/max itself. Samples outside
//! the frame are zero for the min (OpenCV's `BORDER_CONSTANT` 0 erosion)
//! and ignored for the max, so a border output takes min `0` and the
//! in-frame max. Gradients combine both reductions of the same window.
//!
//! Rows whose windows lie inside the frame run in pairs, reducing the `2r`
//! rows their windows share once. Vertical rows carry zero guards, which
//! are the min's background and the max's identity, so the horizontal pass
//! has no edge cases and stores whole registers from the row start.
//!
//! Compound binary operations (open, close, top-hat, black-hat) stream:
//! the first stage writes a ring of `2r + 2` canonical rows and the second
//! stage reduces the ring, so no full-frame temporary is written. Top-hat
//! and black-hat fold the source comparison into the second stage.
//! Every row (or pair) runs inside one [`dispatch`]; rows are grouped in
//! bands, one band per frame when serial, so Rayon workers recompute only
//! `2r` first-stage rows per band.

use super::*;
use crate::luma_vector::{blocks, nonzero};
use eidos_core::FrameRef;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::vector::{Lane1, U8Kernel, U8x, dispatch};

/// Largest radius the fused rows take.
pub(crate) const MAX_FUSED_RADIUS: usize = 3;
const MAX_TAPS: usize = 2 * MAX_FUSED_RADIUS + 1;
/// Rows per band when the rows run on Rayon.
const PARALLEL_BAND_ROWS: usize = 64;

/// Per-lane output rule of one reduction stage: which of the window min
/// and max it needs, whether it reads the source row at the output pixel,
/// and the output byte.
pub(crate) trait Finish {
    const MIN: bool;
    const MAX: bool;
    const SRC: bool;
    fn finish<V: U8x>(min: V, max: V, src: V) -> V;
}

/// Erosion: binary (`BIN`) or grayscale.
pub(crate) struct Erode<const BIN: bool>;
/// Dilation: binary (`BIN`) or grayscale.
pub(crate) struct Dilate<const BIN: bool>;
/// Gradient: binary dilation and not erosion, or grayscale `max - min`.
pub(crate) struct Gradient<const BIN: bool>;
/// Top-hat second stage: source set and the opening (dilation) clear.
pub(crate) struct TopHat;
/// Black-hat second stage: the closing (erosion) set and source clear.
pub(crate) struct BlackHat;

#[inline(always)]
fn finish_bin<V: U8x, const BIN: bool>(value: V) -> V {
    if BIN { nonzero(value) } else { value }
}

impl<const BIN: bool> Finish for Erode<BIN> {
    const MIN: bool = true;
    const MAX: bool = false;
    const SRC: bool = false;
    #[inline(always)]
    fn finish<V: U8x>(min: V, _max: V, _src: V) -> V {
        finish_bin::<V, BIN>(min)
    }
}

impl<const BIN: bool> Finish for Dilate<BIN> {
    const MIN: bool = false;
    const MAX: bool = true;
    const SRC: bool = false;
    #[inline(always)]
    fn finish<V: U8x>(_min: V, max: V, _src: V) -> V {
        finish_bin::<V, BIN>(max)
    }
}

impl<const BIN: bool> Finish for Gradient<BIN> {
    const MIN: bool = true;
    const MAX: bool = true;
    const SRC: bool = false;
    #[inline(always)]
    fn finish<V: U8x>(min: V, max: V, _src: V) -> V {
        if BIN {
            nonzero(max).and(min.eq_mask(V::splat(0)))
        } else {
            max.saturating_sub(min)
        }
    }
}

impl Finish for TopHat {
    const MIN: bool = false;
    const MAX: bool = true;
    const SRC: bool = true;
    #[inline(always)]
    fn finish<V: U8x>(_min: V, max: V, src: V) -> V {
        nonzero(src).and(max.eq_mask(V::splat(0)))
    }
}

impl Finish for BlackHat {
    const MIN: bool = true;
    const MAX: bool = false;
    const SRC: bool = true;
    #[inline(always)]
    fn finish<V: U8x>(min: V, _max: V, src: V) -> V {
        nonzero(min).and(src.eq_mask(V::splat(0)))
    }
}

/// Worker-local vertical reductions (min and max of up to two output rows)
/// and the first-stage row ring.
#[derive(Default)]
pub(crate) struct RectScratch {
    vertical: Vec<u8>,
    ring: Vec<u8>,
}

impl RectScratch {
    pub(crate) fn capacity_bytes(&self) -> usize {
        self.vertical.capacity() + self.ring.capacity()
    }
}

pub(crate) type RectScratchPool = eidos_frame::worker_scratch::WorkerScratchPool<RectScratch>;

/// Binary rectangle morphology of radius `1..=MAX_FUSED_RADIUS` for every
/// op, from `src` into `dst`.
pub(crate) fn morphology_rect_fused(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    op: MorphologyOp,
    scratch: &RectScratchPool,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let dst = dst.as_frame_mut();
    match op {
        MorphologyOp::Erode => {
            rect_rows::<Erode<true>, Erode<true>, false>(src_rows, dst, radius, scratch)
        }
        MorphologyOp::Dilate => {
            rect_rows::<Dilate<true>, Dilate<true>, false>(src_rows, dst, radius, scratch)
        }
        MorphologyOp::Gradient => {
            rect_rows::<Gradient<true>, Gradient<true>, false>(src_rows, dst, radius, scratch)
        }
        MorphologyOp::Open => {
            rect_rows::<Erode<true>, Dilate<true>, true>(src_rows, dst, radius, scratch)
        }
        MorphologyOp::Close => {
            rect_rows::<Dilate<true>, Erode<true>, true>(src_rows, dst, radius, scratch)
        }
        MorphologyOp::TopHat => {
            rect_rows::<Erode<true>, TopHat, true>(src_rows, dst, radius, scratch)
        }
        MorphologyOp::BlackHat => {
            rect_rows::<Dilate<true>, BlackHat, true>(src_rows, dst, radius, scratch)
        }
    }
}

/// Grayscale 3x3 erode, dilate or gradient from `src` into `dst`.
pub(crate) fn grayscale_morphology_rect3x3(
    src: FrameRef<'_>,
    dst: &mut eidos_core::FrameLease,
    op: GrayscaleMorphology3x3Op,
    scratch: &RectScratchPool,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let src_rows = src.visible_rows(0)?;
    match op {
        GrayscaleMorphology3x3Op::Erode => {
            rect_rows::<Erode<false>, Erode<false>, false>(src_rows, dst, 1, scratch)
        }
        GrayscaleMorphology3x3Op::Dilate => {
            rect_rows::<Dilate<false>, Dilate<false>, false>(src_rows, dst, 1, scratch)
        }
        GrayscaleMorphology3x3Op::Gradient => {
            rect_rows::<Gradient<false>, Gradient<false>, false>(src_rows, dst, 1, scratch)
        }
    }
}

/// Stage `A` of every output row, or, with `TWO`, stage `B` over the ring
/// of stage `A` rows.
fn rect_rows<A: Finish, B: Finish, const TWO: bool>(
    src_rows: eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::FrameLease,
    radius: usize,
    scratch: &RectScratchPool,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    assert!((1..=MAX_FUSED_RADIUS).contains(&radius));
    let width = src_rows.row_bytes();
    let height = src_rows.len();
    let shape = dst.plane_shape(0)?;
    if shape.height != height || shape.row_bytes != width {
        return Err(EidosError::IncompatibleFrames {
            reason: "morphology source and destination shapes differ",
        });
    }
    for y in 0..height {
        if src_rows.row(y).is_none_or(|row| row.data().len() < width) {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "morphology source row is outside frame data",
            });
        }
    }
    // Every row was checked above.
    let src = |y: usize| &src_rows.row(y).expect("checked row").data()[..width];
    let band_rows =
        if eidos_frame::row_execution::auto_prefers_rayon(height, width.saturating_mul(height)) {
            PARALLEL_BAND_ROWS
        } else {
            height.max(1)
        };
    // Whether rows `y` and `y + 1` both have in-frame windows, so one
    // vertical pass reduces their shared rows once.
    let pairable = |y: usize| y >= radius && y + 1 + radius < height;
    // The ring holds the first-stage rows of an output pair's windows.
    let slots = 2 * radius + 2;
    // Row pitches keep every vertical body, ring row and output store on
    // the alignment of the destination rows.
    let pitch = width.next_multiple_of(64);
    let span = (width + 2 * GUARD).next_multiple_of(64);
    let report = eidos_frame::row_execution::for_each_visible_band_mut_with_state(
        dst,
        0,
        band_rows,
        || {
            scratch.take_for_task(
                || {
                    let mut fresh = RectScratch::default();
                    aligned(&mut fresh.vertical, 4 * span);
                    if TWO {
                        aligned(&mut fresh.ring, slots * pitch);
                    }
                    fresh
                },
                |_| true,
            )
        },
        |scratch, start, mut band| {
            let RectScratch { vertical, ring } = &mut **scratch;
            // Four guarded rows, zeroed here; the guards are never written.
            vertical.clear();
            let vertical = aligned(vertical, 4 * span);
            let ring = if TWO {
                aligned(ring, slots * pitch)
            } else {
                &mut [][..]
            };
            let stride = band.stride();
            let rows = band.len();
            let data = band.data_mut();
            // Next first-stage row to compute into the ring.
            let mut next = start.saturating_sub(radius);
            let mut index = 0;
            while index < rows {
                let y = start + index;
                let pair = index + 1 < rows && pairable(y);
                let count = 1 + usize::from(pair);
                let (out0, rest) =
                    data[index * stride..].split_at_mut(if pair { stride } else { width });
                let out0 = &mut out0[..width];
                let out1 = if pair {
                    &mut rest[..width]
                } else {
                    &mut [][..]
                };
                let backend = if TWO {
                    let last = (y + count - 1 + radius).min(height - 1);
                    while next <= last {
                        let both = next < last && pairable(next);
                        let window = Window::new(next, both, radius, height, src);
                        let (row0, row1) = ring_rows(ring, width, pitch, slots, next, both);
                        run_rows::<A>(&window, vertical, [&[], &[]], [row0, row1], radius);
                        next += 1 + usize::from(both);
                    }
                    let ring = &ring[..];
                    let window = Window::new(y, pair, radius, height, |row| {
                        let slot = row % slots;
                        &ring[slot * pitch..slot * pitch + width]
                    });
                    let srcs = [src(y), if pair { src(y + 1) } else { &[] }];
                    run_rows::<B>(&window, vertical, srcs, [out0, out1], radius)
                } else {
                    let window = Window::new(y, pair, radius, height, src);
                    let srcs = [src(y), if pair { src(y + 1) } else { &[] }];
                    run_rows::<A>(&window, vertical, srcs, [out0, out1], radius)
                };
                eidos_frame::backend_tally::note(backend, count * width);
                index += count;
            }
            Ok(())
        },
    )?;
    Ok(eidos_frame::row_execution::ExecutionSummary::from(report))
}

/// Ring slots of first-stage rows `next` and, with `both`, `next + 1`.
fn ring_rows(
    ring: &mut [u8],
    width: usize,
    pitch: usize,
    slots: usize,
    next: usize,
    both: bool,
) -> (&mut [u8], &mut [u8]) {
    let (a, b) = (next % slots, (next + 1) % slots);
    if !both {
        return (&mut ring[a * pitch..a * pitch + width], &mut []);
    }
    // `slots >= 4`, so the two slots differ.
    let (low, high) = ring.split_at_mut(a.max(b) * pitch);
    let (low, high) = (&mut low[a.min(b) * pitch..][..width], &mut high[..width]);
    if a < b { (low, high) } else { (high, low) }
}

/// `len` bytes of `buffer` from a 64-byte boundary.
fn aligned(buffer: &mut Vec<u8>, len: usize) -> &mut [u8] {
    buffer.resize(len + 63, 0);
    let shift = buffer.as_ptr().align_offset(64).min(63);
    &mut buffer[shift..shift + len]
}

/// The in-frame rows of the window of row `y` (and, with `pair`, of row
/// `y + 1`, whose windows then both lie inside the frame), and whether the
/// whole window of a single row lies inside the frame (else its min is
/// background).
struct Window<'a> {
    rows: [&'a [u8]; MAX_TAPS + 1],
    count: usize,
    pair: bool,
    inside: bool,
}

impl<'a> Window<'a> {
    fn new(
        y: usize,
        pair: bool,
        radius: usize,
        height: usize,
        row: impl Fn(usize) -> &'a [u8],
    ) -> Self {
        let first = y.saturating_sub(radius);
        let last = (y + usize::from(pair) + radius).min(height - 1);
        let mut rows = [&[][..]; MAX_TAPS + 1];
        for (slot, index) in rows.iter_mut().zip(first..=last) {
            *slot = row(index);
        }
        Self {
            rows,
            count: last + 1 - first,
            pair,
            inside: y >= radius && y + radius < height,
        }
    }
}

/// Zero bytes kept on both sides of a vertical row. Zero is the background
/// of the min and the identity of the max, so the horizontal reduction
/// needs no edge cases and every output store starts at the row start.
const GUARD: usize = 32;

/// Runs one row, or a pair, of stage `F` with the four guarded vertical
/// rows of `vertical` and returns the backend that wrote it.
fn run_rows<F: Finish>(
    window: &Window<'_>,
    vertical: &mut [u8],
    src: [&[u8]; 2],
    dst: [&mut [u8]; 2],
    radius: usize,
) -> eidos_core::CvBackendKind {
    let span = vertical.len() / 4;
    let (min0, rest) = vertical.split_at_mut(span);
    let (max0, rest) = rest.split_at_mut(span);
    let (min1, max1) = rest.split_at_mut(span);
    dispatch(RectRows::<F> {
        rows: &window.rows[..window.count],
        pair: window.pair,
        inside: window.inside,
        vertical: [min0, max0, min1, max1],
        src,
        dst,
        radius,
        finish: core::marker::PhantomData,
    })
    .1
}

struct RectRows<'a, F> {
    rows: &'a [&'a [u8]],
    pair: bool,
    inside: bool,
    /// Guarded min and max rows of the first, then the second output row.
    vertical: [&'a mut [u8]; 4],
    src: [&'a [u8]; 2],
    dst: [&'a mut [u8]; 2],
    radius: usize,
    finish: core::marker::PhantomData<F>,
}

impl<F: Finish> U8Kernel for RectRows<'_, F> {
    type Output = ();
    #[inline(always)]
    fn run<V: U8x>(self) {
        let RectRows {
            rows,
            pair,
            inside,
            vertical: [min0, max0, min1, max1],
            src: [src0, src1],
            dst: [dst0, dst1],
            radius,
            ..
        } = self;
        let width = dst0.len();
        let body = GUARD..GUARD + width;
        if pair {
            if F::MIN {
                vertical_pair::<V, false>(rows, &mut min0[body.clone()], &mut min1[body.clone()]);
            }
            if F::MAX {
                vertical_pair::<V, true>(rows, &mut max0[body.clone()], &mut max1[body.clone()]);
            }
        } else {
            if F::MIN {
                if inside {
                    vertical::<V, false>(rows, &mut min0[body.clone()]);
                } else {
                    min0[body.clone()].fill(0);
                }
            }
            if F::MAX {
                vertical::<V, true>(rows, &mut max0[body]);
            }
        }
        horizontal_radius::<V, F>(min0, max0, src0, dst0, radius);
        if pair {
            horizontal_radius::<V, F>(min1, max1, src1, dst1, radius);
        }
    }
}

#[inline(always)]
fn horizontal_radius<V: U8x, F: Finish>(
    min: &[u8],
    max: &[u8],
    src: &[u8],
    dst: &mut [u8],
    radius: usize,
) {
    match radius {
        1 => horizontal::<V, F, 3>(min, max, src, dst, radius),
        2 => horizontal::<V, F, 5>(min, max, src, dst, radius),
        _ => horizontal::<V, F, 0>(min, max, src, dst, radius),
    }
}

#[inline(always)]
fn pick<V: U8x, const MAX: bool>(a: V, b: V) -> V {
    if MAX { a.max(b) } else { a.min(b) }
}

/// `pick(rows[..][x..x + V::LANES])`, where every row is `len` long and
/// `x + V::LANES <= len`; `N` fixes the row count (`0`: `rows.len()`).
#[inline(always)]
fn reduce<V: U8x, const MAX: bool, const N: usize>(rows: &[&[u8]], x: usize) -> V {
    let count = if N == 0 { rows.len() } else { N };
    let mut value = V::load(&rows[0][x..]);
    for row in &rows[1..count] {
        value = pick::<V, MAX>(value, V::load(&row[x..]));
    }
    value
}

/// `out[x] = pick(rows[..][x])`.
#[inline(always)]
fn vertical<V: U8x, const MAX: bool>(rows: &[&[u8]], out: &mut [u8]) {
    match rows.len() {
        3 => vertical_n::<V, MAX, 3>(rows, out),
        5 => vertical_n::<V, MAX, 5>(rows, out),
        _ => vertical_n::<V, MAX, 0>(rows, out),
    }
}

#[inline(always)]
fn vertical_n<V: U8x, const MAX: bool, const N: usize>(rows: &[&[u8]], out: &mut [u8]) {
    let len = out.len();
    let mut slices = [&[][..]; MAX_TAPS];
    for (slice, row) in slices.iter_mut().zip(rows) {
        *slice = &row[..len];
    }
    let rows = &slices[..rows.len()];
    blocks!(
        len,
        V::LANES,
        |x| reduce::<V, MAX, N>(rows, x).store(&mut out[x..]),
        |x| out[x] = reduce::<Lane1, MAX, N>(rows, x).0
    );
}

/// `out0[x] = pick(rows[..n - 1][x])` and `out1[x] = pick(rows[1..][x])`
/// for the `n = 2r + 2` rows of an output pair, reducing the shared rows
/// once.
#[inline(always)]
fn vertical_pair<V: U8x, const MAX: bool>(rows: &[&[u8]], out0: &mut [u8], out1: &mut [u8]) {
    match rows.len() {
        4 => vertical_pair_n::<V, MAX, 2>(rows, out0, out1),
        6 => vertical_pair_n::<V, MAX, 4>(rows, out0, out1),
        _ => vertical_pair_n::<V, MAX, 0>(rows, out0, out1),
    }
}

/// [`vertical_pair`] with `N` shared rows (`0`: `rows.len() - 2`).
#[inline(always)]
fn vertical_pair_n<V: U8x, const MAX: bool, const N: usize>(
    rows: &[&[u8]],
    out0: &mut [u8],
    out1: &mut [u8],
) {
    let len = out0.len();
    let out1 = &mut out1[..len];
    let count = rows.len();
    let mut slices = [&[][..]; MAX_TAPS + 1];
    for (slice, row) in slices.iter_mut().zip(rows) {
        *slice = &row[..len];
    }
    let (first, last) = (slices[0], slices[count - 1]);
    let shared = &slices[1..count - 1];
    blocks!(
        len,
        V::LANES,
        |x| {
            let common = reduce::<V, MAX, N>(shared, x);
            pick::<V, MAX>(common, V::load(&first[x..])).store(&mut out0[x..]);
            pick::<V, MAX>(common, V::load(&last[x..])).store(&mut out1[x..]);
        },
        |x| {
            let common = reduce::<Lane1, MAX, N>(shared, x);
            out0[x] = pick::<Lane1, MAX>(common, Lane1(first[x])).0;
            out1[x] = pick::<Lane1, MAX>(common, Lane1(last[x])).0;
        }
    );
}

/// `taps` views of the guarded row `row`, shifted by `-radius..=radius`
/// around its body and `len` long.
#[inline(always)]
fn shifted(row: &[u8], radius: usize, len: usize) -> [&[u8]; MAX_TAPS] {
    let mut slices = [&[][..]; MAX_TAPS];
    let first = GUARD - radius;
    for (offset, slice) in slices.iter_mut().enumerate().take(2 * radius + 1) {
        *slice = &row[first + offset..first + offset + len];
    }
    slices
}

/// Output `x`: the horizontal reductions of the vertical rows over the
/// window, as reductions over shifted views.
#[inline(always)]
fn output<V: U8x, F: Finish, const TAPS: usize>(
    mins: &[&[u8]],
    maxs: &[&[u8]],
    src: &[u8],
    x: usize,
) -> V {
    let low = if F::MIN {
        reduce::<V, false, TAPS>(mins, x)
    } else {
        V::splat(0)
    };
    let high = if F::MAX {
        reduce::<V, true, TAPS>(maxs, x)
    } else {
        V::splat(0)
    };
    let source = if F::SRC {
        V::load(&src[x..])
    } else {
        V::splat(0)
    };
    F::finish(low, high, source)
}

/// `dst[x] = finish(min(min[x - r..=x + r]), max(max[x - r..=x + r]))`
/// over guarded vertical rows (`src` when `F::SRC`).
#[inline(always)]
fn horizontal<V: U8x, F: Finish, const TAPS: usize>(
    min: &[u8],
    max: &[u8],
    src: &[u8],
    dst: &mut [u8],
    radius: usize,
) {
    let width = dst.len();
    let taps = 2 * radius + 1;
    // The unused reduction's views are never read.
    let mins = shifted(if F::MIN { min } else { max }, radius, width);
    let maxs = shifted(if F::MAX { max } else { min }, radius, width);
    let (mins, maxs) = (&mins[..taps], &maxs[..taps]);
    let src = if F::SRC { &src[..width] } else { &[][..] };
    blocks!(
        width,
        V::LANES,
        |x| output::<V, F, TAPS>(mins, maxs, src, x).store(&mut dst[x..]),
        |x| dst[x] = output::<Lane1, F, TAPS>(mins, maxs, src, x).0
    );
}

#[cfg(test)]
mod vector_tests {
    use super::*;
    use eidos_test_fixtures::{FixtureSize, FrameFixture};

    fn mask(width: usize, height: usize, seed: usize) -> MaskFrame {
        let mut mask = FrameFixture::new(FixtureSize {
            width: width as u32,
            height: height as u32,
        })
        .stride_padding(3)
        .build_mask()
        .expect("mask");
        mask.as_frame_mut()
            .visible_rows_mut(0)
            .expect("rows")
            .for_each_row_mut(|y, mut row| {
                for (x, value) in row.data()[..width].iter_mut().enumerate() {
                    // Mostly-on rows with sparse holes exercise every reduction.
                    *value = [255u8, 1, 255, 0, 128, 255, 255][(x * 3 + y * 5 + seed) % 7];
                }
            });
        mask
    }

    fn values(frame: &eidos_core::FrameLease, width: usize, height: usize) -> Vec<u8> {
        let rows = frame.visible_rows(0).expect("rows");
        (0..height)
            .flat_map(|y| rows.row(y).expect("row").data()[..width].to_vec())
            .collect()
    }

    /// The single-pass window oracle, and compound ops as their definition
    /// over it.
    fn oracle(src: &[u8], width: usize, height: usize, radius: usize, op: MorphologyOp) -> Vec<u8> {
        let stage = |src: &[u8], dilate: bool| -> Vec<u8> {
            (0..height)
                .flat_map(|y| (0..width).map(move |x| (x, y)))
                .map(|(x, y)| {
                    let inside =
                        x >= radius && y >= radius && x + radius < width && y + radius < height;
                    let mut any = false;
                    let mut all = inside;
                    for yy in y.saturating_sub(radius)..(y + radius + 1).min(height) {
                        for xx in x.saturating_sub(radius)..(x + radius + 1).min(width) {
                            let on = src[yy * width + xx] != 0;
                            any |= on;
                            all &= on;
                        }
                    }
                    if (dilate && any) || (!dilate && all) {
                        255
                    } else {
                        0
                    }
                })
                .collect()
        };
        let sub = |a: &[u8], b: &[u8]| -> Vec<u8> {
            a.iter()
                .zip(b)
                .map(|(&a, &b)| if a != 0 && b == 0 { 255 } else { 0 })
                .collect()
        };
        match op {
            MorphologyOp::Erode => stage(src, false),
            MorphologyOp::Dilate => stage(src, true),
            MorphologyOp::Open => stage(&stage(src, false), true),
            MorphologyOp::Close => stage(&stage(src, true), false),
            MorphologyOp::Gradient => sub(&stage(src, true), &stage(src, false)),
            MorphologyOp::TopHat => sub(src, &stage(&stage(src, false), true)),
            MorphologyOp::BlackHat => sub(&stage(&stage(src, true), false), src),
        }
    }

    const OPS: [MorphologyOp; 7] = [
        MorphologyOp::Erode,
        MorphologyOp::Dilate,
        MorphologyOp::Open,
        MorphologyOp::Close,
        MorphologyOp::Gradient,
        MorphologyOp::TopHat,
        MorphologyOp::BlackHat,
    ];

    #[test]
    fn fused_rows_match_the_window_oracle_for_every_op_radius_and_tail() {
        crate::accel::conform_all(
            &[
                ("eidos.mask.morphology", daedalus_accel::Backend::Neon32),
                ("eidos.mask.morphology", daedalus_accel::Backend::Rvv),
                ("eidos.mask.morphology", daedalus_accel::Backend::Neon64),
                ("eidos.mask.morphology", daedalus_accel::Backend::X86Avx2),
                ("eidos.mask.morphology", daedalus_accel::Backend::X86Sse2),
                (
                    "eidos.mask.morphology_dilate_rect_radius2",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.mask.morphology_dilate_rect_radius2",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.mask.morphology_dilate_rect_radius2",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.mask.morphology_dilate_rect_radius2",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.mask.morphology_dilate_rect_radius2",
                    daedalus_accel::Backend::X86Sse2,
                ),
                (
                    "eidos.mask.morphology_erode_rect_radius2",
                    daedalus_accel::Backend::Neon32,
                ),
                (
                    "eidos.mask.morphology_erode_rect_radius2",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.mask.morphology_erode_rect_radius2",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.mask.morphology_erode_rect_radius2",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.mask.morphology_erode_rect_radius2",
                    daedalus_accel::Backend::X86Sse2,
                ),
                (
                    "eidos.mask.gate_by_gradient",
                    daedalus_accel::Backend::Neon32,
                ),
                ("eidos.mask.gate_by_gradient", daedalus_accel::Backend::Rvv),
                (
                    "eidos.mask.gate_by_gradient",
                    daedalus_accel::Backend::Neon64,
                ),
                (
                    "eidos.mask.gate_by_gradient",
                    daedalus_accel::Backend::X86Avx2,
                ),
                (
                    "eidos.mask.gate_by_gradient",
                    daedalus_accel::Backend::X86Sse2,
                ),
            ],
            || {
                let pool = RectScratchPool::new();
                for radius in 1..=3 {
                    for height in [1, 2, 3, 4, 5, 8, 11] {
                        for width in (1..72).chain([259]) {
                            let src = mask(width, height, width + height);
                            let expected_src = values(src.as_frame(), width, height);
                            for op in OPS {
                                let mut dst = mask(width, height, 1);
                                morphology_rect_fused(&src, &mut dst, radius, op, &pool)
                                    .expect("fused morphology");
                                assert_eq!(
                                    values(dst.as_frame(), width, height),
                                    oracle(&expected_src, width, height, radius, op),
                                    "radius={radius} {op:?} {width}x{height}"
                                );
                            }
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn fused_bands_match_one_band_on_tall_frames() {
        crate::accel::conform_all(
            &[
                ("eidos.mask.morphology", daedalus_accel::Backend::Neon32),
                ("eidos.mask.morphology", daedalus_accel::Backend::Rvv),
                ("eidos.mask.morphology", daedalus_accel::Backend::Neon64),
                ("eidos.mask.morphology", daedalus_accel::Backend::X86Avx2),
                ("eidos.mask.morphology", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                // Frames tall enough to take several Rayon bands where enabled.
                let pool = RectScratchPool::new();
                let (width, height) = (517, 600);
                let src = mask(width, height, 5);
                let expected_src = values(src.as_frame(), width, height);
                for radius in 1..=2 {
                    for op in OPS {
                        let mut dst = mask(width, height, 1);
                        morphology_rect_fused(&src, &mut dst, radius, op, &pool).expect("fused");
                        assert_eq!(
                            values(dst.as_frame(), width, height),
                            oracle(&expected_src, width, height, radius, op),
                            "radius={radius} {op:?}"
                        );
                    }
                }
            },
        );
    }
}
