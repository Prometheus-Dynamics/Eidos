//! Separable byte-domain rectangular erode/dilate.
//!
//! Binary erosion is "every sample in the window is nonzero", which equals
//! `min(window) != 0`; dilation is `max(window) != 0`. A rectangle separates
//! into a vertical min/max over `2r + 1` rows followed by a horizontal one,
//! both lane-wise min/max over row slices: on the vector layer with native
//! x86/NEON lanes, dispatched once per output row, and as scalar loops the
//! compiler vectorizes otherwise. Samples outside the frame are background
//! (zero), matching the packed route and OpenCV's `BORDER_CONSTANT` 0.

use super::*;
use crate::luma_vector::{block_starts, nonzero};
use eidos_frame::vector::{Lane1, U8Kernel, U8x, dispatch};

/// Worker-local vertical reduction row.
pub(crate) fn morphology_rect_separable_bytes(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
    rows: &eidos_frame::worker_scratch::WorkerScratchPool<Vec<u8>>,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    separable_rows(
        src,
        dst,
        radius,
        dilate,
        crate::luma_vector::native_lanes(),
        rows,
    )
}

/// [`morphology_rect_separable_bytes`] on the vector rows (`native`) or the
/// scalar rows.
fn separable_rows(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
    native: bool,
    rows: &eidos_frame::worker_scratch::WorkerScratchPool<Vec<u8>>,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let width = src_rows.row_bytes();
    let height = src_rows.len();
    {
        let dst_rows = dst.as_frame().visible_rows(0)?;
        if dst_rows.len() != height || dst_rows.row_bytes() != width {
            return Err(EidosError::IncompatibleFrames {
                reason: "morphology source and destination shapes differ",
            });
        }
    }
    let row_report = eidos_frame::row_execution::for_each_visible_row_mut_with_state(
        dst.as_frame_mut(),
        0,
        // Every row overwrites the whole vertical reduction, so pooled rows
        // need no reset.
        || rows.take(),
        |vertical, y, dst_row| {
            vertical.resize(width, 0);
            let vertical = &mut vertical[..width];
            if !native {
                scalar::vertical_reduce(src_rows, y, height, radius, dilate, vertical)?;
                scalar::horizontal_reduce(vertical, radius, dilate, &mut dst_row[..width]);
                return Ok(());
            }
            let first = y.saturating_sub(radius);
            let last = (y + radius).min(height - 1);
            for index in first..=last {
                if src_rows
                    .row(index)
                    .is_none_or(|row| row.data().len() < width)
                {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "morphology source row is outside frame data",
                    });
                }
            }
            let row = SeparableRow {
                src_rows,
                // An erosion window that reaches outside the frame includes
                // background.
                rows: if !dilate && (y < radius || y + radius >= height) {
                    None
                } else {
                    Some((first, last))
                },
                vertical,
                dst: &mut dst_row[..width],
                radius,
            };
            let backend = if dilate {
                dispatch(Separable::<true>(row)).1
            } else {
                dispatch(Separable::<false>(row)).1
            };
            eidos_frame::backend_tally::note(backend, width);
            Ok(())
        },
    )?;
    let mut report = eidos_frame::row_execution::ExecutionSummary::default();
    report.merge(row_report);
    Ok(report)
}

/// One output row: the vertical reduction of source rows `first..=last`
/// (or background when `rows` is `None`) into `vertical`, then the
/// horizontal reduction of `vertical` into `dst`.
struct SeparableRow<'a> {
    src_rows: eidos_core::VisibleRows<'a>,
    rows: Option<(usize, usize)>,
    vertical: &'a mut [u8],
    dst: &'a mut [u8],
    radius: usize,
}

/// [`SeparableRow`] reducing with max (`DILATE`) or min.
struct Separable<'a, const DILATE: bool>(SeparableRow<'a>);

#[inline(always)]
fn pick<V: U8x, const DILATE: bool>(a: V, b: V) -> V {
    if DILATE { a.max(b) } else { a.min(b) }
}

impl<const DILATE: bool> U8Kernel for Separable<'_, DILATE> {
    type Output = ();
    #[inline(always)]
    fn run<V: U8x>(self) {
        let SeparableRow {
            src_rows,
            rows,
            vertical,
            dst,
            radius,
        } = self.0;
        let width = vertical.len();
        match rows {
            None => vertical.fill(0),
            Some((first, last)) => {
                // The caller checked every row in the window.
                let row = |index: usize| &src_rows.row(index).expect("checked row").data()[..width];
                let mut window = [&[][..]; MAX_WINDOW_ROWS];
                let count = last + 1 - first;
                if count <= MAX_WINDOW_ROWS {
                    for (slot, index) in window.iter_mut().zip(first..=last) {
                        *slot = row(index);
                    }
                    vertical_reduce::<V, DILATE>(&window[..count], vertical);
                } else {
                    vertical.copy_from_slice(row(first));
                    for index in first + 1..=last {
                        vertical_pick::<V, DILATE>(vertical, row(index));
                    }
                }
            }
        }
        horizontal_reduce::<V, DILATE>(vertical, radius, dst);
    }
}

/// Window rows reduced in one pass; taller windows fold row by row.
const MAX_WINDOW_ROWS: usize = 16;

/// `vertical[x] = pick(rows[..][x])`, one load per row per block.
#[inline(always)]
fn vertical_reduce<V: U8x, const DILATE: bool>(rows: &[&[u8]], vertical: &mut [u8]) {
    let (blocks, tail) = block_starts(vertical.len(), V::LANES);
    for x in blocks {
        let mut value = V::load(&rows[0][x..]);
        for row in &rows[1..] {
            value = pick::<V, DILATE>(value, V::load(&row[x..]));
        }
        value.store(&mut vertical[x..]);
    }
    for x in tail {
        let mut value = Lane1(rows[0][x]);
        for row in &rows[1..] {
            value = pick::<Lane1, DILATE>(value, Lane1(row[x]));
        }
        vertical[x] = value.0;
    }
}

#[inline(always)]
fn vertical_pick<V: U8x, const DILATE: bool>(vertical: &mut [u8], row: &[u8]) {
    // Min and max are idempotent, so the overlapping last block is exact.
    let (blocks, tail) = block_starts(vertical.len(), V::LANES);
    for x in blocks {
        pick::<V, DILATE>(V::load(&vertical[x..]), V::load(&row[x..])).store(&mut vertical[x..]);
    }
    for x in tail {
        vertical[x] = pick::<Lane1, DILATE>(Lane1(vertical[x]), Lane1(row[x])).0;
    }
}

/// `0xFF` where the window `vertical[x..x + taps]` reduces to nonzero.
/// `TAPS` fixes the common widths so their loops unroll; `0` reads `taps`.
#[inline(always)]
fn window<V: U8x, const DILATE: bool, const TAPS: usize>(
    vertical: &[u8],
    x: usize,
    taps: usize,
) -> V {
    let taps = if TAPS == 0 { taps } else { TAPS };
    let window = &vertical[x..x + taps - 1 + V::LANES];
    let mut value = V::load(window);
    for offset in 1..taps {
        value = pick::<V, DILATE>(value, V::load(&window[offset..]));
    }
    nonzero(value)
}

/// Writes `dst[x] = window(vertical, x)` for `x` in `0..len`.
#[inline(always)]
fn window_row<V: U8x, const DILATE: bool, const TAPS: usize>(
    vertical: &[u8],
    taps: usize,
    dst: &mut [u8],
) {
    let (blocks, tail) = block_starts(dst.len(), V::LANES);
    for x in blocks {
        window::<V, DILATE, TAPS>(vertical, x, taps).store(&mut dst[x..]);
    }
    for x in tail {
        dst[x] = window::<Lane1, DILATE, TAPS>(vertical, x, taps).0;
    }
}

#[inline(always)]
fn horizontal_reduce<V: U8x, const DILATE: bool>(vertical: &[u8], radius: usize, dst: &mut [u8]) {
    let width = vertical.len();
    let on = |value: u8| 0u8.wrapping_sub(u8::from(value != 0));
    // Columns whose window leaves the frame: erosion sees background there;
    // dilation reduces over the in-frame part only.
    let edge = |x: usize| {
        if !DILATE {
            return 0;
        }
        let window = &vertical[x.saturating_sub(radius)..(x + radius + 1).min(width)];
        on(window.iter().copied().fold(0, u8::max))
    };
    if width <= 2 * radius {
        for (x, out) in dst.iter_mut().enumerate() {
            *out = edge(x);
        }
        return;
    }
    // Output `radius + x` reduces `vertical[x..=x + 2 * radius]`.
    let interior = width - 2 * radius;
    let out = &mut dst[radius..radius + interior];
    let taps = 2 * radius + 1;
    match taps {
        3 => window_row::<V, DILATE, 3>(vertical, taps, out),
        5 => window_row::<V, DILATE, 5>(vertical, taps, out),
        _ => window_row::<V, DILATE, 0>(vertical, taps, out),
    }
    for x in (0..radius).chain(width - radius..width) {
        dst[x] = edge(x);
    }
}

/// The scalar rows, kept for the portable backends: `wide` and the
/// portable arrays measured 1.7-1.8x slower than these loops, which the
/// compiler vectorizes on the baseline target (5x5 at 2160x2880).
mod scalar {
    use super::*;

    #[inline(always)]
    fn pick(dilate: bool, a: u8, b: u8) -> u8 {
        if dilate { a.max(b) } else { a.min(b) }
    }

    pub(super) fn vertical_reduce(
        src_rows: eidos_core::VisibleRows<'_>,
        y: usize,
        height: usize,
        radius: usize,
        dilate: bool,
        vertical: &mut [u8],
    ) -> EidosResult<()> {
        let width = vertical.len();
        let first = y.saturating_sub(radius);
        let last = (y + radius).min(height - 1);
        // An erosion window that reaches outside the frame includes background.
        if !dilate && (y < radius || y + radius >= height) {
            vertical.fill(0);
            return Ok(());
        }
        let row = |index: usize| {
            src_rows.row(index).map(|row| &row.data()[..width]).ok_or(
                EidosError::InvalidFrameDescriptor {
                    reason: "morphology source row is outside frame data",
                },
            )
        };
        vertical.copy_from_slice(row(first)?);
        for index in first + 1..=last {
            for (value, &sample) in vertical.iter_mut().zip(row(index)?) {
                *value = pick(dilate, *value, sample);
            }
        }
        Ok(())
    }

    pub(super) fn horizontal_reduce(vertical: &[u8], radius: usize, dilate: bool, dst: &mut [u8]) {
        let width = vertical.len();
        let on = |value: u8| 0u8.wrapping_sub(u8::from(value != 0));
        // Columns whose window leaves the frame: erosion sees background there;
        // dilation reduces over the in-frame part only.
        let edge = |x: usize| {
            if !dilate {
                return 0;
            }
            let window = &vertical[x.saturating_sub(radius)..(x + radius + 1).min(width)];
            on(window.iter().copied().fold(0, u8::max))
        };
        if width <= 2 * radius {
            for (x, out) in dst.iter_mut().enumerate() {
                *out = edge(x);
            }
            return;
        }
        let interior = width - 2 * radius;
        let out = &mut dst[radius..radius + interior];
        match radius {
            1 => {
                for (((out, &left), &center), &right) in out
                    .iter_mut()
                    .zip(&vertical[..interior])
                    .zip(&vertical[1..interior + 1])
                    .zip(&vertical[2..])
                {
                    *out = on(pick(dilate, pick(dilate, left, center), right));
                }
            }
            2 => {
                for (((((out, &a), &b), &c), &d), &e) in out
                    .iter_mut()
                    .zip(&vertical[..interior])
                    .zip(&vertical[1..interior + 1])
                    .zip(&vertical[2..interior + 2])
                    .zip(&vertical[3..interior + 3])
                    .zip(&vertical[4..])
                {
                    let ab = pick(dilate, a, b);
                    let cd = pick(dilate, c, d);
                    *out = on(pick(dilate, pick(dilate, ab, cd), e));
                }
            }
            _ => {
                for (x, out) in out.iter_mut().enumerate() {
                    let window = &vertical[x..x + 2 * radius + 1];
                    let init = if dilate { 0 } else { u8::MAX };
                    *out = on(window
                        .iter()
                        .fold(init, |acc, &value| pick(dilate, acc, value)));
                }
            }
        }
        for x in (0..radius).chain(width - radius..width) {
            dst[x] = edge(x);
        }
    }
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
                    // Mostly-on rows with sparse holes exercise both reductions.
                    *value = [255u8, 1, 255, 0, 128, 255, 255][(x * 3 + y * 5 + seed) % 7];
                }
            });
        mask
    }

    #[test]
    fn separable_rows_match_the_window_oracle_for_every_radius_and_tail() {
        for radius in 1..=3 {
            for height in [1, 2, 3, 5, 8] {
                for width in (1..72).chain([259]) {
                    let src = mask(width, height, width + height);
                    let mut dst = mask(width, height, 1);
                    let routes = [(false, false), (false, true), (true, false), (true, true)];
                    for (dilate, native) in routes {
                        separable_rows(&src, &mut dst, radius, dilate, native, &Default::default())
                            .expect("separable morphology");
                        let rows = src.as_frame().visible_rows(0).expect("src rows");
                        let out = dst.as_frame().visible_rows(0).expect("dst rows");
                        for y in 0..height {
                            let expected: Vec<u8> = (0..width)
                                .map(|x| {
                                    morphology_value(rows, width, height, x, y, radius, dilate)
                                        .expect("oracle")
                                })
                                .collect();
                            assert_eq!(
                                &out.row(y).expect("row").data()[..width],
                                &expected[..],
                                "radius={radius} dilate={dilate} native={native} \
                                 {width}x{height} y={y}"
                            );
                        }
                    }
                }
            }
        }
    }
}
