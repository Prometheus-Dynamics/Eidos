//! 3x3 clamp-border Sobel, Prewitt, Scharr and Laplacian on the vector layer.
//!
//! `EdgeLuma` picks per kernel and build whether this route runs.
//!
//! Each output register loads its nine taps from the luma rows and works in
//! 16-bit lanes: a gradient's `|gx| + |gy|` is at most `8160` (Scharr), so
//! nothing overflows. Derived luma (YUYV, packed color) is decoded into a
//! worker-local three-row ring first. The first and last columns clamp their
//! taps and run as scalar code.

use super::*;
use crate::lanes::{
    LaneStep, for_each_clamped_row_triple, run_lanes, run_lanes_overlapping, shifted_views,
};
use eidos_frame::vector::{F32x, I16x, I32x, U8Kernel, U8x, dispatch};

/// Whether Sobel, Prewitt and Scharr run on this vector layer: `wide`-only
/// builds, where it is level with or faster than the scalar-backed routes.
/// The x86 and NEON builds keep their hand-written gradient kernels.
pub(crate) const VECTOR_LAYER_GRADIENTS: bool = cfg!(feature = "simd")
    && !cfg!(any(
        all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64")
        ),
        all(
            feature = "neon",
            any(
                target_arch = "aarch64",
                all(target_arch = "arm", target_os = "linux")
            )
        )
    ));

const SOBEL: u8 = 0;
const PREWITT: u8 = 1;
const SCHARR: u8 = 2;
const LAPLACIAN: u8 = 3;

/// Writes every output row of a 3x3 clamp edge kernel, returning the
/// executor report and the backend that wrote most pixels.
pub(crate) fn edge_3x3_clamp_rows_vector(
    kernel: EdgeKernel,
    src: &LumaRows<'_>,
    dst: &mut eidos_core::FrameLease,
    rings: &eidos_frame::worker_scratch::WorkerScratchPool<crate::lanes::LumaRing<3>>,
) -> EidosResult<(row_execution::RowExecutionReport, CvBackendKind)> {
    let width = src.width();
    let (report, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            for_each_clamped_row_triple(src, dst, rings, |rows, dst| {
                let (vector, backend) = match kernel {
                    EdgeKernel::Sobel => edge_3x3_clamp_row::<SOBEL>(rows, width, dst),
                    EdgeKernel::Prewitt => edge_3x3_clamp_row::<PREWITT>(rows, width, dst),
                    EdgeKernel::Scharr => edge_3x3_clamp_row::<SCHARR>(rows, width, dst),
                    EdgeKernel::Laplacian => edge_3x3_clamp_row::<LAPLACIAN>(rows, width, dst),
                    EdgeKernel::Roberts => unreachable!("Roberts is a 2x2 kernel"),
                };
                crate::backend::note_vector_row(backend, width, vector);
            })
        });
    Ok((report?, backend))
}

/// One 3x3 clamp Laplacian row from `rows[..][..width]`, noting its backend.
pub(crate) fn laplacian_clamp_row_vector(rows: [&[u8]; 3], width: usize, dst: &mut [u8]) {
    let (vector, backend) =
        edge_3x3_clamp_row::<LAPLACIAN>(rows.map(|row| &row[..width]), width, dst);
    crate::backend::note_vector_row(backend, width, vector);
}

/// One 3x3 clamp gradient magnitude row from `rows[..][..width]`, returning
/// the backend that wrote most of its pixels.
pub(crate) fn gradient_clamp_row_vector(
    kernel: SobelLikeKernel,
    rows: [&[u8]; 3],
    width: usize,
    dst: &mut [u8],
) -> CvBackendKind {
    let rows = rows.map(|row| &row[..width]);
    let (vector, backend) = match kernel {
        SobelLikeKernel::Sobel => edge_3x3_clamp_row::<SOBEL>(rows, width, dst),
        SobelLikeKernel::Prewitt => edge_3x3_clamp_row::<PREWITT>(rows, width, dst),
        SobelLikeKernel::Scharr => edge_3x3_clamp_row::<SCHARR>(rows, width, dst),
    };
    if 2 * vector > width {
        backend
    } else {
        CvBackendKind::ScalarSpecialized
    }
}

/// Writes one row and returns how many columns full registers wrote, and
/// on which backend.
fn edge_3x3_clamp_row<const KIND: u8>(
    rows: [&[u8]; 3],
    width: usize,
    dst: &mut [u8],
) -> (usize, CvBackendKind) {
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
    (vector, backend)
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

/// `sum / 3` for `sum <= 1530`: `sum * 21846 / 2^16` overshoots `sum / 3` by
/// at most `1530 * 2 / (3 * 2^16) < 1 / 3`, so the floor is exact.
#[inline(always)]
fn divide_by_3<I: I16x>(sum: I) -> I {
    sum.mul_high(I::splat(21846))
}

/// One 3x3 clamp gradient orientation row from `rows[..][..width]`, the
/// interior on the vector layer and the two edge columns scalar. Returns
/// how many columns full registers wrote, and on which backend.
pub(crate) fn gradient_orientation_clamp_row_vector(
    kernel: SobelLikeKernel,
    rows: [&[u8]; 3],
    width: usize,
    dst: &mut [u8],
) -> (usize, CvBackendKind) {
    let rows = rows.map(|row| &row[..width]);
    match kernel {
        SobelLikeKernel::Sobel => orientation_3x3_clamp_row::<SOBEL>(rows, width, dst),
        SobelLikeKernel::Prewitt => orientation_3x3_clamp_row::<PREWITT>(rows, width, dst),
        SobelLikeKernel::Scharr => orientation_3x3_clamp_row::<SCHARR>(rows, width, dst),
    }
}

fn orientation_3x3_clamp_row<const KIND: u8>(
    rows: [&[u8]; 3],
    width: usize,
    dst: &mut [u8],
) -> (usize, CvBackendKind) {
    let count = width.saturating_sub(2);
    let start = 1.min(width);
    let result = dispatch(Orientation3x3::<KIND> {
        taps: [
            shifted_views(rows[0], count),
            shifted_views(rows[1], count),
            shifted_views(rows[2], count),
        ],
        dst: &mut dst[start..start + count],
        count,
    });
    for x in [0, width.saturating_sub(1)].into_iter().take(width) {
        let columns = [x.saturating_sub(1), x, (x + 1).min(width - 1)];
        let taps = rows.map(|row| columns.map(|column| row[column]));
        dst[x] = orientation_3x3_pixel::<KIND>(taps);
    }
    result
}

/// The scalar orientation of one pixel from its nine taps
/// (`taps[row][column]`).
#[inline(always)]
fn orientation_3x3_pixel<const KIND: u8>(taps: [[u8; 3]; 3]) -> u8 {
    let tap = |row: usize, column: usize| i16::from(taps[row][column]);
    let (side, center) = match KIND {
        SOBEL => (1, 2),
        PREWITT => (1, 1),
        _ => (3, 10),
    };
    let gx = side * (tap(0, 2) - tap(0, 0))
        + center * (tap(1, 2) - tap(1, 0))
        + side * (tap(2, 2) - tap(2, 0));
    let gy = side * (tap(2, 0) - tap(0, 0))
        + center * (tap(2, 1) - tap(0, 1))
        + side * (tap(2, 2) - tap(0, 2));
    gradient_orientation(gx, gy)
}

struct Orientation3x3<'a, const KIND: u8> {
    /// `taps[row][dx]` is source row `row` shifted by `dx` columns.
    taps: [[&'a [u8]; 3]; 3],
    dst: &'a mut [u8],
    count: usize,
}

impl<const KIND: u8> LaneStep for Orientation3x3<'_, KIND> {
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
        // Plain `#[inline(always)]` calls, not closures: a closure would not
        // inherit the dispatch entry's target features, and the x86
        // intrinsics in it would stay out of line.
        let (low, low_outside) = orientation_half::<_, KIND>(
            [t0[0], t1[0], t2[0]],
            [m0[0], m2[0]],
            [b0[0], b1[0], b2[0]],
        );
        let (high, high_outside) = orientation_half::<_, KIND>(
            [t0[1], t1[1], t2[1]],
            [m0[1], m2[1]],
            [b0[1], b1[1], b2[1]],
        );
        V::narrow_sat([low, high]).store(&mut self.dst[lanes.clone()]);
        // Only Scharr reaches past the bucket table (|g| up to 4080); those
        // lanes take the scalar route and its direct `atan2`.
        if KIND == SCHARR && V::narrow_mask([low_outside, high_outside]).any() {
            for column in lanes {
                let taps = self.taps.map(|row| row.map(|view| view[column]));
                self.dst[column] = orientation_3x3_pixel::<KIND>(taps);
            }
        }
    }
}

impl<const KIND: u8> U8Kernel for Orientation3x3<'_, KIND> {
    /// Columns written by full registers.
    type Output = usize;

    #[inline(always)]
    fn run<V: U8x>(mut self) -> usize {
        let count = self.count;
        run_lanes_overlapping::<V, _>(&mut self, 0, count)
    }
}

/// [`orientation_lanes`] of one kernel over the eight outer taps.
#[inline(always)]
fn orientation_half<I: I16x, const KIND: u8>(
    top: [I; 3],
    middle: [I; 2],
    bottom: [I; 3],
) -> (I, I) {
    let gx = weigh::<I, KIND>([
        top[2].wrapping_sub(top[0]),
        middle[1].wrapping_sub(middle[0]),
        bottom[2].wrapping_sub(bottom[0]),
    ]);
    let gy = weigh::<I, KIND>([
        bottom[0].wrapping_sub(top[0]),
        bottom[1].wrapping_sub(top[1]),
        bottom[2].wrapping_sub(top[2]),
    ]);
    orientation_lanes(gx, gy)
}

/// The orientations of one register of gradients, as
/// [`gradient_orientation`] gives them, and the mask of lanes outside the
/// bucket table (their values are not valid).
#[inline(always)]
fn orientation_lanes<I: I16x>(gx: I, gy: I) -> (I, I) {
    let zero = I::splat(0);
    let (ax, ay) = (abs(gx), abs(gy));
    let steep = ay.gt_mask(ax);
    let smaller = ax.min(ay);
    let larger = ax.max(ay);
    let negative_x = zero.gt_mask(gx);
    let negative_y = zero.gt_mask(gy);
    // Table row: (gx < 0) * 256 + (gy < 0) * 128 + steep * 64.
    let row = negative_x
        .and(I::splat(256))
        .or(negative_y.and(I::splat(128)))
        .or(steep.and(I::splat(64)));
    let outside = larger.gt_mask(I::splat(GRADIENT_LUT_RADIUS as i16));
    // `larger` is zero only at the origin, which the axis cases override.
    let smaller = smaller.widen();
    let larger = larger.max(I::splat(1)).widen();
    let row = row.widen();
    let value = I::narrow_sat([
        bucket_values(smaller[0], larger[0], row[0]),
        bucket_values(smaller[1], larger[1], row[1]),
    ]);
    // Axes: gy == 0 gives 0 (origin), 128 (gx > 0) or 255 (gx < 0);
    // gx == 0 gives 191 (gy > 0) or 64 (gy < 0).
    let zero_x = gx.eq_mask(zero);
    let zero_y = gy.eq_mask(zero);
    let horizontal = I::select(
        zero_x,
        zero,
        I::select(negative_x, I::splat(255), I::splat(128)),
    );
    let vertical = I::select(negative_y, I::splat(64), I::splat(191));
    let value = I::select(zero_y, horizontal, I::select(zero_x, vertical, value));
    (value, outside)
}

/// The bucket table's orientation for 32-bit lanes of the smaller and the
/// larger magnitude (`larger >= 1`) and the table row of each lane.
#[inline(always)]
fn bucket_values<W: I32x>(smaller: W, larger: W, row: W) -> W {
    let ratio = smaller
        .to_f32()
        .div(larger.to_f32())
        .mul(W::F32::splat(ORIENTATION_RATIO_ONE as f32))
        .to_i32_trunc()
        .min(W::splat(ORIENTATION_RATIO_ONE as i32 - 1));
    // In 0..512: the row is at most 448 and the bucket below 64.
    let index = row.or(ratio.shr::<16>());
    let entry = W::gather_u32(&ORIENTATION_BUCKETS, index);
    // The fraction against the entry's top half as unsigned 32-bit values:
    // fraction << 16 exceeds the entry exactly when the fraction exceeds the
    // step, whatever the entry's two value bytes.
    let sign = W::splat(i32::MIN);
    let above = ratio.shl::<16>().xor(sign).gt_mask(entry.xor(sign));
    W::select(above, entry.shr::<8>(), entry).and(W::splat(0xff))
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

    /// Runs [`orientation_lanes`] over every gradient pair with both
    /// components in `-1100..=1100` and returns the first mismatch: a lane
    /// outside the bucket table must be flagged, and every other lane must
    /// match [`gradient_orientation`].
    struct EveryPair;

    impl U8Kernel for EveryPair {
        type Output = Option<(i16, i16, u8, bool)>;

        fn run<V: U8x>(self) -> Self::Output {
            type I<V> = <V as U8x>::I16;
            let lanes = <I<V> as I16x>::LANES;
            let mut gx = [0i16; 64];
            let mut value = [0i16; 64];
            let mut outside = [0i16; 64];
            for gy in -1100i16..=1100 {
                let mut x0 = -1100i16;
                while x0 <= 1100 {
                    for (lane, gx) in gx[..lanes].iter_mut().enumerate() {
                        *gx = (x0 + lane as i16).min(1100);
                    }
                    let (v, o) = orientation_lanes(
                        <I<V> as I16x>::load(&gx[..lanes]),
                        <I<V> as I16x>::splat(gy),
                    );
                    v.store(&mut value[..lanes]);
                    o.store(&mut outside[..lanes]);
                    for lane in 0..lanes {
                        let gx = gx[lane];
                        let beyond = gx.unsigned_abs().max(gy.unsigned_abs()) > GRADIENT_LUT_RADIUS;
                        let flagged = outside[lane] != 0;
                        let expected = gradient_orientation(gx, gy);
                        if flagged != beyond || (!beyond && value[lane] != i16::from(expected)) {
                            return Some((gx, gy, value[lane] as u8, flagged));
                        }
                    }
                    x0 += lanes as i16;
                }
            }
            None
        }
    }

    #[test]
    fn orientation_lanes_match_the_scalar_orientation_on_every_pair() {
        use daedalus_accel::Backend;
        let op = "eidos.filter.compute_gradient";
        crate::accel::conform_all(
            &[
                (op, Backend::Neon32),
                (op, Backend::Rvv),
                (op, Backend::Neon64),
                (op, Backend::X86Avx2),
                (op, Backend::X86Sse2),
            ],
            || {
                let (mismatch, backend) = dispatch(EveryPair);
                assert_eq!(mismatch, None, "{backend:?}");
                assert_eq!(EveryPair.run::<Lane1>(), None, "single lane");
            },
        );
    }
}
