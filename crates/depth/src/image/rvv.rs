#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The half downsample and the bilinear remap in RVV 1.0 (inline assembly
//! in `.option arch, +v`, the V bit read from `AT_HWCAP` by
//! `eidos_frame::rvv`; without V the scalar code runs). Written, untested
//! on board.
//!
//! The downsample splits each row pair into even and odd bytes with
//! segment loads and adds the 2x2 blocks in 16 bits, exact like the scalar
//! sums. The remap runs points in lanes: the range test as four compares,
//! the taps as masked `vluxei32` byte gathers (lanes outside the source
//! read nothing and take the border), and the interpolation as the scalar
//! `f32` operations in their order, rounding to nearest even, then the
//! truncating conversion of `as u8`, so every pixel is the scalar pixel.

use core::arch::asm;

use eidos_frame::BorrowedLuma;

pub(super) use eidos_frame::rvv::available;

/// One output row of [`super::downsample_half`]: `out[i]` is the rounded
/// mean of `a[2i]`, `a[2i + 1]`, `b[2i]` and `b[2i + 1]`.
pub(super) fn half_row(a: &[u8], b: &[u8], out: &mut [u8]) {
    let n = out.len();
    if n == 0 {
        return;
    }
    assert!(a.len() >= 2 * n && b.len() >= 2 * n);
    // SAFETY: V is present (checked by the caller); lane `i` reads bytes
    // `2i` and `2i + 1` of `a` and `b` and writes `out[i]`, all inside the
    // slices for `i < n`.
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "1:",
            "vsetvli {vl}, {n}, e8, m1, ta, ma",
            "vlseg2e8.v v8, ({a})",
            "vlseg2e8.v v10, ({b})",
            "vwaddu.vv v12, v8, v9",
            "vwaddu.wv v12, v12, v10",
            "vwaddu.wv v12, v12, v11",
            "vsetvli zero, zero, e16, m2, ta, ma",
            "vadd.vi v12, v12, 2",
            "vsetvli zero, zero, e8, m1, ta, ma",
            "vnsrl.wi v16, v12, 2",
            "vse8.v v16, ({o})",
            "slli {t}, {vl}, 1",
            "add {a}, {a}, {t}",
            "add {b}, {b}, {t}",
            "add {o}, {o}, {vl}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            ".option pop",
            t = out(reg) _,
            vl = out(reg) _,
            n = inout(reg) n => _,
            a = inout(reg) a.as_ptr() => _,
            b = inout(reg) b.as_ptr() => _,
            o = inout(reg) out.as_mut_ptr() => _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            out("v16") _,
            options(nostack),
        );
    }
}

/// [`super::remap_bilinear`] into `dst` (`points.len()` bytes).
pub(super) fn remap_bilinear(
    src: BorrowedLuma<'_>,
    points: &[[f32; 2]],
    border: u8,
    dst: &mut [u8],
) {
    let n = points.len();
    assert!(dst.len() >= n);
    let (width, height, stride) = (src.width(), src.height(), src.stride());
    if n == 0 {
        return;
    }
    let data = src.data();
    assert!(width > 0 && height > 0);
    // Every tap of an in-range point lies in the plane, and its offset
    // fits the 32-bit gather index.
    assert!(data.len() >= (height - 1) * stride + width);
    assert!(u32::try_from((height - 1) * stride + width).is_ok());
    let max_x = (width - 1) as f32;
    let max_y = (height - 1) as f32;
    // SAFETY: V is present (checked by the caller); lane `i` reads
    // `points[i]` and writes `dst[i]`. Its gathers run only where
    // `0 <= x <= width - 1` and `0 <= y <= height - 1` (the mask in v0), so
    // the truncated `x0 <= x1 <= width - 1` and `y0 <= y1 <= height - 1`
    // address bytes inside the plane (checked above).
    unsafe {
        asm!(
            ".option push",
            ".option arch, +v",
            "frrm {mode}",
            "fsrmi 0",
            "fmv.w.x {zero}, zero",
            "li {t}, 0x3f000000",
            "fmv.w.x {half}, {t}",
            "1:",
            "vsetvli {vl}, {n}, e32, m2, ta, ma",
            "vlseg2e32.v v8, ({p})",
            // in range: 0 <= x <= max_x and 0 <= y <= max_y (false on NaN)
            "vmfge.vf v1, v8, {zero}",
            "vmfge.vf v2, v10, {zero}",
            "vmfle.vf v3, v8, {mx}",
            "vmfle.vf v4, v10, {my}",
            "vmand.mm v1, v1, v2",
            "vmand.mm v3, v3, v4",
            "vmand.mm v0, v1, v3",
            // x0, y0 = trunc; x1, y1 = min(x0 + 1, last)
            "vfcvt.rtz.xu.f.v v12, v8",
            "vfcvt.rtz.xu.f.v v14, v10",
            "vadd.vi v16, v12, 1",
            "vminu.vx v16, v16, {wm1}",
            "vadd.vi v18, v14, 1",
            "vminu.vx v18, v18, {hm1}",
            // fx = x - x0, fy = y - y0
            "vfcvt.f.xu.v v20, v12",
            "vfsub.vv v20, v8, v20",
            "vfcvt.f.xu.v v22, v14",
            "vfsub.vv v22, v10, v22",
            // tap offsets
            "vmul.vx v14, v14, {stride}",
            "vmul.vx v18, v18, {stride}",
            "vadd.vv v24, v14, v12",
            "vadd.vv v26, v14, v16",
            "vadd.vv v28, v18, v12",
            "vadd.vv v30, v18, v16",
            "vsetvli zero, zero, e8, mf2, ta, ma",
            "vmv.v.i v1, 0",
            "vmv.v.i v2, 0",
            "vmv.v.i v3, 0",
            "vmv.v.i v4, 0",
            "vluxei32.v v1, ({d}), v24, v0.t",
            "vluxei32.v v2, ({d}), v26, v0.t",
            "vluxei32.v v3, ({d}), v28, v0.t",
            "vluxei32.v v4, ({d}), v30, v0.t",
            "vsetvli zero, zero, e32, m2, ta, ma",
            "vzext.vf4 v8, v1",
            "vfcvt.f.xu.v v8, v8",
            "vzext.vf4 v10, v2",
            "vfcvt.f.xu.v v10, v10",
            "vzext.vf4 v12, v3",
            "vfcvt.f.xu.v v12, v12",
            "vzext.vf4 v14, v4",
            "vfcvt.f.xu.v v14, v14",
            // top = p00 + (p01 - p00) fx; bottom = p10 + (p11 - p10) fx
            "vfsub.vv v10, v10, v8",
            "vfmul.vv v10, v10, v20",
            "vfadd.vv v10, v8, v10",
            "vfsub.vv v14, v14, v12",
            "vfmul.vv v14, v14, v20",
            "vfadd.vv v14, v12, v14",
            // (top + (bottom - top) fy) + 0.5, truncated
            "vfsub.vv v14, v14, v10",
            "vfmul.vv v14, v14, v22",
            "vfadd.vv v14, v10, v14",
            "vfadd.vf v14, v14, {half}",
            "vfcvt.rtz.xu.f.v v14, v14",
            "vsetvli zero, zero, e16, m1, ta, ma",
            "vnclipu.wi v16, v14, 0",
            "vsetvli zero, zero, e8, mf2, ta, ma",
            "vnclipu.wi v17, v16, 0",
            "vmv.v.x v18, {border}",
            "vmerge.vvm v18, v18, v17, v0",
            "vse8.v v18, ({o})",
            "slli {t}, {vl}, 3",
            "add {p}, {p}, {t}",
            "add {o}, {o}, {vl}",
            "sub {n}, {n}, {vl}",
            "bnez {n}, 1b",
            "fsrm {mode}",
            ".option pop",
            mode = out(reg) _,
            t = out(reg) _,
            vl = out(reg) _,
            zero = out(freg) _,
            half = out(freg) _,
            n = inout(reg) n => _,
            p = inout(reg) points.as_ptr().cast::<f32>() => _,
            o = inout(reg) dst.as_mut_ptr() => _,
            d = in(reg) data.as_ptr(),
            stride = in(reg) stride,
            wm1 = in(reg) width - 1,
            hm1 = in(reg) height - 1,
            mx = in(freg) max_x,
            my = in(freg) max_y,
            border = in(reg) usize::from(border),
            out("v0") _, out("v1") _, out("v2") _, out("v3") _, out("v4") _,
            out("v8") _, out("v9") _, out("v10") _, out("v11") _,
            out("v12") _, out("v13") _, out("v14") _, out("v15") _,
            out("v16") _, out("v17") _, out("v18") _, out("v19") _,
            out("v20") _, out("v21") _, out("v22") _, out("v23") _,
            out("v24") _, out("v25") _, out("v26") _, out("v27") _,
            out("v28") _, out("v29") _, out("v30") _, out("v31") _,
            options(nostack),
        );
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec;
    use alloc::vec::Vec;

    use super::*;

    fn noise(seed: &mut u64) -> u64 {
        *seed ^= *seed << 13;
        *seed ^= *seed >> 7;
        *seed ^= *seed << 17;
        *seed
    }

    #[test]
    fn rvv_downsample_and_remap_match_scalar_exactly() {
        crate::accel::conform(
            "eidos.depth.depth_downsample_remap",
            daedalus_accel::Backend::Rvv,
            || {
                if !available() {
                    return;
                }
                let mut seed = 0x2545_f491_4f6c_dd1du64;
                for (width, height, pad) in [
                    (2usize, 2usize, 0usize),
                    (3, 5, 1),
                    (17, 4, 3),
                    (64, 9, 0),
                    (130, 7, 5),
                    (321, 6, 2),
                ] {
                    let stride = width + pad;
                    let data: Vec<u8> = (0..stride * height)
                        .map(|_| noise(&mut seed) as u8)
                        .collect();
                    let image = BorrowedLuma::grey(&data, width, height, stride).unwrap();
                    // The half downsample, row by row.
                    let half = width / 2;
                    for y in 0..height / 2 {
                        let (a, b) = (image.line(2 * y), image.line(2 * y + 1));
                        let mut lanes = vec![0u8; half];
                        half_row(a, b, &mut lanes);
                        let scalar: Vec<u8> = (0..half)
                            .map(|i| {
                                let sum = u16::from(a[2 * i])
                                    + u16::from(a[2 * i + 1])
                                    + u16::from(b[2 * i])
                                    + u16::from(b[2 * i + 1]);
                                ((sum + 2) >> 2) as u8
                            })
                            .collect();
                        assert_eq!(lanes, scalar, "half row {y} of {width}x{height}");
                    }
                    // The remap over points inside, on the edges, outside and NaN.
                    let (mx, my) = ((width - 1) as f32, (height - 1) as f32);
                    let mut points = Vec::new();
                    for _ in 0..517 {
                        let u = (noise(&mut seed) % 10_000) as f32 / 10_000.0;
                        let v = (noise(&mut seed) % 10_000) as f32 / 10_000.0;
                        points.push([u * (mx + 2.0) - 1.0, v * (my + 2.0) - 1.0]);
                    }
                    points.extend([
                        [0.0, 0.0],
                        [mx, my],
                        [mx, 0.0],
                        [0.0, my],
                        [-0.0, 0.5],
                        [mx + 1e-3, 0.0],
                        [f32::NAN, 0.0],
                        [0.5, f32::INFINITY],
                        [-1e-7, 0.0],
                    ]);
                    for border in [0u8, 77] {
                        let mut lanes = vec![0u8; points.len()];
                        remap_bilinear(image.as_borrowed(), &points, border, &mut lanes);
                        let scalar: Vec<u8> = points
                            .iter()
                            .map(|&[x, y]| {
                                if x >= 0.0 && y >= 0.0 && x <= mx && y <= my {
                                    crate::image::sample_bilinear(image.as_borrowed(), x, y)
                                } else {
                                    border
                                }
                            })
                            .collect();
                        assert_eq!(lanes, scalar, "remap {width}x{height}");
                    }
                }
            },
        );
    }
}
