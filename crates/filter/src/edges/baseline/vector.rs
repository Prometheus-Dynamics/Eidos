//! 3x3 clamp-border Sobel, Prewitt, Scharr and Laplacian on the vector layer.
//!
//! `EdgeLuma` picks per kernel and build whether this route runs; Prewitt is
//! kept here for completeness of the kernel set and its tests.
//!
//! Each output register loads its nine taps from the luma rows and works in
//! 16-bit lanes: a gradient's `|gx| + |gy|` is at most `8160` (Scharr), so
//! nothing overflows. Derived luma (YUYV, packed color) is decoded into a
//! worker-local three-row ring first. The first and last columns clamp their
//! taps and run as scalar code.

use super::*;
use crate::lanes::{LaneStep, run_lanes};
use eidos_frame::vector::{I16x, U8Kernel, U8x, dispatch};

const SOBEL: u8 = 0;
const PREWITT: u8 = 1;
const SCHARR: u8 = 2;
const LAPLACIAN: u8 = 3;

/// Writes every output row of a 3x3 clamp edge kernel, returning the
/// executor report and the backend that wrote most pixels.
pub(crate) fn edge_3x3_clamp_rows_vector(
    kernel: EdgeKernel,
    src: LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<(row_execution::RowExecutionReport, CvBackendKind)> {
    let width = src.width();
    let last = src.len().saturating_sub(1);
    let ring_bytes = edge_3x3_ring_bytes(src);
    let derived = matches!(
        src.kind(),
        LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_)
    );
    let (report, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            row_execution::for_each_visible_row_mut_with_state(
                dst,
                0,
                || EdgeLumaRing {
                    rows: vec![0; ring_bytes],
                    tags: [usize::MAX; 3],
                },
                |ring, y, dst| {
                    let ys = [y.saturating_sub(1), y, (y + 1).min(last)];
                    let native;
                    let rows: [&[u8]; 3] = if derived {
                        for yy in ys {
                            ring.ensure(src, width, yy)?;
                        }
                        ys.map(|yy| &ring.rows[yy % 3 * width..][..width])
                    } else {
                        native = [src.row(ys[0])?, src.row(ys[1])?, src.row(ys[2])?];
                        native.each_ref().map(|row| row.data())
                    };
                    if rows.iter().any(|row| row.len() < width) || dst.len() < width {
                        return Err(EidosError::InvalidFrameDescriptor {
                            reason: "edge source or destination row is shorter than visible width",
                        });
                    }
                    match kernel {
                        EdgeKernel::Sobel => edge_3x3_clamp_row::<SOBEL>(rows, width, dst),
                        EdgeKernel::Prewitt => edge_3x3_clamp_row::<PREWITT>(rows, width, dst),
                        EdgeKernel::Scharr => edge_3x3_clamp_row::<SCHARR>(rows, width, dst),
                        EdgeKernel::Laplacian => edge_3x3_clamp_row::<LAPLACIAN>(rows, width, dst),
                        EdgeKernel::Roberts => unreachable!("Roberts is a 2x2 kernel"),
                    }
                    Ok(())
                },
            )
        });
    Ok((report?, backend))
}

/// Bytes of one worker's decoded-luma ring for `src`.
pub(crate) fn edge_3x3_ring_bytes(src: LumaRows<'_>) -> usize {
    if matches!(
        src.kind(),
        LumaSourceKind::Yuyv | LumaSourceKind::PackedColor(_)
    ) {
        src.width().saturating_mul(3)
    } else {
        0
    }
}

/// Worker-local decoded luma rows, keyed by source row.
struct EdgeLumaRing {
    rows: Vec<u8>,
    tags: [usize; 3],
}

impl EdgeLumaRing {
    fn ensure(&mut self, src: LumaRows<'_>, width: usize, y: usize) -> EidosResult<()> {
        let slot = y % 3;
        if self.tags[slot] != y {
            src.row(y)?
                .copy_luma_to(&mut self.rows[slot * width..][..width])?;
            self.tags[slot] = y;
        }
        Ok(())
    }
}

/// One 3x3 clamp Laplacian row from `rows[..][..width]`, noting its backend.
pub(crate) fn laplacian_clamp_row_vector(rows: [&[u8]; 3], width: usize, dst: &mut [u8]) {
    edge_3x3_clamp_row::<LAPLACIAN>(rows.map(|row| &row[..width]), width, dst);
}

fn edge_3x3_clamp_row<const KIND: u8>(rows: [&[u8]; 3], width: usize, dst: &mut [u8]) {
    let count = width.saturating_sub(2);
    let start = 1.min(width);
    // Exact-length shifted views let the lane loads drop their bounds checks.
    let (vector, backend) = dispatch(Edge3x3::<KIND> {
        taps: [
            shifted_views(rows[0], count),
            shifted_views(rows[1], count),
            shifted_views(rows[2], count),
        ],
        dst: &mut dst[start..start + count],
        count,
    });
    for x in [0, width.saturating_sub(1)].into_iter().take(width) {
        dst[x] = edge_3x3_clamp_pixel::<KIND>(rows, width, x);
    }
    crate::backend::note_vector_row(backend, width, vector);
}

fn shifted_views(row: &[u8], count: usize) -> [&[u8]; 3] {
    [0, 1, 2].map(|dx| &row[dx.min(row.len())..][..count])
}

fn edge_3x3_clamp_pixel<const KIND: u8>(rows: [&[u8]; 3], width: usize, x: usize) -> u8 {
    let columns = [x.saturating_sub(1), x, (x + 1).min(width - 1)];
    let tap = |row: usize, column: usize| i32::from(rows[row][columns[column]]);
    let (side, center, divisor) = match KIND {
        SOBEL => (1, 2, 4),
        PREWITT => (1, 1, 3),
        SCHARR => (3, 10, 16),
        _ => {
            let laplacian = 4 * tap(1, 1) - tap(0, 1) - tap(2, 1) - tap(1, 0) - tap(1, 2);
            return laplacian.unsigned_abs().min(255) as u8;
        }
    };
    let gx = side * (tap(0, 2) - tap(0, 0))
        + center * (tap(1, 2) - tap(1, 0))
        + side * (tap(2, 2) - tap(2, 0));
    let gy = side * (tap(2, 0) - tap(0, 0))
        + center * (tap(2, 1) - tap(0, 1))
        + side * (tap(2, 2) - tap(0, 2));
    ((gx.unsigned_abs() + gy.unsigned_abs()) / divisor).min(255) as u8
}

struct Edge3x3<'a, const KIND: u8> {
    /// `taps[row][dx]` is source row `row` shifted by `dx` columns.
    taps: [[&'a [u8]; 3]; 3],
    dst: &'a mut [u8],
    count: usize,
}

impl<const KIND: u8> LaneStep for Edge3x3<'_, KIND> {
    #[inline(always)]
    fn step<V: U8x>(&mut self, x: usize) {
        let lanes = x..x + V::LANES;
        let [top, middle, bottom] = self.taps;
        let t0 = V::load(&top[0][lanes.clone()]).widen();
        let t1 = V::load(&top[1][lanes.clone()]).widen();
        let t2 = V::load(&top[2][lanes.clone()]).widen();
        let m0 = V::load(&middle[0][lanes.clone()]).widen();
        let m2 = V::load(&middle[2][lanes.clone()]).widen();
        let b0 = V::load(&bottom[0][lanes.clone()]).widen();
        let b1 = V::load(&bottom[1][lanes.clone()]).widen();
        let b2 = V::load(&bottom[2][lanes.clone()]).widen();
        let out = if KIND == LAPLACIAN {
            let m1 = V::load(&middle[1][lanes.clone()]).widen();
            [
                laplacian(t1[0], m0[0], m1[0], m2[0], b1[0]),
                laplacian(t1[1], m0[1], m1[1], m2[1], b1[1]),
            ]
        } else {
            [
                gradient::<_, KIND>([t0[0], t1[0], t2[0]], [m0[0], m2[0]], [b0[0], b1[0], b2[0]]),
                gradient::<_, KIND>([t0[1], t1[1], t2[1]], [m0[1], m2[1]], [b0[1], b1[1], b2[1]]),
            ]
        };
        V::narrow_sat(out).store(&mut self.dst[lanes]);
    }
}

impl<const KIND: u8> U8Kernel for Edge3x3<'_, KIND> {
    /// Columns written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let count = self.count;
        run_lanes::<V, _>(&mut self, 0, count)
    }
}

#[inline(always)]
fn abs<I: I16x>(value: I) -> I {
    value.max(I::splat(0).wrapping_sub(value))
}

/// `|4 * center - up - left - right - down|`; `narrow_sat` clamps to 255.
#[inline(always)]
fn laplacian<I: I16x>(up: I, left: I, center: I, right: I, down: I) -> I {
    abs(center
        .shl::<2>()
        .wrapping_sub(up)
        .wrapping_sub(left)
        .wrapping_sub(right)
        .wrapping_sub(down))
}

/// `(|gx| + |gy|) / divisor` of one kernel over the eight outer taps.
#[inline(always)]
fn gradient<I: I16x, const KIND: u8>(top: [I; 3], middle: [I; 2], bottom: [I; 3]) -> I {
    let dx = [
        top[2].wrapping_sub(top[0]),
        middle[1].wrapping_sub(middle[0]),
        bottom[2].wrapping_sub(bottom[0]),
    ];
    let dy = [
        bottom[0].wrapping_sub(top[0]),
        bottom[1].wrapping_sub(top[1]),
        bottom[2].wrapping_sub(top[2]),
    ];
    let sum = abs(weigh::<I, KIND>(dx)).wrapping_add(abs(weigh::<I, KIND>(dy)));
    match KIND {
        SOBEL => sum.shr::<2>(),
        SCHARR => sum.shr::<4>(),
        _ => divide_by_3(sum),
    }
}

/// One direction's weighted sum of the three tap differences.
#[inline(always)]
fn weigh<I: I16x, const KIND: u8>(d: [I; 3]) -> I {
    match KIND {
        SOBEL => d[0].wrapping_add(d[1].shl::<1>()).wrapping_add(d[2]),
        PREWITT => d[0].wrapping_add(d[1]).wrapping_add(d[2]),
        _ => d[0]
            .wrapping_add(d[2])
            .wrapping_mul(I::splat(3))
            .wrapping_add(d[1].wrapping_mul(I::splat(10))),
    }
}

/// `sum / 3` for `sum <= 1530`: `21 sum / 64` is at most eight short and stays
/// below `2^15`, and the remainder `r < 27` divides exactly by `11 / 32`.
#[inline(always)]
fn divide_by_3<I: I16x>(sum: I) -> I {
    let q = sum.wrapping_mul(I::splat(21)).shr::<6>();
    let r = sum.wrapping_sub(q.wrapping_mul(I::splat(3)));
    q.wrapping_add(r.wrapping_mul(I::splat(11)).shr::<5>())
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_frame::vector::Lane1;

    #[test]
    fn divide_by_3_is_exact_for_every_prewitt_magnitude() {
        for sum in 0..=1530 {
            let q = divide_by_3::<<Lane1 as U8x>::I16>(I16x::splat(sum as i16));
            assert_eq!(
                Lane1::narrow_sat([q, q]).0,
                (sum / 3).min(255) as u8,
                "{sum}"
            );
        }
    }
}
