#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The copying warps on riscv64 in RVV 1.0 (inline assembly in
//! `.option arch, +v`, the V bit read from `AT_HWCAP` by `eidos_frame::rvv`;
//! without V the scalar rows run). Written, untested on board.
//!
//! The identity warp's rows are byte strips at LMUL 8 (the platform
//! `memcpy`, musl's on riscv64, moves a word at a time). The integer
//! translation's rows (the affine warp and the prepared translation remap)
//! are the same copy between two border spans, each span the edge pixel
//! repeated by a segment store of one to four broadcast channels. Byte
//! moves only, so every row is the scalar row.
//!
//! The Cubic and Lanczos3 warps and remaps (`super::sample_kernel`) run a
//! row's pixels as lanes: the map, the tap fractions and the weights stay
//! scalar (the Lanczos weights take `sin`), and each run of pixels whose
//! taps are all inside the source gathers its taps (`vluxei32`) and sums
//! them with fused multiply-adds (`vfmacc`, the scalar `mul_add`) in the
//! scalar's order: per tap row the horizontal sum, then that sum into the
//! total; the total rounds half away from zero (`vfcvt` under RMM) and
//! saturates. Pixels with a tap outside the source, or a non-finite point,
//! take the scalar sampler, in row order.

use super::*;
use crate::interp_weights::{MAX_TAPS, SeparableKernel};
use core::arch::asm;

/// `dst.copy_from_slice(src)`; `false` without V or for slices of different
/// lengths (the scalar copy reports them).
pub(crate) fn copy(src: &[u8], dst: &mut [u8]) -> bool {
    if !eidos_frame::rvv::available() || src.len() != dst.len() {
        return false;
    }
    if !src.is_empty() {
        // SAFETY: V is present; both slices hold `len` bytes, one shared and
        // one exclusive, so they do not overlap.
        unsafe { copy_loop(src.as_ptr(), dst.as_mut_ptr(), src.len()) };
    }
    true
}

/// `super::copy_translated_clamp_row` (`bpp` 1 to 4); `false` without V or
/// for another pixel size.
pub(crate) fn translated_clamp_row(
    src: &[u8],
    dst: &mut [u8],
    src_width: usize,
    dst_width: usize,
    bpp: usize,
    tx: i32,
) -> bool {
    if !eidos_frame::rvv::available() || !(1..=4).contains(&bpp) {
        return false;
    }
    let first = &src[..bpp];
    let last_start = (src_width - 1) * bpp;
    let last = &src[last_start..last_start + bpp];
    // The scalar walk's bounds in closed form: `dx + tx < 0` up to `lead`,
    // `dx + tx < src_width` up to `end`.
    let lead = (-(tx as i64)).clamp(0, dst_width as i64) as usize;
    let end = (src_width as i64 - tx as i64).clamp(lead as i64, dst_width as i64) as usize;
    fill(&mut dst[..lead * bpp], first);
    if end > lead {
        let sx = (lead as i64 + tx as i64) as usize;
        let bytes = (end - lead) * bpp;
        copy(
            &src[sx * bpp..sx * bpp + bytes],
            &mut dst[lead * bpp..lead * bpp + bytes],
        );
    }
    fill(&mut dst[end * bpp..dst_width * bpp], last);
    true
}

/// `dst` as `pixel` repeated (`dst.len()` a multiple of `pixel.len()`, 1 to 4).
fn fill(dst: &mut [u8], pixel: &[u8]) {
    let bpp = pixel.len();
    let n = dst.len() / bpp;
    if n == 0 {
        return;
    }
    let mut c = [0usize; 4];
    for (c, &p) in c.iter_mut().zip(pixel) {
        *c = usize::from(p);
    }
    // SAFETY: V is present (the caller checked); `n` pixels of `bpp` bytes
    // lie inside `dst`.
    unsafe { fill_loop(dst.as_mut_ptr(), n, bpp, c) };
}

#[inline(never)]
unsafe fn copy_loop(src: *const u8, dst: *mut u8, n: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m8, ta, ma",
        "vle8.v v8, ({src})",
        "vse8.v v8, ({dst})",
        "add {src}, {src}, {vl}",
        "add {dst}, {dst}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        dst = inout(reg) dst => _,
        options(nostack),
    );
}

#[inline(never)]
unsafe fn fill_loop(dst: *mut u8, n: usize, bpp: usize, c: [usize; 4]) {
    asm!(
        ".option push",
        ".option arch, +v",
        "vsetvli {vl}, {n}, e8, m1, ta, ma",
        "vmv.v.x v8, {c0}",
        "vmv.v.x v9, {c1}",
        "vmv.v.x v10, {c2}",
        "vmv.v.x v11, {c3}",
        "2:",
        "vsetvli {vl}, {n}, e8, m1, ta, ma",
        "li {t}, 2",
        "bltu {bpp}, {t}, 3f",
        "beq {bpp}, {t}, 4f",
        "li {t}, 3",
        "beq {bpp}, {t}, 5f",
        "vsseg4e8.v v8, ({dst})",
        "j 6f",
        "3:",
        "vse8.v v8, ({dst})",
        "j 6f",
        "4:",
        "vsseg2e8.v v8, ({dst})",
        "j 6f",
        "5:",
        "vsseg3e8.v v8, ({dst})",
        "6:",
        "mul {t}, {vl}, {bpp}",
        "add {dst}, {dst}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        dst = inout(reg) dst => _,
        bpp = in(reg) bpp,
        c0 = in(reg) c[0],
        c1 = in(reg) c[1],
        c2 = in(reg) c[2],
        c3 = in(reg) c[3],
        options(nostack),
    );
}

/// Pixels gathered per lane batch.
const BATCH: usize = 64;

/// The lane batch of one row: per pixel the byte offset of its first tap and
/// the tap weights, tap-major.
struct Batch {
    offsets: [u32; BATCH],
    wx: [[f32; BATCH]; MAX_TAPS],
    wy: [[f32; BATCH]; MAX_TAPS],
    first: usize,
    len: usize,
}

/// One destination row `x_start..x_end` of `super::execute_kernel_remap_rows`;
/// `Ok(false)` without V or for a source the lanes cannot address.
#[allow(clippy::too_many_arguments)]
pub(crate) fn kernel_row<F>(
    rows: &eidos_core::VisibleRows<'_>,
    (width, height, bpp): (usize, usize, usize),
    border: BorderMode,
    map: &F,
    (dy, x_start, x_end): (usize, usize, usize),
    kernel: SeparableKernel,
    dst_row: &mut [u8],
) -> EidosResult<bool>
where
    F: Fn(usize, usize) -> PointF + Sync,
{
    if !eidos_frame::rvv::available() || !(1..=4).contains(&bpp) || width == 0 || height == 0 {
        return Ok(false);
    }
    let stride = rows.stride();
    let last = (height - 1)
        .checked_mul(stride)
        .and_then(|v| v.checked_add(width * bpp));
    if rows.len() < height
        || rows.row_bytes() < width * bpp
        || last.is_none_or(|v| v > u32::MAX as usize)
    {
        return Ok(false);
    }
    let Some(row0) = rows.row(0) else {
        return Ok(false);
    };
    let base = row0.data().as_ptr();
    if dst_row.len() < x_end * bpp {
        // The scalar row reports the short destination.
        return Ok(false);
    }
    let taps = kernel.taps();
    let mut batch = Batch {
        offsets: [0; BATCH],
        wx: [[0.0; BATCH]; MAX_TAPS],
        wy: [[0.0; BATCH]; MAX_TAPS],
        first: x_start,
        len: 0,
    };
    for dx in x_start..x_end {
        let point = map(dx, dy);
        let lanes = point.x.is_finite() && point.y.is_finite() && {
            let x_floor = point.x.floor();
            let y_floor = point.y.floor();
            let x_first = (x_floor as i32).saturating_sub(kernel.lead());
            let y_first = (y_floor as i32).saturating_sub(kernel.lead());
            let inside = x_first >= 0
                && y_first >= 0
                && (x_first as usize).saturating_add(taps) <= width
                && (y_first as usize).saturating_add(taps) <= height;
            if inside {
                if batch.len == 0 {
                    batch.first = dx;
                }
                let i = batch.len;
                let wx = kernel.weights(point.x - x_floor);
                let wy = kernel.weights(point.y - y_floor);
                for k in 0..taps {
                    batch.wx[k][i] = wx[k];
                    batch.wy[k][i] = wy[k];
                }
                batch.offsets[i] = (y_first as usize * stride + x_first as usize * bpp) as u32;
                batch.len += 1;
                if batch.len == BATCH {
                    flush(&mut batch, base, stride, bpp, taps, dst_row);
                }
            }
            inside
        };
        if !lanes {
            flush(&mut batch, base, stride, bpp, taps, dst_row);
            let sample = sample_kernel(rows, width, height, bpp, border, point, kernel)?;
            dst_row[dx * bpp..(dx + 1) * bpp].copy_from_slice(&sample[..bpp]);
        }
    }
    flush(&mut batch, base, stride, bpp, taps, dst_row);
    Ok(true)
}

/// Writes the batch's pixels and empties it.
fn flush(
    batch: &mut Batch,
    base: *const u8,
    stride: usize,
    bpp: usize,
    taps: usize,
    dst_row: &mut [u8],
) {
    let n = batch.len;
    if n == 0 {
        return;
    }
    let out = &mut dst_row[batch.first * bpp..(batch.first + n) * bpp];
    for c in 0..bpp {
        // SAFETY: V is present (`kernel_row`); every lane's taps lie inside
        // the source plane (the inside test against `width`, `height` and
        // the checked stride), the weight rows hold `BATCH >= n` lanes, and
        // the strided store writes byte `c` of the `n` pixels in `out`.
        unsafe {
            kernel_loop(
                base,
                batch.offsets.as_ptr(),
                [batch.wx.as_ptr().cast(), batch.wy.as_ptr().cast()],
                (n, c, bpp, stride, taps),
                out.as_mut_ptr().add(c),
            )
        };
    }
    batch.len = 0;
}

#[inline(never)]
unsafe fn kernel_loop(
    base: *const u8,
    offsets: *const u32,
    [wx, wy]: [*const f32; 2],
    (n, c, bpp, stride, taps): (usize, usize, usize, usize, usize),
    out: *mut u8,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e32, m4, ta, ma",
        "vle32.v v8, ({off})",
        "vadd.vx v8, v8, {c}",
        "vmv.v.i v16, 0",
        "mv {pky}, {wy}",
        "mv {ky}, zero",
        "mv {rowoff}, zero",
        "3:",
        "vmv.v.i v20, 0",
        "mv {pkx}, {wx}",
        "mv {kx}, zero",
        "mv {coloff}, {rowoff}",
        "4:",
        "vadd.vx v12, v8, {coloff}",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vluxei32.v v4, ({base}), v12",
        "vsetvli zero, {vl}, e32, m4, ta, ma",
        "vzext.vf4 v24, v4",
        "vfcvt.f.xu.v v24, v24",
        "vle32.v v28, ({pkx})",
        "vfmacc.vv v20, v24, v28",
        "addi {pkx}, {pkx}, {row}",
        "add {coloff}, {coloff}, {bpp}",
        "addi {kx}, {kx}, 1",
        "bltu {kx}, {taps}, 4b",
        "vle32.v v28, ({pky})",
        "vfmacc.vv v16, v20, v28",
        "addi {pky}, {pky}, {row}",
        "add {rowoff}, {rowoff}, {stride}",
        "addi {ky}, {ky}, 1",
        "bltu {ky}, {taps}, 3b",
        // Round half away from zero (RMM), saturate to a byte.
        "fsrmi {frm}, 4",
        "vfcvt.x.f.v v16, v16",
        "fsrm {frm}",
        "vmax.vx v16, v16, zero",
        "vmin.vx v16, v16, {c255}",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vnsrl.wi v4, v16, 0",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vnsrl.wi v4, v4, 0",
        "vsse8.v v4, ({out}), {bpp}",
        "slli {t}, {vl}, 2",
        "add {off}, {off}, {t}",
        "add {wx}, {wx}, {t}",
        "add {wy}, {wy}, {t}",
        "mul {t}, {vl}, {bpp}",
        "add {out}, {out}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        frm = out(reg) _,
        pkx = out(reg) _,
        pky = out(reg) _,
        kx = out(reg) _,
        ky = out(reg) _,
        rowoff = out(reg) _,
        coloff = out(reg) _,
        n = inout(reg) n => _,
        off = inout(reg) offsets => _,
        wx = inout(reg) wx => _,
        wy = inout(reg) wy => _,
        out = inout(reg) out => _,
        base = in(reg) base,
        c = in(reg) c,
        bpp = in(reg) bpp,
        stride = in(reg) stride,
        taps = in(reg) taps,
        c255 = in(reg) 255usize,
        row = const BATCH * 4,
        options(nostack),
    );
}

/// One destination row of the bilinear float remap under a non-Clamp border
/// (`execute_linear_remap_rows`): inside pixels in batches of lanes, the
/// others through `sample_linear`, in row order. `Ok(false)`, with nothing
/// written, without V or for a source or destination the scalar row must
/// report.
pub(crate) fn linear_row<F>(
    rows: &eidos_core::VisibleRows<'_>,
    (width, height, bpp): (usize, usize, usize),
    border: BorderMode,
    map: &F,
    (dy, x_start, x_end): (usize, usize, usize),
    dst_row: &mut [u8],
) -> EidosResult<bool>
where
    F: Fn(usize, usize) -> PointF + Sync,
{
    if !eidos_frame::rvv::available() || !(1..=4).contains(&bpp) || width == 0 || height == 0 {
        return Ok(false);
    }
    let stride = rows.stride();
    let last = (height - 1)
        .checked_mul(stride)
        .and_then(|v| v.checked_add(width * bpp));
    if rows.len() < height
        || rows.row_bytes() < width * bpp
        || last.is_none_or(|v| v > u32::MAX as usize)
        || dst_row.len() < x_end * bpp
    {
        return Ok(false);
    }
    let Some(row0) = rows.row(0) else {
        return Ok(false);
    };
    let base = row0.data().as_ptr();
    let mut batch = LinearBatch {
        offsets: [0; BATCH],
        wx: [0.0; BATCH],
        wy: [0.0; BATCH],
        first: x_start,
        len: 0,
    };
    for dx in x_start..x_end {
        let point = map(dx, dy);
        let lanes = point.x.is_finite() && point.y.is_finite() && {
            let x0 = point.x.floor();
            let y0 = point.y.floor();
            let (xi, yi) = (x0 as i32, y0 as i32);
            let inside = xi >= 0
                && yi >= 0
                && (xi as usize).saturating_add(1) < width
                && (yi as usize).saturating_add(1) < height;
            if inside {
                if batch.len == 0 {
                    batch.first = dx;
                }
                let i = batch.len;
                batch.wx[i] = point.x - x0;
                batch.wy[i] = point.y - y0;
                batch.offsets[i] = (yi as usize * stride + xi as usize * bpp) as u32;
                batch.len += 1;
                if batch.len == BATCH {
                    flush_linear(&mut batch, base, stride, bpp, dst_row);
                }
            }
            inside
        };
        if !lanes {
            flush_linear(&mut batch, base, stride, bpp, dst_row);
            let sample =
                super::remap_sampling::sample_linear(rows, width, height, bpp, border, point)?;
            dst_row[dx * bpp..(dx + 1) * bpp].copy_from_slice(&sample[..bpp]);
        }
    }
    flush_linear(&mut batch, base, stride, bpp, dst_row);
    Ok(true)
}

/// `linear_row`'s batch: per pixel the offset of its top-left sample and the
/// two fractions.
struct LinearBatch {
    offsets: [u32; BATCH],
    wx: [f32; BATCH],
    wy: [f32; BATCH],
    first: usize,
    len: usize,
}

fn flush_linear(
    batch: &mut LinearBatch,
    base: *const u8,
    stride: usize,
    bpp: usize,
    dst_row: &mut [u8],
) {
    let n = batch.len;
    if n == 0 {
        return;
    }
    let out = &mut dst_row[batch.first * bpp..(batch.first + n) * bpp];
    for c in 0..bpp {
        // SAFETY: V is present (`linear_row`); each lane's four samples lie
        // inside the source plane (the inside test against `width`, `height`
        // and the checked stride), the arrays hold `BATCH >= n` lanes, and
        // the strided store writes byte `c` of the `n` pixels in `out`.
        unsafe {
            linear_loop(
                base,
                [
                    batch.offsets.as_ptr(),
                    batch.wx.as_ptr().cast(),
                    batch.wy.as_ptr().cast(),
                ],
                (n, c, bpp, stride),
                out.as_mut_ptr().add(c),
            )
        };
    }
    batch.len = 0;
}

// `sample_linear` per lane: the two `mul_add` rows, then the `mul_add` between
// them, with the scalar operand order, and `round` (half away from zero).
#[inline(never)]
unsafe fn linear_loop(
    base: *const u8,
    [offsets, wx, wy]: [*const u32; 3],
    (n, c, bpp, stride): (usize, usize, usize, usize),
    out: *mut u8,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e32, m2, ta, ma",
        "vle32.v v8, ({off})",
        "vadd.vx v8, v8, {c}",
        "vle32.v v10, ({wx})",
        "vle32.v v12, ({wy})",
        "vfrsub.vf v14, v10, {one}",
        "vfrsub.vf v30, v12, {one}",
        "vadd.vx v16, v8, {bpp}",
        "vadd.vx v18, v8, {stride}",
        "vadd.vx v20, v16, {stride}",
        "vsetvli zero, {vl}, e8, mf2, ta, ma",
        "vluxei32.v v1, ({base}), v8",
        "vluxei32.v v2, ({base}), v16",
        "vluxei32.v v3, ({base}), v18",
        "vluxei32.v v4, ({base}), v20",
        "vsetvli zero, {vl}, e32, m2, ta, ma",
        "vzext.vf4 v16, v1",
        "vzext.vf4 v18, v2",
        "vzext.vf4 v20, v3",
        "vzext.vf4 v22, v4",
        "vfcvt.f.xu.v v16, v16",
        "vfcvt.f.xu.v v18, v18",
        "vfcvt.f.xu.v v20, v20",
        "vfcvt.f.xu.v v22, v22",
        // top v24 = p00 (1 - wx) + (p10 wx), fused; bottom v26 likewise.
        "vfmul.vv v24, v18, v10",
        "vfmacc.vv v24, v16, v14",
        "vfmul.vv v26, v22, v10",
        "vfmacc.vv v26, v20, v14",
        // v28 = top (1 - wy) + (bottom wy), fused.
        "vfmul.vv v28, v26, v12",
        "vfmacc.vv v28, v24, v30",
        "fsrmi {frm}, 4",
        "vfcvt.x.f.v v28, v28",
        "fsrm {frm}",
        "vmax.vx v28, v28, zero",
        "vmin.vx v28, v28, {c255}",
        "vsetvli zero, {vl}, e16, m1, ta, ma",
        "vnsrl.wi v1, v28, 0",
        "vsetvli zero, {vl}, e8, mf2, ta, ma",
        "vnsrl.wi v1, v1, 0",
        "vsse8.v v1, ({out}), {bpp}",
        "slli {t}, {vl}, 2",
        "add {off}, {off}, {t}",
        "add {wx}, {wx}, {t}",
        "add {wy}, {wy}, {t}",
        "mul {t}, {vl}, {bpp}",
        "add {out}, {out}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        frm = out(reg) _,
        n = inout(reg) n => _,
        off = inout(reg) offsets => _,
        wx = inout(reg) wx => _,
        wy = inout(reg) wy => _,
        out = inout(reg) out => _,
        base = in(reg) base,
        c = in(reg) c,
        bpp = in(reg) bpp,
        stride = in(reg) stride,
        c255 = in(reg) 255usize,
        one = in(freg) 1.0f32,
        options(nostack),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use eidos_core::FrameLeaseCompat as _;
    use std::vec::Vec;

    /// The lane says whether V is present (`RVV_EXPECT_V`).
    #[test]
    fn lane_v_state_is_the_expected_one() {
        let Ok(expect) = std::env::var("RVV_EXPECT_V") else {
            return;
        };
        assert_eq!(eidos_frame::rvv::available(), expect == "1");
    }

    /// The scalar `copy_translated_clamp_row` walk (the shared one
    /// dispatches here in an rvv build).
    fn scalar(src: &[u8], dst: &mut [u8], src_width: usize, dst_width: usize, bpp: usize, tx: i32) {
        let first = &src[..bpp];
        let last = &src[(src_width - 1) * bpp..src_width * bpp];
        let mut dx = 0usize;
        while dx < dst_width && (dx as i64 + tx as i64) < 0 {
            dst[dx * bpp..(dx + 1) * bpp].copy_from_slice(first);
            dx += 1;
        }
        while dx < dst_width && (dx as i64 + tx as i64) < src_width as i64 {
            let sx = (dx as i64 + tx as i64) as usize;
            dst[dx * bpp..(dx + 1) * bpp].copy_from_slice(&src[sx * bpp..(sx + 1) * bpp]);
            dx += 1;
        }
        while dx < dst_width {
            dst[dx * bpp..(dx + 1) * bpp].copy_from_slice(last);
            dx += 1;
        }
    }

    #[test]
    fn rvv_kernel_rows_match_scalar() {
        use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};
        crate::accel::conform_all(
            &[
                ("eidos.geometry.remap_cubic", daedalus_accel::Backend::Rvv),
                (
                    "eidos.geometry.remap_lanczos3",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.geometry.warp_affine_cubic",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.geometry.warp_affine_lanczos3",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.geometry.warp_perspective_cubic",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.geometry.warp_perspective_lanczos3",
                    daedalus_accel::Backend::Rvv,
                ),
            ],
            || {
                if !eidos_frame::rvv::available() {
                    return;
                }
                let (w, h) = (37usize, 29usize);
                for (format, bpp) in [
                    (FixtureFormat::Grey, 1usize),
                    (FixtureFormat::Bgr3, 3),
                    (FixtureFormat::Rgba, 4),
                ] {
                    let src = FrameFixture::new(FixtureSize {
                        width: w as u32,
                        height: h as u32,
                    })
                    .format(format)
                    .stride_padding(5)
                    .deterministic_noise(17 + bpp as u32, 0, 255)
                    .build()
                    .expect("src");
                    let rows = src.visible_rows(0).expect("rows");
                    for kernel in [SeparableKernel::Cubic, SeparableKernel::Lanczos3] {
                        for border in [BorderMode::Clamp, BorderMode::Constant(40)] {
                            // Mostly inside, some across the edges, a NaN (an error
                            // under Clamp, the constant otherwise), and runs past
                            // one batch.
                            let nan = matches!(border, BorderMode::Constant(_));
                            let map = |dx: usize, dy: usize| {
                                if nan && dx == 33 && dy == 1 {
                                    return PointF {
                                        x: f32::NAN,
                                        y: 3.0,
                                    };
                                }
                                let (x, y) = (dx as f32, dy as f32);
                                PointF {
                                    x: 0.37 * x + 0.21 * y - 1.7 + (dx % 7) as f32 * 0.093,
                                    y: 0.11 * x + 0.17 * y + 0.4 - (dy % 3) as f32 * 1.3,
                                }
                            };
                            for (dy, n) in [
                                (0usize, 0usize),
                                (1, 70),
                                (2, 129),
                                (5, 1),
                                (9, 67),
                                (17, 200),
                            ] {
                                let mut want = std::vec![0x5au8; n * bpp + 2];
                                for dx in 0..n {
                                    let sample = sample_kernel(
                                        &rows,
                                        w,
                                        h,
                                        bpp,
                                        border,
                                        map(dx, dy),
                                        kernel,
                                    )
                                    .expect("sample");
                                    want[dx * bpp..(dx + 1) * bpp].copy_from_slice(&sample[..bpp]);
                                }
                                let mut got = std::vec![0x5au8; n * bpp + 2];
                                assert!(
                                    kernel_row(
                                        &rows,
                                        (w, h, bpp),
                                        border,
                                        &map,
                                        (dy, 0, n),
                                        kernel,
                                        &mut got
                                    )
                                    .expect("row")
                                );
                                assert_eq!(
                                    got, want,
                                    "{kernel:?} {border:?} bpp {bpp} dy {dy} n {n}"
                                );
                            }
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn rvv_copy_rows_match_scalar() {
        crate::accel::conform_all(
            &[
                (
                    "eidos.geometry.warp_affine_identity_copy",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.geometry.warp_affine_translation_nearest",
                    daedalus_accel::Backend::Rvv,
                ),
                (
                    "eidos.geometry.remap_prepared_translation_nearest",
                    daedalus_accel::Backend::Rvv,
                ),
            ],
            || {
                if !eidos_frame::rvv::available() {
                    return;
                }
                for n in (0..=70).chain([95, 127, 128, 129, 257, 1283]) {
                    let src: Vec<u8> = (0..n).map(|i| (i * 37 + i / 7) as u8).collect();
                    let mut got = std::vec![3u8; n];
                    assert!(copy(&src, &mut got));
                    assert_eq!(got, src, "copy n {n}");
                }
                for bpp in 1..=4usize {
                    for src_width in (1..=70).chain([129, 257]) {
                        let src: Vec<u8> =
                            (0..src_width * bpp).map(|i| (i * 29 + 5) as u8).collect();
                        for dst_width in [1usize, 2, 17, 64, 65, 70, 300] {
                            for tx in [-400i32, -71, -3, -1, 0, 1, 2, 9, 63, 300] {
                                let mut want = std::vec![0xa5u8; dst_width * bpp + 3];
                                let mut got = want.clone();
                                scalar(&src, &mut want, src_width, dst_width, bpp, tx);
                                assert!(translated_clamp_row(
                                    &src, &mut got, src_width, dst_width, bpp, tx
                                ));
                                assert_eq!(
                                    got, want,
                                    "bpp {bpp} src {src_width} dst {dst_width} tx {tx}"
                                );
                            }
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn rvv_linear_rows_match_scalar() {
        use eidos_test_fixtures::{FixtureFormat, FixtureSize, FrameFixture};
        crate::accel::conform("eidos.geometry.remap", daedalus_accel::Backend::Rvv, || {
            if !eidos_frame::rvv::available() {
                return;
            }
            let (w, h) = (37usize, 29usize);
            for (format, bpp) in [
                (FixtureFormat::Grey, 1usize),
                (FixtureFormat::Bgr3, 3),
                (FixtureFormat::Rgba, 4),
            ] {
                let src = FrameFixture::new(FixtureSize {
                    width: w as u32,
                    height: h as u32,
                })
                .format(format)
                .stride_padding(5)
                .deterministic_noise(23 + bpp as u32, 0, 255)
                .build()
                .expect("src");
                let rows = src.visible_rows(0).expect("rows");
                for border in [
                    BorderMode::Constant(40),
                    BorderMode::Transparent,
                    BorderMode::Clamp,
                    BorderMode::Mirror,
                    BorderMode::Repeat,
                    BorderMode::Reflect101,
                ] {
                    let nan = matches!(border, BorderMode::Constant(_) | BorderMode::Transparent);
                    let map = |dx: usize, dy: usize| {
                        if nan && dx == 33 && dy == 1 {
                            return PointF {
                                x: f32::NAN,
                                y: 3.0,
                            };
                        }
                        let (x, y) = (dx as f32, dy as f32);
                        PointF {
                            x: 0.37 * x + 0.21 * y - 1.7 + (dx % 7) as f32 * 0.093,
                            y: 0.11 * x + 0.17 * y + 0.4 - (dy % 3) as f32 * 1.3,
                        }
                    };
                    for (dy, n) in
                        (0..=70)
                            .map(|n| (n % 6, n))
                            .chain([(2usize, 95usize), (1, 129), (9, 257)])
                    {
                        let mut want = std::vec![0x5au8; n * bpp + 2];
                        for dx in 0..n {
                            let sample = crate::warp::remap_sampling::sample_linear(
                                &rows,
                                w,
                                h,
                                bpp,
                                border,
                                map(dx, dy),
                            )
                            .expect("sample");
                            want[dx * bpp..(dx + 1) * bpp].copy_from_slice(&sample[..bpp]);
                        }
                        let mut got = std::vec![0x5au8; n * bpp + 2];
                        assert!(
                            linear_row(&rows, (w, h, bpp), border, &map, (dy, 0, n), &mut got)
                                .expect("row")
                        );
                        assert_eq!(got, want, "{border:?} bpp {bpp} dy {dy} n {n}");
                    }
                }
            }
        });
    }
}
