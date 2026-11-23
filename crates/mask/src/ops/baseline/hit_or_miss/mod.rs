pub(crate) use super::*;
use crate::luma_vector::{blocks, nonzero};
use crate::types::HitOrMissOffset;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::vector::{Lane1, U8Kernel, U8x, dispatch};
/// Writes every output row on the row executor and returns its report.
pub(crate) fn hit_or_miss_rows(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    kernel: &HitOrMissKernel,
    offsets: &[HitOrMissOffset],
) -> EidosResult<eidos_frame::row_execution::RowExecutionReport> {
    validate_hit_or_miss_kernel(kernel)?;
    let rows = src.as_frame().visible_rows(0)?;
    let width = rows.row_bytes();
    let height = rows.len();
    if kernel.width == 3 && kernel.height == 3 && kernel.anchor_x == 1 && kernel.anchor_y == 1 {
        return hit_or_miss_3x3_rows(&rows, dst, kernel);
    }
    let x_start = kernel.anchor_x.min(width);
    let x_end = width.saturating_sub(kernel.width - kernel.anchor_x - 1);
    let y_start = kernel.anchor_y.min(height);
    let y_end = height.saturating_sub(kernel.height - kernel.anchor_y - 1);
    eidos_frame::row_execution::for_each_visible_row_mut(dst.as_frame_mut(), 0, |y, dst| {
        for (x, dst) in dst.iter_mut().enumerate().take(width) {
            *dst = if x >= x_start && x < x_end && y >= y_start && y < y_end {
                hit_or_miss_offset_value(&rows, x, y, offsets)?
            } else {
                hit_or_miss_value(&rows, width, height, x, y, kernel)?
            };
        }
        Ok(())
    })
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub(crate) fn hit_or_miss_3x3_rows(
    rows: &eidos_core::VisibleRows<'_>,
    dst: &mut MaskFrame,
    kernel: &HitOrMissKernel,
) -> EidosResult<eidos_frame::row_execution::RowExecutionReport> {
    let width = rows.row_bytes();
    let height = rows.len();
    let values: [HitOrMissValue; 9] =
        kernel.values[..9]
            .try_into()
            .map_err(|_| EidosError::InvalidFrameDescriptor {
                reason: "invalid hit-or-miss 3x3 kernel",
            })?;
    let rules = hit_or_miss_3x3_byte_rules(values);
    eidos_frame::row_execution::for_each_visible_row_mut(dst.as_frame_mut(), 0, |y, dst| {
        if width < 3 {
            for (x, dst) in dst.iter_mut().enumerate().take(width) {
                *dst = hit_or_miss_value(rows, width, height, x, y, kernel)?;
            }
            return Ok(());
        }
        let row = |yy: usize| {
            rows.row(yy).map(|row| &row.data()[..width]).ok_or_else(|| {
                EidosError::InvalidFrameDescriptor {
                    reason: "hit-or-miss row is outside mask data",
                }
            })
        };
        let curr = row(y)?;
        let prev = if y > 0 { Some(row(y - 1)?) } else { None };
        let next = if y + 1 < height {
            Some(row(y + 1)?)
        } else {
            None
        };
        for x in [0, width - 1] {
            dst[x] = hit_or_miss_value(rows, width, height, x, y, kernel)?;
        }
        let dst = &mut dst[1..width - 1];
        match in_frame_rules(prev, curr, next, rules) {
            Some((rows, rules)) => hit_or_miss_3x3_interior_row(rows, dst, rules),
            None => dst.fill(0),
        }
        Ok(())
    })
}

/// Rows and rules for a row whose window may leave the frame vertically.
/// Samples outside the frame are off: a foreground cell there rejects the
/// whole row (`None`), a background or don't-care cell there always
/// passes, so it becomes don't-care over the current row.
fn in_frame_rules<'a>(
    prev: Option<&'a [u8]>,
    curr: &'a [u8],
    next: Option<&'a [u8]>,
    mut rules: HitOrMiss3x3ByteRules,
) -> Option<([&'a [u8]; 3], HitOrMiss3x3ByteRules)> {
    for (dy, row) in [(0, prev), (2, next)] {
        if row.is_none() {
            for rule in &mut rules[3 * dy..3 * dy + 3] {
                if rule.0 != 0 {
                    return None;
                }
                *rule = (0, 0);
            }
        }
    }
    Some(([prev.unwrap_or(curr), curr, next.unwrap_or(curr)], rules))
}

/// Per-cell `(must_be_on, must_be_off)` byte masks, row-major.
type HitOrMiss3x3ByteRules = [(u8, u8); 9];

fn hit_or_miss_3x3_byte_rules(values: [HitOrMissValue; 9]) -> HitOrMiss3x3ByteRules {
    values.map(|value| match value {
        HitOrMissValue::Foreground => (0xFF, 0),
        HitOrMissValue::Background => (0, 0xFF),
        HitOrMissValue::Any => (0, 0),
    })
}

/// Writes outputs for columns `1..width - 1` of a row on the vector layer,
/// noting the backend. Every foreground cell must be nonzero, so their
/// minimum is nonzero; every background cell must be zero, so their maximum
/// is zero; don't-care cells are never read. Tap `(dx, dy)` of output `x`
/// reads `rows[dy][x + dx]`, one unaligned load, and stores land aligned in
/// the row (`dst` starts at column 1). On `wide` and the portable arrays
/// this measured 0.75-0.8x the time of the per-tap scalar rows it replaced
/// (1920x1080).
fn hit_or_miss_3x3_interior_row(rows: [&[u8]; 3], dst: &mut [u8], rules: HitOrMiss3x3ByteRules) {
    struct Row<'a> {
        on: &'a [&'a [u8]],
        off: &'a [&'a [u8]],
        dst: &'a mut [u8],
    }
    #[inline(always)]
    fn reduce<V: U8x, const MAX: bool>(taps: &[&[u8]], x: usize) -> V {
        let mut value = V::load(&taps[0][x..]);
        for tap in &taps[1..] {
            let sample = V::load(&tap[x..]);
            value = if MAX {
                value.max(sample)
            } else {
                value.min(sample)
            };
        }
        value
    }
    #[inline(always)]
    fn keep<V: U8x>(on: &[&[u8]], off: &[&[u8]], x: usize) -> V {
        let mut keep = V::splat(0xFF);
        if !on.is_empty() {
            keep = nonzero(reduce::<V, false>(on, x));
        }
        if !off.is_empty() {
            keep = keep.and(reduce::<V, true>(off, x).eq_mask(V::splat(0)));
        }
        keep
    }
    impl U8Kernel for Row<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(self) {
            let Row { on, off, dst } = self;
            blocks!(
                dst.len(),
                V::LANES,
                1,
                |x| keep::<V>(on, off, x).store(&mut dst[x..]),
                |x| dst[x] = keep::<Lane1>(on, off, x).0
            );
        }
    }
    let n = dst.len();
    let (mut on, mut off) = ([&[][..]; 9], [&[][..]; 9]);
    let (mut on_count, mut off_count) = (0, 0);
    for (tap, &(must_on, must_off)) in rules.iter().enumerate() {
        let (dy, dx) = (tap / 3, tap % 3);
        let view = &rows[dy][dx..dx + n];
        if must_on != 0 {
            on[on_count] = view;
            on_count += 1;
        } else if must_off != 0 {
            off[off_count] = view;
            off_count += 1;
        }
    }
    let ((), backend) = dispatch(Row {
        on: &on[..on_count],
        off: &off[..off_count],
        dst,
    });
    eidos_frame::backend_tally::note(backend, n);
}

pub(crate) fn hit_or_miss_offsets(kernel: &HitOrMissKernel) -> Vec<HitOrMissOffset> {
    let mut offsets = Vec::new();
    if kernel.width == 0
        || kernel.height == 0
        || kernel.anchor_x >= kernel.width
        || kernel.anchor_y >= kernel.height
        || kernel.values.len() != kernel.width.saturating_mul(kernel.height)
    {
        return offsets;
    }
    for ky in 0..kernel.height {
        for kx in 0..kernel.width {
            let expected = kernel.values[ky * kernel.width + kx];
            if expected == HitOrMissValue::Any {
                continue;
            }
            offsets.push(HitOrMissOffset {
                dx: kx as isize - kernel.anchor_x as isize,
                dy: ky as isize - kernel.anchor_y as isize,
                expected,
            });
        }
    }
    offsets
}

pub(crate) fn hit_or_miss_offset_value(
    rows: &eidos_core::VisibleRows<'_>,
    x: usize,
    y: usize,
    offsets: &[HitOrMissOffset],
) -> EidosResult<u8> {
    for offset in offsets {
        let yy = y.wrapping_add_signed(offset.dy);
        let xx = x.wrapping_add_signed(offset.dx);
        let row = rows.row(yy).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "hit-or-miss row is outside mask data",
        })?;
        let sample_on = row.data()[xx] != 0;
        match offset.expected {
            HitOrMissValue::Foreground if !sample_on => return Ok(0),
            HitOrMissValue::Background if sample_on => return Ok(0),
            _ => {}
        }
    }
    Ok(255)
}

pub(crate) fn validate_hit_or_miss_kernel(kernel: &HitOrMissKernel) -> EidosResult<()> {
    if kernel.width == 0
        || kernel.height == 0
        || kernel.anchor_x >= kernel.width
        || kernel.anchor_y >= kernel.height
        || kernel.values.len() != kernel.width.saturating_mul(kernel.height)
    {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "invalid hit-or-miss kernel",
        });
    }
    Ok(())
}

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
pub(crate) fn hit_or_miss_value(
    rows: &eidos_core::VisibleRows<'_>,
    width: usize,
    height: usize,
    x: usize,
    y: usize,
    kernel: &HitOrMissKernel,
) -> EidosResult<u8> {
    for ky in 0..kernel.height {
        for kx in 0..kernel.width {
            let expected = kernel.values[ky * kernel.width + kx];
            if expected == HitOrMissValue::Any {
                continue;
            }
            let dx = kx as isize - kernel.anchor_x as isize;
            let dy = ky as isize - kernel.anchor_y as isize;
            let sample_on = match offset_point(x, y, dx, dy, width, height) {
                Some((xx, yy)) => {
                    let row = rows
                        .row(yy)
                        .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                            reason: "hit-or-miss row is outside mask data",
                        })?;
                    row.data()[xx] != 0
                }
                None => false,
            };
            match expected {
                HitOrMissValue::Foreground if !sample_on => return Ok(0),
                HitOrMissValue::Background if sample_on => return Ok(0),
                _ => {}
            }
        }
    }
    Ok(255)
}

#[cfg(test)]
mod vector_tests {
    use super::*;

    #[test]
    fn interior_rows_match_the_scalar_rule_for_every_kernel_and_tail() {
        crate::accel::conform_all(
            &[
                ("eidos.mask.hit_or_miss", daedalus_accel::Backend::Neon32),
                ("eidos.mask.hit_or_miss", daedalus_accel::Backend::Rvv),
                ("eidos.mask.hit_or_miss", daedalus_accel::Backend::Neon64),
                ("eidos.mask.hit_or_miss", daedalus_accel::Backend::X86Avx2),
                ("eidos.mask.hit_or_miss", daedalus_accel::Backend::X86Sse2),
            ],
            || {
                let values = [
                    HitOrMissValue::Foreground,
                    HitOrMissValue::Background,
                    HitOrMissValue::Any,
                ];
                use HitOrMissValue::{Any, Background, Foreground};
                // Uniform kernels (no foreground or no background cell) and the
                // vertical-line kernel, then mixed ones.
                let fixed = [
                    [Any; 9],
                    [Foreground; 9],
                    [Background; 9],
                    [
                        Any, Foreground, Any, Background, Foreground, Background, Any, Foreground,
                        Any,
                    ],
                ];
                for seed in 0..44usize {
                    let kernel: [HitOrMissValue; 9] = match fixed.get(seed) {
                        Some(&kernel) => kernel,
                        None => core::array::from_fn(|cell| {
                            values[(seed * 7 + cell * (seed % 5 + 1)) % 3]
                        }),
                    };
                    let rules = hit_or_miss_3x3_byte_rules(kernel);
                    for width in (3..72).chain([259, 1002]) {
                        let rows: Vec<Vec<u8>> = (0..3)
                            .map(|row| {
                                (0..width)
                                    .map(|x| {
                                        [0u8, 255, 1, 0, 128][(x * (row + 2) + seed + x / 7) % 5]
                                    })
                                    .collect()
                            })
                            .collect();
                        let expected: Vec<u8> = (1..width - 1)
                            .map(|x| {
                                let keep = kernel.iter().enumerate().all(|(cell, value)| {
                                    let on = rows[cell / 3][x - 1 + cell % 3] != 0;
                                    match value {
                                        HitOrMissValue::Foreground => on,
                                        HitOrMissValue::Background => !on,
                                        HitOrMissValue::Any => true,
                                    }
                                });
                                if keep { 255 } else { 0 }
                            })
                            .collect();
                        let mut actual = vec![7u8; width - 2];
                        hit_or_miss_3x3_interior_row(
                            [&rows[0], &rows[1], &rows[2]],
                            &mut actual,
                            rules,
                        );
                        assert_eq!(actual, expected, "seed={seed} width={width}");
                    }
                }
            },
        );
    }
}
