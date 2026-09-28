pub(crate) use super::*;
use crate::luma_vector::{block_starts, nonzero};
use crate::types::HitOrMissOffset;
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
        return hit_or_miss_3x3_rows(rows, dst, kernel);
    }
    let x_start = kernel.anchor_x.min(width);
    let x_end = width.saturating_sub(kernel.width - kernel.anchor_x - 1);
    let y_start = kernel.anchor_y.min(height);
    let y_end = height.saturating_sub(kernel.height - kernel.anchor_y - 1);
    eidos_frame::row_execution::for_each_visible_row_mut(dst.as_frame_mut(), 0, |y, dst| {
        for (x, dst) in dst.iter_mut().enumerate().take(width) {
            *dst = if x >= x_start && x < x_end && y >= y_start && y < y_end {
                hit_or_miss_offset_value(rows, x, y, offsets)?
            } else {
                hit_or_miss_value(rows, width, height, x, y, kernel)?
            };
        }
        Ok(())
    })
}

pub(crate) fn hit_or_miss_3x3_rows(
    rows: eidos_core::VisibleRows<'_>,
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
    let native = crate::luma_vector::native_lanes();
    eidos_frame::row_execution::for_each_visible_row_mut(dst.as_frame_mut(), 0, |y, dst| {
        if y == 0 || y + 1 == height || width < 3 {
            for (x, dst) in dst.iter_mut().enumerate().take(width) {
                *dst = hit_or_miss_value(rows, width, height, x, y, kernel)?;
            }
            return Ok(());
        }
        let row = |yy: usize| {
            rows.row(yy)
                .map(|row| &row.data()[..width])
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "hit-or-miss row is outside mask data",
                })
        };
        let (prev, curr, next) = (row(y - 1)?, row(y)?, row(y + 1)?);
        for x in [0, width - 1] {
            dst[x] = hit_or_miss_value(rows, width, height, x, y, kernel)?;
        }
        hit_or_miss_3x3_interior_row([prev, curr, next], &mut dst[1..width - 1], rules, native);
        Ok(())
    })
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

/// Writes outputs for columns `1..width - 1` of an interior row: the vector
/// rows, which note their backend, with native x86/NEON lanes (`native`), else
/// the scalar rows, which `wide` and the portable arrays measured 1.4x and
/// 3.2x slower than (2160x2880).
fn hit_or_miss_3x3_interior_row(
    rows: [&[u8]; 3],
    dst: &mut [u8],
    rules: HitOrMiss3x3ByteRules,
    native: bool,
) {
    if native {
        hit_or_miss_3x3_interior_vector_row(rows, dst, rules);
    } else {
        hit_or_miss_3x3_interior_scalar_row(rows, dst, rules);
    }
}

/// Each sample becomes a 0x00/0xFF byte; a cell rejects the pixel when it must
/// be on and is off, or must be off and is on. The loop is branch-free over
/// nine overlapping equal-length slices so the compiler can vectorize it.
#[inline(never)]
fn hit_or_miss_3x3_interior_scalar_row(
    rows: [&[u8]; 3],
    dst: &mut [u8],
    rules: HitOrMiss3x3ByteRules,
) {
    let n = dst.len();
    let taps: [&[u8]; 9] = [
        &rows[0][..n],
        &rows[0][1..n + 1],
        &rows[0][2..n + 2],
        &rows[1][..n],
        &rows[1][1..n + 1],
        &rows[1][2..n + 2],
        &rows[2][..n],
        &rows[2][1..n + 1],
        &rows[2][2..n + 2],
    ];
    for (x, out) in dst.iter_mut().enumerate() {
        let mut keep = 0xFFu8;
        for (tap, (on, off)) in taps.iter().zip(rules) {
            let sample = 0u8.wrapping_sub((tap[x] != 0) as u8);
            keep &= !((on & !sample) | (off & sample));
        }
        *out = keep;
    }
}

/// The same rule on the vector layer. Tap `(dx, dy)` of output `x` reads
/// `rows[dy][x + dx]`, so every tap is one unaligned register load.
fn hit_or_miss_3x3_interior_vector_row(
    rows: [&[u8]; 3],
    dst: &mut [u8],
    rules: HitOrMiss3x3ByteRules,
) {
    struct Row<'a> {
        rows: [&'a [u8]; 3],
        dst: &'a mut [u8],
        rules: HitOrMiss3x3ByteRules,
    }
    impl Row<'_> {
        #[inline(always)]
        fn block<V: U8x>(&mut self, x: usize, rules: &[(V, V); 9]) {
            let mut keep = V::splat(0xFF);
            for (tap, (on, off)) in rules.iter().enumerate() {
                let sample = nonzero(V::load(&self.rows[tap / 3][x + tap % 3..]));
                keep = keep.and(on.and(sample.not()).or(off.and(sample)).not());
            }
            keep.store(&mut self.dst[x..]);
        }
    }
    #[inline(always)]
    fn splat_rules<V: U8x>(rules: &HitOrMiss3x3ByteRules) -> [(V, V); 9] {
        let mut lanes = [(V::splat(0), V::splat(0)); 9];
        for (lane, &(on, off)) in lanes.iter_mut().zip(rules) {
            *lane = (V::splat(on), V::splat(off));
        }
        lanes
    }
    impl U8Kernel for Row<'_> {
        type Output = ();
        #[inline(always)]
        fn run<V: U8x>(mut self) {
            let (blocks, tail) = block_starts(self.dst.len(), V::LANES);
            let wide = splat_rules::<V>(&self.rules);
            let one = splat_rules::<Lane1>(&self.rules);
            for x in blocks {
                self.block::<V>(x, &wide);
            }
            for x in tail {
                self.block::<Lane1>(x, &one);
            }
        }
    }
    let pixels = dst.len();
    let ((), backend) = dispatch(Row { rows, dst, rules });
    eidos_frame::backend_tally::note(backend, pixels);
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
    rows: eidos_core::VisibleRows<'_>,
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

pub(crate) fn hit_or_miss_value(
    rows: eidos_core::VisibleRows<'_>,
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
                    let row = rows.row(yy).ok_or(EidosError::InvalidFrameDescriptor {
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
        let values = [
            HitOrMissValue::Foreground,
            HitOrMissValue::Background,
            HitOrMissValue::Any,
        ];
        for seed in 0..40usize {
            let kernel: [HitOrMissValue; 9] =
                std::array::from_fn(|cell| values[(seed * 7 + cell * (seed % 5 + 1)) % 3]);
            let rules = hit_or_miss_3x3_byte_rules(kernel);
            for width in (3..72).chain([259, 1002]) {
                let rows: Vec<Vec<u8>> = (0..3)
                    .map(|row| {
                        (0..width)
                            .map(|x| [0u8, 255, 1, 0, 128][(x * (row + 2) + seed + x / 7) % 5])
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
                for native in [false, true] {
                    let mut actual = vec![7u8; width - 2];
                    hit_or_miss_3x3_interior_row(
                        [&rows[0], &rows[1], &rows[2]],
                        &mut actual,
                        rules,
                        native,
                    );
                    assert_eq!(
                        actual, expected,
                        "seed={seed} width={width} native={native}"
                    );
                }
            }
        }
    }
}
