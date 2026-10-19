#![allow(unsafe_code)]
//! NEON window kernels of the sparse Lucas-Kanade tracker. The arithmetic is
//! the scalar kernels' (`scalar.rs`) lane for lane: 14-bit weights in 16-bit
//! lanes, widening multiply-accumulates, and rounding narrowing shifts, so
//! the results are bit-identical. Windows whose row is not a multiple of
//! eight lanes end in a chunk that overlaps the previous one (interpolations
//! store the same values twice); sums run over the whole flat buffer and
//! take a scalar tail.

use core::arch::aarch64::{
    int16x4_t, int16x8_t, int32x4_t, int64x2_t, uint32x4_t, vabsq_s16, vaddl_u8, vaddq_s16,
    vaddq_u16, vaddq_u32, vaddvq_s64, vaddvq_u32, vcombine_s16, vcombine_u8, vdup_n_s16,
    vdupq_n_s16, vdupq_n_s64, vdupq_n_u16, vdupq_n_u32, vget_high_s16, vget_high_u8, vget_low_s16,
    vget_low_u8, vld1_u8, vld1q_s16, vld2q_u8, vmlal_s16, vmovl_u8, vmull_high_s16, vmull_s16,
    vmulq_s16, vpadalq_s32, vpaddlq_u16, vreinterpretq_s16_u16, vreinterpretq_u16_s16,
    vrshrn_n_s32, vshrn_n_u16, vst1q_s16, vst1q_u8, vsubq_s16,
};

use super::{Bilinear, VALUE_SHIFT, WEIGHT_BITS, scalar};

/// Lanes of one vector of 16-bit values.
const LANES: usize = 8;

// The rounding shifts below are spelled as constants: the intrinsics take
// them as const generics.
const _: () = assert!(VALUE_SHIFT == 9 && WEIGHT_BITS == 14);

/// The four tap weights, one per 16-bit lane (each fits: at most 2^14).
#[derive(Clone, Copy)]
struct Taps {
    w00: int16x4_t,
    w01: int16x4_t,
    w10: int16x4_t,
    w11: int16x4_t,
}

impl Taps {
    #[target_feature(enable = "neon")]
    #[inline]
    fn new(w: Bilinear) -> Self {
        Self {
            w00: vdup_n_s16(w.w00 as i16),
            w01: vdup_n_s16(w.w01 as i16),
            w10: vdup_n_s16(w.w10 as i16),
            w11: vdup_n_s16(w.w11 as i16),
        }
    }
}

/// The weighted sums of four tap vectors, as two halves of four 32-bit
/// lanes.
#[target_feature(enable = "neon")]
#[inline]
fn weighted(
    a: int16x8_t,
    b: int16x8_t,
    c: int16x8_t,
    d: int16x8_t,
    t: &Taps,
) -> (int32x4_t, int32x4_t) {
    let lo = vmlal_s16(
        vmlal_s16(
            vmlal_s16(vmull_s16(vget_low_s16(a), t.w00), vget_low_s16(b), t.w01),
            vget_low_s16(c),
            t.w10,
        ),
        vget_low_s16(d),
        t.w11,
    );
    let hi = vmlal_s16(
        vmlal_s16(
            vmlal_s16(vmull_s16(vget_high_s16(a), t.w00), vget_high_s16(b), t.w01),
            vget_high_s16(c),
            t.w10,
        ),
        vget_high_s16(d),
        t.w11,
    );
    (lo, hi)
}

/// Eight bilinear pixel values from the taps at `p0` and `p1` (and one
/// byte on), in [`super::VALUE_ONE`] units. Reads nine bytes from each.
#[target_feature(enable = "neon")]
#[inline]
unsafe fn pixel_lanes(p0: *const u8, p1: *const u8, t: &Taps) -> int16x8_t {
    // SAFETY: the caller guarantees nine readable bytes from `p0` and `p1`.
    let (a, b, c, d) = unsafe {
        (
            vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p0))),
            vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p0.add(1)))),
            vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p1))),
            vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p1.add(1)))),
        )
    };
    let (lo, hi) = weighted(a, b, c, d, t);
    vcombine_s16(vrshrn_n_s32::<9>(lo), vrshrn_n_s32::<9>(hi))
}

/// Eight bilinear derivatives from the taps at `p0` and `p1` (and one
/// element on), at the Scharr scale. Reads nine elements from each.
#[target_feature(enable = "neon")]
#[inline]
unsafe fn plane_lanes(p0: *const i16, p1: *const i16, t: &Taps) -> int16x8_t {
    // SAFETY: the caller guarantees nine readable elements from `p0` and `p1`.
    let (a, b, c, d) = unsafe {
        (
            vld1q_s16(p0),
            vld1q_s16(p0.add(1)),
            vld1q_s16(p1),
            vld1q_s16(p1.add(1)),
        )
    };
    let (lo, hi) = weighted(a, b, c, d, t);
    vcombine_s16(vrshrn_n_s32::<14>(lo), vrshrn_n_s32::<14>(hi))
}

/// One window row of bilinear pixel values, in [`super::VALUE_ONE`] units.
pub(super) fn interp_pixels(r0: &[u8], r1: &[u8], w: Bilinear, out: &mut [i16]) {
    let size = out.len();
    if size < LANES {
        return scalar::interp_pixels(r0, r1, w, out);
    }
    assert!(
        r0.len() > size && r1.len() > size,
        "window rows are one tap longer"
    );
    // SAFETY: NEON is part of the AArch64 baseline; the chunks read up to
    // `size + 1` elements of each row and write `size` of `out`.
    unsafe { interp_pixels_neon(r0, r1, w, out) }
}

#[target_feature(enable = "neon")]
unsafe fn interp_pixels_neon(r0: &[u8], r1: &[u8], w: Bilinear, out: &mut [i16]) {
    let size = out.len();
    let taps = Taps::new(w);
    let mut start = 0;
    loop {
        let x = start.min(size - LANES);
        // SAFETY: `x + LANES + 1 <= size + 1`, the rows' length; `x + LANES <= size`.
        unsafe {
            let value = pixel_lanes(r0.as_ptr().add(x), r1.as_ptr().add(x), &taps);
            vst1q_s16(out.as_mut_ptr().add(x), value);
        }
        if x + LANES >= size {
            break;
        }
        start += LANES;
    }
}

/// One window row of bilinear derivatives, at the Scharr scale.
pub(super) fn interp_planes(r0: &[i16], r1: &[i16], w: Bilinear, out: &mut [i16]) {
    let size = out.len();
    if size < LANES {
        return scalar::interp_planes(r0, r1, w, out);
    }
    assert!(
        r0.len() > size && r1.len() > size,
        "window rows are one tap longer"
    );
    // SAFETY: as for `interp_pixels`.
    unsafe { interp_planes_neon(r0, r1, w, out) }
}

#[target_feature(enable = "neon")]
unsafe fn interp_planes_neon(r0: &[i16], r1: &[i16], w: Bilinear, out: &mut [i16]) {
    let size = out.len();
    let taps = Taps::new(w);
    let mut start = 0;
    loop {
        let x = start.min(size - LANES);
        // SAFETY: as for `interp_pixels_neon`.
        unsafe {
            let value = plane_lanes(r0.as_ptr().add(x), r1.as_ptr().add(x), &taps);
            vst1q_s16(out.as_mut_ptr().add(x), value);
        }
        if x + LANES >= size {
            break;
        }
        start += LANES;
    }
}

/// One window row of the residual: the bilinear pixel values minus the
/// previous patch's values, in [`super::VALUE_ONE`] units.
pub(super) fn difference_row(r0: &[u8], r1: &[u8], w: Bilinear, values: &[i16], out: &mut [i16]) {
    let size = out.len();
    if size < LANES {
        return scalar::difference_row(r0, r1, w, values, out);
    }
    assert!(
        r0.len() > size && r1.len() > size,
        "window rows are one tap longer"
    );
    assert!(values.len() >= size, "one patch value per window pixel");
    // SAFETY: as for `interp_pixels`; `values` holds `size` elements.
    unsafe { difference_row_neon(r0, r1, w, values, out) }
}

#[target_feature(enable = "neon")]
unsafe fn difference_row_neon(r0: &[u8], r1: &[u8], w: Bilinear, values: &[i16], out: &mut [i16]) {
    let size = out.len();
    let taps = Taps::new(w);
    let mut start = 0;
    loop {
        let x = start.min(size - LANES);
        // SAFETY: as for `interp_pixels_neon`, and `x + LANES <= values.len()`.
        unsafe {
            let value = pixel_lanes(r0.as_ptr().add(x), r1.as_ptr().add(x), &taps);
            let patch = vld1q_s16(values.as_ptr().add(x));
            vst1q_s16(out.as_mut_ptr().add(x), vsubq_s16(value, patch));
        }
        if x + LANES >= size {
            break;
        }
        start += LANES;
    }
}

/// The exact sum of products `a[i] * b[i]`.
pub(super) fn dot(a: &[i16], b: &[i16]) -> i64 {
    let n = a.len().min(b.len());
    let full = n - n % LANES;
    // SAFETY: NEON is part of the AArch64 baseline; `full` elements of both
    // slices are in bounds.
    let head = unsafe { dot_neon(&a[..full], &b[..full]) };
    head + scalar::dot(&a[full..n], &b[full..n])
}

/// Products widened to 32 bits (each at most 2^26 in magnitude) and summed
/// into 64-bit lanes.
#[target_feature(enable = "neon")]
unsafe fn dot_neon(a: &[i16], b: &[i16]) -> i64 {
    let mut acc: int64x2_t = vdupq_n_s64(0);
    let mut i = 0;
    while i < a.len() {
        // SAFETY: `i + LANES <= a.len() == b.len()`.
        let (x, y) = unsafe { (vld1q_s16(a.as_ptr().add(i)), vld1q_s16(b.as_ptr().add(i))) };
        acc = vpadalq_s32(acc, vmull_s16(vget_low_s16(x), vget_low_s16(y)));
        acc = vpadalq_s32(acc, vmull_high_s16(x, y));
        i += LANES;
    }
    vaddvq_s64(acc)
}

/// The exact sum of absolute values.
pub(super) fn abs_sum(a: &[i16]) -> i64 {
    let full = a.len() - a.len() % LANES;
    // SAFETY: NEON is part of the AArch64 baseline.
    let head = unsafe { abs_sum_neon(&a[..full]) };
    head as i64 + scalar::abs_sum(&a[full..])
}

/// Absolute values (at most 2^13) paired into 32-bit lanes and summed; a
/// window's sum stays far below 2^32.
#[target_feature(enable = "neon")]
unsafe fn abs_sum_neon(a: &[i16]) -> u64 {
    let mut acc: uint32x4_t = vdupq_n_u32(0);
    let mut i = 0;
    while i < a.len() {
        // SAFETY: `i + LANES <= a.len()`.
        let x = unsafe { vld1q_s16(a.as_ptr().add(i)) };
        acc = vaddq_u32(acc, vpaddlq_u16(vreinterpretq_u16_s16(vabsq_s16(x))));
        i += LANES;
    }
    vaddvq_u32(acc) as u64
}

/// One output row of the 2x2 area reduction, 16 outputs a step.
pub(super) fn reduce_row(top: &[u8], bottom: &[u8], out: &mut [u8]) {
    let width = out.len();
    if width < 16 {
        return scalar::reduce_row(top, bottom, out);
    }
    assert!(top.len() >= 2 * width && bottom.len() >= 2 * width);
    // SAFETY: as for `interp_pixels`: 2x + 32 <= 2 * width for every step.
    unsafe { reduce_row_neon(top, bottom, out) }
}

#[target_feature(enable = "neon")]
unsafe fn reduce_row_neon(top: &[u8], bottom: &[u8], out: &mut [u8]) {
    let width = out.len();
    let mut start = 0;
    loop {
        let x = start.min(width - 16);
        // SAFETY: the 32 bytes at `2x` lie inside the `2 * width` rows.
        unsafe {
            // Deinterleaved: `.0` holds the even columns, `.1` the odd.
            let t = vld2q_u8(top.as_ptr().add(2 * x));
            let b = vld2q_u8(bottom.as_ptr().add(2 * x));
            let two = vdupq_n_u16(2);
            let lo = vaddq_u16(
                vaddl_u8(vget_low_u8(t.0), vget_low_u8(t.1)),
                vaddl_u8(vget_low_u8(b.0), vget_low_u8(b.1)),
            );
            let hi = vaddq_u16(
                vaddl_u8(vget_high_u8(t.0), vget_high_u8(t.1)),
                vaddl_u8(vget_high_u8(b.0), vget_high_u8(b.1)),
            );
            // (sum + 2) / 4 is at most 255, so the narrowing shift is exact.
            let mean = vcombine_u8(
                vshrn_n_u16::<2>(vaddq_u16(lo, two)),
                vshrn_n_u16::<2>(vaddq_u16(hi, two)),
            );
            vst1q_u8(out.as_mut_ptr().add(x), mean);
        }
        if x + 16 >= width {
            break;
        }
        start += 16;
    }
}

/// The vertical pass of the Scharr derivative over one row.
pub(super) fn scharr_vertical(
    above: &[u8],
    row: &[u8],
    below: &[u8],
    smooth: &mut [i16],
    diff: &mut [i16],
) {
    let width = smooth.len();
    if width < LANES {
        return scalar::scharr_vertical(above, row, below, smooth, diff);
    }
    assert!(above.len() >= width && row.len() >= width && below.len() >= width);
    assert!(diff.len() >= width);
    // SAFETY: as for `interp_pixels`, with eight-wide chunks inside `width`.
    unsafe { scharr_vertical_neon(above, row, below, smooth, diff) }
}

#[target_feature(enable = "neon")]
unsafe fn scharr_vertical_neon(
    above: &[u8],
    row: &[u8],
    below: &[u8],
    smooth: &mut [i16],
    diff: &mut [i16],
) {
    let width = smooth.len();
    let (three, ten) = (vdupq_n_s16(3), vdupq_n_s16(10));
    let mut start = 0;
    loop {
        let x = start.min(width - LANES);
        // SAFETY: `x + LANES <= width`, inside every row and the outputs.
        unsafe {
            let load = |p: *const u8| vreinterpretq_s16_u16(vmovl_u8(vld1_u8(p)));
            let a = load(above.as_ptr().add(x));
            let r = load(row.as_ptr().add(x));
            let b = load(below.as_ptr().add(x));
            let sum = vaddq_s16(vmulq_s16(vaddq_s16(a, b), three), vmulq_s16(r, ten));
            vst1q_s16(smooth.as_mut_ptr().add(x), sum);
            vst1q_s16(diff.as_mut_ptr().add(x), vsubq_s16(b, a));
        }
        if x + LANES >= width {
            break;
        }
        start += LANES;
    }
}

/// The horizontal pass of the Scharr derivative at the interior columns of a
/// row, eight a step (the last step overlaps the one before).
pub(super) fn scharr_horizontal(
    smooth: &[i16],
    diff: &[i16],
    out_x: &mut [i16],
    out_y: &mut [i16],
) {
    let width = smooth.len();
    if width < LANES + 2 {
        return scalar::scharr_horizontal(smooth, diff, out_x, out_y);
    }
    assert!(diff.len() >= width && out_x.len() >= width && out_y.len() >= width);
    // SAFETY: as for `interp_pixels`; the steps cover columns `1..width - 1`.
    unsafe { scharr_horizontal_neon(smooth, diff, out_x, out_y) }
}

#[target_feature(enable = "neon")]
unsafe fn scharr_horizontal_neon(
    smooth: &[i16],
    diff: &[i16],
    out_x: &mut [i16],
    out_y: &mut [i16],
) {
    let width = smooth.len();
    let (three, ten) = (vdupq_n_s16(3), vdupq_n_s16(10));
    // The last step starts at `width - 9`, so its eight columns end at
    // `width - 1`, the interior's end.
    let last = width - 9;
    let mut x = 1;
    loop {
        let at = x.min(last);
        // SAFETY: `at - 1 >= 0` and `at + 9 <= width`, inside both rows.
        unsafe {
            let sm = vld1q_s16(smooth.as_ptr().add(at - 1));
            let sp = vld1q_s16(smooth.as_ptr().add(at + 1));
            let dm = vld1q_s16(diff.as_ptr().add(at - 1));
            let dc = vld1q_s16(diff.as_ptr().add(at));
            let dp = vld1q_s16(diff.as_ptr().add(at + 1));
            vst1q_s16(out_x.as_mut_ptr().add(at), vsubq_s16(sp, sm));
            let dy = vaddq_s16(vmulq_s16(vaddq_s16(dm, dp), three), vmulq_s16(dc, ten));
            vst1q_s16(out_y.as_mut_ptr().add(at), dy);
        }
        if at >= last {
            break;
        }
        x = at + LANES;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A small deterministic generator for the test inputs.
    struct Lcg(u32);

    impl Lcg {
        fn next(&mut self) -> u32 {
            self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            self.0 >> 8
        }

        fn pixel(&mut self) -> u8 {
            // Extremes in the mix: flat 0 and 255 runs as well as noise.
            match self.next() % 8 {
                0 => 0,
                1 => 255,
                _ => (self.next() % 256) as u8,
            }
        }

        fn derivative(&mut self) -> i16 {
            // Scharr derivatives reach 8160 in magnitude.
            let v = (self.next() % 16321) as i32 - 8160;
            v as i16
        }

        fn fraction(&mut self) -> f32 {
            (self.next() % 1000) as f32 / 1000.0
        }
    }

    #[test]
    fn build_kernels_match_scalar_exactly() {
        let mut rng = Lcg(11);
        for width in (1..=40).chain([63, 64, 65, 1280]) {
            let row =
                |rng: &mut Lcg, n: usize| -> Vec<u8> { (0..n).map(|_| rng.pixel()).collect() };
            let (above, mid, below) = (
                row(&mut rng, width),
                row(&mut rng, width),
                row(&mut rng, width),
            );
            let (mut smooth_want, mut diff_want) = (vec![0i16; width], vec![0i16; width]);
            let (mut smooth_got, mut diff_got) = (vec![0i16; width], vec![0i16; width]);
            scalar::scharr_vertical(&above, &mid, &below, &mut smooth_want, &mut diff_want);
            scharr_vertical(&above, &mid, &below, &mut smooth_got, &mut diff_got);
            assert_eq!(smooth_got, smooth_want, "smooth width {width}");
            assert_eq!(diff_got, diff_want, "diff width {width}");

            let (mut x_want, mut y_want) = (vec![0i16; width], vec![0i16; width]);
            let (mut x_got, mut y_got) = (vec![0i16; width], vec![0i16; width]);
            scalar::scharr_horizontal(&smooth_want, &diff_want, &mut x_want, &mut y_want);
            scharr_horizontal(&smooth_want, &diff_want, &mut x_got, &mut y_got);
            assert_eq!(x_got, x_want, "dx width {width}");
            assert_eq!(y_got, y_want, "dy width {width}");

            // A reduction reads two rows of 2 * width pixels.
            let top = row(&mut rng, 2 * width);
            let bottom = row(&mut rng, 2 * width);
            let (mut want, mut got) = (vec![0u8; width], vec![0u8; width]);
            scalar::reduce_row(&top, &bottom, &mut want);
            reduce_row(&top, &bottom, &mut got);
            assert_eq!(got, want, "reduce width {width}");
        }
    }

    #[test]
    fn window_kernels_match_scalar_exactly() {
        let mut rng = Lcg(7);
        for size in (1..=30).chain([41, 64]) {
            for _ in 0..40 {
                let w = Bilinear::new(rng.fraction(), rng.fraction());
                let row = size + 1;
                let p0: Vec<u8> = (0..row).map(|_| rng.pixel()).collect();
                let p1: Vec<u8> = (0..row).map(|_| rng.pixel()).collect();
                let g0: Vec<i16> = (0..row).map(|_| rng.derivative()).collect();
                let g1: Vec<i16> = (0..row).map(|_| rng.derivative()).collect();
                let values: Vec<i16> = (0..size).map(|_| rng.pixel() as i16 * 32).collect();

                let (mut want, mut got) = (vec![0i16; size], vec![0i16; size]);
                scalar::interp_pixels(&p0, &p1, w, &mut want);
                interp_pixels(&p0, &p1, w, &mut got);
                assert_eq!(got, want, "interp_pixels size {size}");

                scalar::interp_planes(&g0, &g1, w, &mut want);
                interp_planes(&g0, &g1, w, &mut got);
                assert_eq!(got, want, "interp_planes size {size}");

                scalar::difference_row(&p0, &p1, w, &values, &mut want);
                difference_row(&p0, &p1, w, &values, &mut got);
                assert_eq!(got, want, "difference_row size {size}");

                let (x, y) = (&g0[..size], &g1[..size]);
                assert_eq!(dot(x, y), scalar::dot(x, y), "dot size {size}");
                assert_eq!(dot(x, x), scalar::dot(x, x), "dot size {size}");
                assert_eq!(
                    abs_sum(&want),
                    scalar::abs_sum(&want),
                    "abs_sum size {size}"
                );
            }
        }
    }
}
