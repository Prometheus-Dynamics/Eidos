#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! RVV 1.0 kernels for the shared rows: the native-luma threshold, the byte
//! fill, the truncating 2x2 downscale, the native sum of absolute
//! differences, the packed-pixel luma difference (raw and as a mask), and the
//! saturating heat rows (a constant fade, and the masked add-else-subtract
//! trail). The scalar references are in `fallback/` beside the x86 and
//! NEON routes.
//!
//! Each kernel is one inline asm block inside `.option arch, +v`, strip-mined
//! with `vsetvli`, so nothing depends on VLEN; each sits in an
//! `#[inline(never)]` function, where every vector register is the caller's
//! to lose. A kernel returns `false` (or `None`, or `0` bytes done) without V,
//! and the scalar loop runs. Written, untested on board.

use super::{LUMA_REC601_B, LUMA_REC601_G, LUMA_REC601_R, LumaDifferenceMode};
use crate::PackedChannels;
use crate::rvv::available;
use core::arch::asm;

/// `dst[x] = 0xFF` where `src[x] >= level`, else `0`, over the common
/// length. `level` 0 is the caller's (every byte passes).
pub(super) fn threshold_luma_native_row(level: u8, src: &[u8], dst: &mut [u8]) -> bool {
    let n = src.len().min(dst.len());
    if !available() {
        return false;
    }
    if n != 0 {
        unsafe { threshold_ge_loop(src.as_ptr(), dst.as_mut_ptr(), n, level) };
    }
    true
}

/// Fills the first `width.min(row.len())` bytes with `value`; returns how
/// many it wrote (0 without V).
pub(super) fn fill_u8_row(width: usize, row: &mut [u8], value: u8) -> usize {
    let n = width.min(row.len());
    if n == 0 || !available() {
        return 0;
    }
    unsafe { fill_loop(row.as_mut_ptr(), n, value) };
    n
}

/// `dst[x] = (row0[2x] + row0[2x + 1] + row1[2x] + row1[2x + 1]) >> 2`
/// over the common output length (the scalar rule: truncated).
pub(super) fn downscale_2x2_u8_row(row0: &[u8], row1: &[u8], dst: &mut [u8]) -> bool {
    let n = dst.len().min(row0.len() / 2).min(row1.len() / 2);
    if !available() {
        return false;
    }
    if n != 0 {
        unsafe { downscale_2x2_loop(row0.as_ptr(), row1.as_ptr(), dst.as_mut_ptr(), n) };
    }
    true
}

/// `sum |current[x] - prev[x]|` over the common length; `None` without V.
pub(super) fn sum_abs_diff_native_row(prev: &[u8], current: &[u8]) -> Option<u64> {
    let n = prev.len().min(current.len());
    if !available() {
        return None;
    }
    if n == 0 {
        return Some(0);
    }
    Some(unsafe { sum_abs_diff_loop(prev.as_ptr(), current.as_ptr(), n) })
}

/// The packed layout's bytes per pixel and the weights of its first three
/// bytes (Rec.601 `77r + 150g + 29b`, in the layout's byte order).
fn luma_layout(channels: PackedChannels) -> (usize, [usize; 3]) {
    let (r, g, b) = (
        usize::from(LUMA_REC601_R),
        usize::from(LUMA_REC601_G),
        usize::from(LUMA_REC601_B),
    );
    let weights = match channels {
        PackedChannels::Rgb | PackedChannels::Rgba => [r, g, b],
        PackedChannels::Bgr | PackedChannels::Bgra => [b, g, r],
    };
    (channels.bytes_per_pixel(), weights)
}

/// `dst[x] = |luma(current[x]) - luma(prev[x])|` with the truncated luma
/// `(77r + 150g + 29b) >> 8`, both rows in `channels`, for the first `width`
/// pixels (the caller's clamped length).
pub(super) fn abs_diff_packed_luma_row(
    channels: PackedChannels,
    width: usize,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) -> bool {
    if !available() {
        return false;
    }
    let (bpp, weights) = luma_layout(channels);
    assert!(prev.len() / bpp >= width && current.len() / bpp >= width && dst.len() >= width);
    if width != 0 {
        unsafe {
            luma_difference_loop(
                [prev.as_ptr(), current.as_ptr()],
                [bpp, bpp],
                [weights, weights],
                MODE_ABSOLUTE,
                0,
                dst.as_mut_ptr(),
                width,
            )
        };
    }
    true
}

/// [`super::packed_luma_difference_mask_row`]: `0xFF` where the luma
/// difference (absolute, current brighter or current darker, saturating)
/// exceeds `threshold`, else `0`, over `width.min(..)` pixels of two packed
/// rows of any layouts.
#[allow(clippy::too_many_arguments)]
pub(super) fn packed_luma_difference_mask_row(
    prev_channels: PackedChannels,
    current_channels: PackedChannels,
    width: usize,
    mode: LumaDifferenceMode,
    threshold: u8,
    prev: &[u8],
    current: &[u8],
    dst: &mut [u8],
) -> bool {
    if !available() {
        return false;
    }
    let (prev_bpp, prev_weights) = luma_layout(prev_channels);
    let (current_bpp, current_weights) = luma_layout(current_channels);
    let len = width
        .min(dst.len())
        .min(prev.len() / prev_bpp)
        .min(current.len() / current_bpp);
    if threshold == u8::MAX {
        dst[..len].fill(0);
        return true;
    }
    let mode = match mode {
        LumaDifferenceMode::Absolute => MODE_ABSOLUTE,
        LumaDifferenceMode::CurrentBrighter => MODE_BRIGHTER,
        LumaDifferenceMode::CurrentDarker => MODE_DARKER,
    };
    if len != 0 {
        unsafe {
            luma_difference_loop(
                [prev.as_ptr(), current.as_ptr()],
                [prev_bpp, current_bpp],
                [prev_weights, current_weights],
                mode,
                usize::from(threshold) + 1,
                dst.as_mut_ptr(),
                len,
            )
        };
    }
    true
}

const MODE_ABSOLUTE: usize = 0;
const MODE_BRIGHTER: usize = 1;
const MODE_DARKER: usize = 2;

/// Each row's first three bytes per pixel load as a strided segment triple
/// at e8/m1 (stride = bytes per pixel), weigh into a 16-bit sum at e16/m2
/// (at most 256 * 255) and narrow by 8 into the luma. `mode` picks the
/// difference; `level` 0 stores it, otherwise the mask `diff >= level`.
#[inline(never)]
unsafe fn luma_difference_loop(
    [prev, current]: [*const u8; 2],
    [prev_stride, current_stride]: [usize; 2],
    [[p0, p1, p2], [c0, c1, c2]]: [[usize; 3]; 2],
    mode: usize,
    level: usize,
    dst: *mut u8,
    n: usize,
) {
    // The green weight is the same in every layout.
    debug_assert!(p1 == c1);
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m1, ta, ma",
        "vlsseg3e8.v v8, ({p}), {ps}",
        "vlsseg3e8.v v16, ({c}), {cs}",
        "vwmulu.vx v12, v8, {p0}",
        "vwmaccu.vx v12, {g}, v9",
        "vwmaccu.vx v12, {p2}, v10",
        "vwmulu.vx v20, v16, {c0}",
        "vwmaccu.vx v20, {g}, v17",
        "vwmaccu.vx v20, {c2}, v18",
        "vnsrl.wi v24, v12, 8",
        "vnsrl.wi v25, v20, 8",
        "li {t}, 1",
        "beq {mode}, {t}, 4f",
        "li {t}, 2",
        "beq {mode}, {t}, 5f",
        "vmaxu.vv v26, v24, v25",
        "vminu.vv v27, v24, v25",
        "vsub.vv v26, v26, v27",
        "j 6f",
        "4:",
        "vssubu.vv v26, v25, v24",
        "j 6f",
        "5:",
        "vssubu.vv v26, v24, v25",
        "6:",
        "beqz {level}, 7f",
        "vmsgeu.vx v0, v26, {level}",
        "vmv.v.i v26, 0",
        "vmerge.vim v26, v26, -1, v0",
        "7:",
        "vse8.v v26, ({dst})",
        "mul {t}, {vl}, {ps}",
        "add {p}, {p}, {t}",
        "mul {t}, {vl}, {cs}",
        "add {c}, {c}, {t}",
        "add {dst}, {dst}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        p = inout(reg) prev => _,
        c = inout(reg) current => _,
        dst = inout(reg) dst => _,
        ps = in(reg) prev_stride,
        cs = in(reg) current_stride,
        p0 = in(reg) p0,
        p2 = in(reg) p2,
        c0 = in(reg) c0,
        c2 = in(reg) c2,
        g = in(reg) p1,
        mode = in(reg) mode,
        level = in(reg) level,
        options(nostack),
    );
    let _ = c1;
}

/// `row[x] = row[x].saturating_sub(value)`; false without V.
pub(super) fn saturating_sub_constant_u8_row(row: &mut [u8], value: u8) -> bool {
    if !available() {
        return false;
    }
    if !row.is_empty() {
        unsafe { sub_constant_loop(row.as_mut_ptr(), row.len(), value) };
    }
    true
}

/// `row[x]` saturating plus `add_value` where `mask[x] != 0`, else
/// saturating minus `sub_value`, over the common length; false without V.
pub(super) fn masked_saturating_add_else_sub_u8_row(
    mask: &[u8],
    row: &mut [u8],
    add_value: u8,
    sub_value: u8,
) -> bool {
    let n = mask.len().min(row.len());
    if !available() {
        return false;
    }
    if n != 0 {
        unsafe {
            masked_add_else_sub_loop(mask.as_ptr(), row.as_mut_ptr(), n, add_value, sub_value)
        };
    }
    true
}

#[inline(never)]
unsafe fn sub_constant_loop(row: *mut u8, n: usize, value: u8) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m8, ta, ma",
        "vle8.v v8, ({row})",
        "vssubu.vx v8, v8, {value}",
        "vse8.v v8, ({row})",
        "add {row}, {row}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        n = inout(reg) n => _,
        row = inout(reg) row => _,
        value = in(reg) usize::from(value),
        options(nostack),
    );
}

/// The subtraction runs on every lane, then the addition overwrites the
/// masked lanes (`mu`: the others keep the difference).
#[inline(never)]
unsafe fn masked_add_else_sub_loop(mask: *const u8, row: *mut u8, n: usize, add: u8, sub: u8) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m8, ta, mu",
        "vle8.v v8, ({mask})",
        "vle8.v v16, ({row})",
        "vmsne.vi v0, v8, 0",
        "vssubu.vx v24, v16, {sub}",
        "vsaddu.vx v24, v16, {add}, v0.t",
        "vse8.v v24, ({row})",
        "add {mask}, {mask}, {vl}",
        "add {row}, {row}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        n = inout(reg) n => _,
        mask = inout(reg) mask => _,
        row = inout(reg) row => _,
        add = in(reg) usize::from(add),
        sub = in(reg) usize::from(sub),
        options(nostack),
    );
}

#[inline(never)]
unsafe fn threshold_ge_loop(src: *const u8, dst: *mut u8, n: usize, level: u8) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m8, ta, ma",
        "vle8.v v8, ({src})",
        "vmsgeu.vx v0, v8, {level}",
        "vmv.v.i v16, 0",
        "vmerge.vim v16, v16, -1, v0",
        "vse8.v v16, ({dst})",
        "add {src}, {src}, {vl}",
        "add {dst}, {dst}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        dst = inout(reg) dst => _,
        level = in(reg) usize::from(level),
        options(nostack),
    );
}

#[inline(never)]
unsafe fn fill_loop(dst: *mut u8, n: usize, value: u8) {
    asm!(
        ".option push",
        ".option arch, +v",
        "vsetvli {vl}, {n}, e8, m8, ta, ma",
        "vmv.v.x v8, {value}",
        "2:",
        "vsetvli {vl}, {n}, e8, m8, ta, ma",
        "vse8.v v8, ({dst})",
        "add {dst}, {dst}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        n = inout(reg) n => _,
        dst = inout(reg) dst => _,
        value = in(reg) usize::from(value),
        options(nostack),
    );
}

/// The two rows' even and odd bytes load as segment pairs at e8/m1; their
/// widened sums add at e16/m2 (the same `vl`: VLMAX(e8, m1) equals
/// VLMAX(e16, m2) at every VLEN), and a narrowing shift by 2 stores them.
#[inline(never)]
unsafe fn downscale_2x2_loop(row0: *const u8, row1: *const u8, dst: *mut u8, n: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m1, ta, ma",
        "vlseg2e8.v v8, ({r0})",
        "vlseg2e8.v v10, ({r1})",
        "vwaddu.vv v12, v8, v9",
        "vwaddu.vv v14, v10, v11",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vadd.vv v12, v12, v14",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vnsrl.wi v16, v12, 2",
        "vse8.v v16, ({dst})",
        "slli {t}, {vl}, 1",
        "add {r0}, {r0}, {t}",
        "add {r1}, {r1}, {t}",
        "add {dst}, {dst}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        r0 = inout(reg) row0 => _,
        r1 = inout(reg) row1 => _,
        dst = inout(reg) dst => _,
        options(nostack),
    );
}

/// Strips of at most 128 bytes, so one widening reduction into a 16-bit sum
/// cannot overflow (128 * 255 < 2^16) at any VLEN; each strip's sum is added
/// into a 64-bit scalar.
#[inline(never)]
unsafe fn sum_abs_diff_loop(prev: *const u8, current: *const u8, n: usize) -> u64 {
    let sum: u64;
    asm!(
        ".option push",
        ".option arch, +v",
        "li {sum}, 0",
        "2:",
        "mv {avl}, {n}",
        "li {t}, 128",
        "bleu {avl}, {t}, 3f",
        "mv {avl}, {t}",
        "3:",
        "vsetvli {vl}, {avl}, e8, m8, ta, ma",
        "vle8.v v8, ({a})",
        "vle8.v v16, ({b})",
        "vmaxu.vv v24, v8, v16",
        "vminu.vv v8, v8, v16",
        "vsub.vv v24, v24, v8",
        "vsetvli zero, {one}, e16, m1, ta, ma",
        "vmv.s.x v16, zero",
        "vsetvli zero, {vl}, e8, m8, ta, ma",
        "vwredsumu.vs v16, v24, v16",
        "vsetvli zero, {one}, e16, m1, ta, ma",
        "vmv.x.s {t}, v16",
        "slli {t}, {t}, 48",
        "srli {t}, {t}, 48",
        "add {sum}, {sum}, {t}",
        "add {a}, {a}, {vl}",
        "add {b}, {b}, {vl}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        sum = out(reg) sum,
        t = out(reg) _,
        avl = out(reg) _,
        vl = out(reg) _,
        one = in(reg) 1usize,
        n = inout(reg) n => _,
        a = inout(reg) prev => _,
        b = inout(reg) current => _,
        options(nostack),
    );
    sum
}

/// Four-channel source-over, `dst = (src * a + dst * (255 - a) + 127) / 255`
/// per colour channel with the source alpha, and alpha 255; false without V.
pub(super) fn source_over_packed4_row(width: usize, src: &[u8], dst: &mut [u8]) -> bool {
    packed4_row(width, src, dst, 0)
}

/// Four-channel additive overlay, `dst = dst.saturating_add((src * a + 127) / 255)`
/// per colour channel with the source alpha, and alpha 255; false without V.
pub(super) fn additive_packed4_row(width: usize, src: &[u8], dst: &mut [u8]) -> bool {
    packed4_row(width, src, dst, 1)
}

fn packed4_row(width: usize, src: &[u8], dst: &mut [u8], additive: usize) -> bool {
    if !available() {
        return false;
    }
    let n = width.min(src.len() / 4).min(dst.len() / 4);
    if n != 0 {
        unsafe { packed4_loop(src.as_ptr(), dst.as_mut_ptr(), n, additive) };
    }
    true
}

/// One strip of pixels per pass: the four channels deinterleave into
/// v4-v7 (source) and v8-v11 (destination). The u16 products are divided by
/// 255 as `(x + (x >> 8) + 1) >> 8`, exact for every `x <= 255 * 255 + 127`.
#[inline(never)]
unsafe fn packed4_loop(src: *const u8, dst: *mut u8, n: usize, additive: usize) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m1, ta, ma",
        "vlseg4e8.v v4, ({src})",
        "vlseg4e8.v v8, ({dst})",
        "vrsub.vx v12, v7, {c255}",
        "bnez {additive}, 3f",
        // Source-over, channel by channel.
        "vwmulu.vv v16, v4, v7",
        "vwmaccu.vv v16, v12, v8",
        "vwmulu.vv v20, v5, v7",
        "vwmaccu.vv v20, v12, v9",
        "vwmulu.vv v24, v6, v7",
        "vwmaccu.vv v24, v12, v10",
        "j 4f",
        "3:",
        "vwmulu.vv v16, v4, v7",
        "vwmulu.vv v20, v5, v7",
        "vwmulu.vv v24, v6, v7",
        "4:",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vadd.vx v16, v16, {c127}",
        "vadd.vx v20, v20, {c127}",
        "vadd.vx v24, v24, {c127}",
        "vsrl.vi v18, v16, 8",
        "vsrl.vi v22, v20, 8",
        "vsrl.vi v26, v24, 8",
        "vadd.vv v16, v16, v18",
        "vadd.vv v20, v20, v22",
        "vadd.vv v24, v24, v26",
        "vadd.vi v16, v16, 1",
        "vadd.vi v20, v20, 1",
        "vadd.vi v24, v24, 1",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vnsrl.wi v12, v16, 8",
        "vnsrl.wi v13, v20, 8",
        "vnsrl.wi v14, v24, 8",
        "vmv.v.x v11, {c255}",
        "bnez {additive}, 5f",
        "vmv.v.v v8, v12",
        "vmv.v.v v9, v13",
        "vmv.v.v v10, v14",
        "j 6f",
        "5:",
        "vsaddu.vv v8, v8, v12",
        "vsaddu.vv v9, v9, v13",
        "vsaddu.vv v10, v10, v14",
        "6:",
        "vsseg4e8.v v8, ({dst})",
        "slli {step}, {vl}, 2",
        "add {src}, {src}, {step}",
        "add {dst}, {dst}, {step}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        step = out(reg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        dst = inout(reg) dst => _,
        additive = in(reg) additive,
        c255 = in(reg) 255usize,
        c127 = in(reg) 127usize,
        options(nostack),
    );
}

/// The layout-converting replace overlay (`replace_overlay_row`): each pixel's
/// red, green and blue moved to the destination layout, and alpha copied or,
/// from a three-byte source, set to 255. False without V, or for a pair of
/// layouts this does not convert (a same-layout copy is the caller's).
pub(super) fn replace_packed_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> bool {
    if !available() || src_channels == dst_channels {
        return false;
    }
    let (sbpp, dbpp) = (
        src_channels.bytes_per_pixel(),
        dst_channels.bytes_per_pixel(),
    );
    let red_first = |c| matches!(c, PackedChannels::Rgb | PackedChannels::Rgba);
    let swap = red_first(src_channels) != red_first(dst_channels);
    let n = width.min(src.len() / sbpp).min(dst.len() / dbpp);
    if n != 0 {
        // SAFETY: V is present; `n` pixels of each layout lie inside the rows.
        unsafe {
            replace_loop(
                src.as_ptr(),
                dst.as_mut_ptr(),
                n,
                usize::from(sbpp == 4),
                usize::from(dbpp == 4),
                usize::from(swap),
            )
        };
    }
    true
}

/// One strip of pixels per pass: the source channels deinterleave into
/// v8-v11 (v11 = 255 from a three-byte source), red and blue swap through v12
/// when the orders differ, and the destination interleaves from v8.
#[inline(never)]
unsafe fn replace_loop(
    src: *const u8,
    dst: *mut u8,
    n: usize,
    src4: usize,
    dst4: usize,
    swap: usize,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m1, ta, ma",
        "bnez {src4}, 3f",
        "vlseg3e8.v v8, ({src})",
        "vmv.v.x v11, {c255}",
        "mul {step}, {vl}, {three}",
        "j 4f",
        "3:",
        "vlseg4e8.v v8, ({src})",
        "slli {step}, {vl}, 2",
        "4:",
        "add {src}, {src}, {step}",
        "beqz {swap}, 5f",
        "vmv1r.v v12, v8",
        "vmv1r.v v8, v10",
        "vmv1r.v v10, v12",
        "5:",
        "bnez {dst4}, 6f",
        "vsseg3e8.v v8, ({dst})",
        "mul {step}, {vl}, {three}",
        "j 7f",
        "6:",
        "vsseg4e8.v v8, ({dst})",
        "slli {step}, {vl}, 2",
        "7:",
        "add {dst}, {dst}, {step}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        step = out(reg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        dst = inout(reg) dst => _,
        src4 = in(reg) src4,
        dst4 = in(reg) dst4,
        swap = in(reg) swap,
        three = in(reg) 3usize,
        c255 = in(reg) 255usize,
        options(nostack),
    );
}

/// One stroke's colour rule over the `n` pixels of `pixels` (`bpp` of 1, 3 or
/// 4 bytes each), for the draw crate's run writer. `mode` 0 sets each channel
/// to `k`; 2 adds `k` with saturation; any other value blends
/// `(d * inv + k) / 255`, the division exact for `d * inv + k <= 255 * 255 +
/// 127`. Alpha (the fourth byte) becomes `alpha`. Returns false, with nothing
/// written, without V.
pub fn paint_run(
    pixels: &mut [u8],
    n: usize,
    bpp: usize,
    mode: usize,
    k: [usize; 3],
    inv: usize,
    alpha: usize,
) -> bool {
    assert!(matches!(bpp, 1 | 3 | 4), "one, three or four bytes a pixel");
    assert!(pixels.len() / bpp >= n, "run inside the row");
    if !crate::rvv::available() {
        return false;
    }
    if n != 0 {
        // SAFETY: V is present; `n` pixels of `bpp` bytes lie inside `pixels`.
        unsafe { paint_loop(pixels.as_mut_ptr(), n, bpp, mode, k, inv, alpha) };
    }
    true
}

#[inline(never)]
unsafe fn paint_loop(
    p: *mut u8,
    n: usize,
    bpp: usize,
    mode: usize,
    k: [usize; 3],
    inv: usize,
    alpha: usize,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m1, ta, ma",
        "li {t}, 3",
        "bltu {bpp}, {t}, 3f",
        "beq {bpp}, {t}, 4f",
        "vlseg4e8.v v8, ({p})",
        "j 5f",
        "3:",
        "vle8.v v8, ({p})",
        "j 5f",
        "4:",
        "vlseg3e8.v v8, ({p})",
        "5:",
        "beqz {mode}, 6f",
        "li {t}, 2",
        "beq {mode}, {t}, 7f",
        // Blend: div255(d * inv + k) per channel.
        "vwmulu.vx v12, v8, {inv}",
        "vwmulu.vx v14, v9, {inv}",
        "vwmulu.vx v16, v10, {inv}",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vadd.vx v12, v12, {k0}",
        "vadd.vx v14, v14, {k1}",
        "vadd.vx v16, v16, {k2}",
        "vsrl.vi v18, v12, 8",
        "vadd.vv v12, v12, v18",
        "vsrl.vi v18, v14, 8",
        "vadd.vv v14, v14, v18",
        "vsrl.vi v18, v16, 8",
        "vadd.vv v16, v16, v18",
        "vadd.vi v12, v12, 1",
        "vadd.vi v14, v14, 1",
        "vadd.vi v16, v16, 1",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vnsrl.wi v8, v12, 8",
        "vnsrl.wi v9, v14, 8",
        "vnsrl.wi v10, v16, 8",
        "j 8f",
        "6:",
        "vmv.v.x v8, {k0}",
        "vmv.v.x v9, {k1}",
        "vmv.v.x v10, {k2}",
        "j 8f",
        "7:",
        "vsaddu.vx v8, v8, {k0}",
        "vsaddu.vx v9, v9, {k1}",
        "vsaddu.vx v10, v10, {k2}",
        "8:",
        "vmv.v.x v11, {alpha}",
        "li {t}, 3",
        "bltu {bpp}, {t}, 9f",
        "beq {bpp}, {t}, 10f",
        "vsseg4e8.v v8, ({p})",
        "j 11f",
        "9:",
        "vse8.v v8, ({p})",
        "j 11f",
        "10:",
        "vsseg3e8.v v8, ({p})",
        "11:",
        "mul {t}, {vl}, {bpp}",
        "add {p}, {p}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        p = inout(reg) p => _,
        bpp = in(reg) bpp,
        mode = in(reg) mode,
        k0 = in(reg) k[0],
        k1 = in(reg) k[1],
        k2 = in(reg) k[2],
        inv = in(reg) inv,
        alpha = in(reg) alpha,
        options(nostack),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lengths around the strip sizes at VLEN 128 to 512 (m1 to m8): one
    /// byte, short tails, and sizes that are not multiples of 16 to 512.
    const LENGTHS: [usize; 18] = [
        0, 1, 2, 3, 7, 15, 16, 17, 31, 33, 63, 64, 65, 127, 129, 257, 1000, 1283,
    ];

    fn bytes(seed: u64, n: usize) -> Vec<u8> {
        let mut state = seed | 1;
        (0..n)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                state as u8
            })
            .collect()
    }

    /// The lane says whether V is present (`RVV_EXPECT_V`, set by the qemu
    /// lanes), so the kernel tests below cannot pass by skipping.
    #[test]
    fn lane_v_state_is_the_expected_one() {
        let Ok(expect) = std::env::var("RVV_EXPECT_V") else {
            return;
        };
        assert_eq!(available(), expect == "1");
    }

    #[test]
    fn rvv_threshold_rows_match_scalar() {
        crate::accel::conform(
            "eidos.frame.luma_threshold_rows",
            daedalus_accel::Backend::Rvv,
            || {
                for &n in &LENGTHS {
                    let src = bytes(0x51 + n as u64, n);
                    for level in [1u8, 2, 63, 127, 128, 200, 254, 255] {
                        let mut got = vec![17u8; n + 3];
                        let ran = threshold_luma_native_row(level, &src, &mut got[..n]);
                        assert_eq!(ran, available());
                        let mut want = vec![17u8; n + 3];
                        super::super::threshold_luma_native_row_scalar(level, &src, &mut want[..n]);
                        if ran {
                            assert_eq!(got, want, "n={n} level={level}");
                        }
                        let mut public = vec![17u8; n + 3];
                        super::super::threshold_luma_native_row_with_backend(
                            level,
                            &src,
                            &mut public[..n],
                        );
                        assert_eq!(public, want, "dispatch n={n} level={level}");
                    }
                }
            },
        );
    }

    #[test]
    fn rvv_fill_rows_match_scalar() {
        crate::accel::conform(
            "eidos.frame.packed_pixel_io_rows",
            daedalus_accel::Backend::Rvv,
            || {
                for &n in &LENGTHS {
                    for value in [0u8, 1, 0x5A, 255] {
                        for width in [n, n.saturating_sub(1), n + 5] {
                            let mut got = bytes(7 + n as u64, n);
                            let done = fill_u8_row(width, &mut got, value);
                            let want_len = width.min(n);
                            assert_eq!(done, if available() { want_len } else { 0 });
                            let mut want = bytes(7 + n as u64, n);
                            want[..done].fill(value);
                            assert_eq!(got, want, "n={n} width={width}");
                            let mut public = bytes(7 + n as u64, n);
                            super::super::fill_u8_row(width, &mut public, value);
                            let mut whole = bytes(7 + n as u64, n);
                            whole[..want_len].fill(value);
                            assert_eq!(public, whole, "dispatch n={n} width={width}");
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn rvv_downscale_rows_match_scalar() {
        crate::accel::conform(
            "eidos.frame.color_downscale_rows",
            daedalus_accel::Backend::Rvv,
            || {
                for &n in &LENGTHS {
                    // Odd source lengths leave the last byte out.
                    for extra in [0usize, 1] {
                        let row0 = bytes(0x77 + n as u64, 2 * n + extra);
                        let mut row1 = bytes(0x99 + n as u64, 2 * n + extra);
                        // All-255 blocks reach the largest sum, 1020.
                        for v in row1.iter_mut().take(8) {
                            *v = 255;
                        }
                        let mut got = vec![3u8; n + 2];
                        let ran = downscale_2x2_u8_row(&row0, &row1, &mut got[..n]);
                        assert_eq!(ran, available());
                        let mut want = vec![3u8; n + 2];
                        super::super::downscale_2x2_u8_row_scalar(&row0, &row1, &mut want[..n]);
                        if ran {
                            assert_eq!(got, want, "n={n}");
                        }
                        let mut public = vec![3u8; n + 2];
                        super::super::downscale_2x2_u8_row(&row0, &row1, &mut public[..n]);
                        assert_eq!(public, want, "dispatch n={n}");
                    }
                }
            },
        );
    }

    #[test]
    fn rvv_sum_abs_diff_rows_match_scalar() {
        crate::accel::conform(
            "eidos.frame.source_stats",
            daedalus_accel::Backend::Rvv,
            || {
                for &n in LENGTHS.iter().chain(&[4096, 70_001]) {
                    let prev = bytes(0x1234 + n as u64, n);
                    let mut current = bytes(0x4321 + n as u64, n);
                    // Long runs of the largest difference.
                    for (x, v) in current.iter_mut().enumerate() {
                        if x % 300 < 140 {
                            *v = if prev[x] < 128 { 255 } else { 0 };
                        }
                    }
                    let want = super::super::sum_abs_diff_native_row_scalar(&prev, &current);
                    let got = sum_abs_diff_native_row(&prev, &current);
                    assert_eq!(got.is_some(), available());
                    if let Some(got) = got {
                        assert_eq!(got, want, "n={n}");
                    }
                    assert_eq!(
                        super::super::sum_abs_diff_native_row(&prev, &current),
                        want,
                        "dispatch n={n}"
                    );
                }
            },
        );
    }

    const LAYOUTS: [PackedChannels; 4] = [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ];

    #[test]
    fn rvv_packed_luma_differences_match_scalar() {
        crate::accel::conform(
            "eidos.frame.luma_difference_rows",
            daedalus_accel::Backend::Rvv,
            || {
                for channels in LAYOUTS {
                    let bpp = channels.bytes_per_pixel();
                    for &n in &LENGTHS {
                        let prev = bytes(0xA1 + n as u64, n * bpp + 2);
                        let current = bytes(0xB2 + n as u64, n * bpp + 2);
                        let mut got = vec![9u8; n + 1];
                        let ran = abs_diff_packed_luma_row(channels, n, &prev, &current, &mut got);
                        assert_eq!(ran, available());
                        let mut want = vec![9u8; n + 1];
                        for x in 0..n {
                            let (r, g, b) = super::super::packed_rgb_offsets(channels);
                            let luma = |row: &[u8]| {
                                super::super::packed_luma_rgb(
                                    row[x * bpp + r],
                                    row[x * bpp + g],
                                    row[x * bpp + b],
                                )
                            };
                            want[x] = luma(&current).abs_diff(luma(&prev));
                        }
                        if ran {
                            assert_eq!(got, want, "{channels:?} n={n}");
                        }
                        let mut public = vec![9u8; n + 1];
                        super::super::abs_diff_packed_luma_row(
                            channels,
                            n,
                            &prev,
                            &current,
                            &mut public,
                        );
                        assert_eq!(public, want, "dispatch {channels:?} n={n}");
                    }
                }
            },
        );
    }

    #[test]
    fn rvv_packed_luma_difference_masks_match_scalar() {
        crate::accel::conform(
            "eidos.frame.packed_luma_alpha_rows",
            daedalus_accel::Backend::Rvv,
            || {
                for prev_channels in LAYOUTS {
                    for current_channels in LAYOUTS {
                        let (pb, cb) = (
                            prev_channels.bytes_per_pixel(),
                            current_channels.bytes_per_pixel(),
                        );
                        for &n in &[0usize, 1, 7, 16, 17, 65, 257] {
                            let prev = bytes(0xC3 + n as u64, n * pb + 1);
                            let current = bytes(0xD4 + n as u64, n * cb + 1);
                            for mode in [
                                LumaDifferenceMode::Absolute,
                                LumaDifferenceMode::CurrentBrighter,
                                LumaDifferenceMode::CurrentDarker,
                            ] {
                                for threshold in [0u8, 1, 17, 128, 254, 255] {
                                    // A width past the rows clamps to them.
                                    for width in [n, n + 3] {
                                        let mut want = vec![5u8; n + 4];
                                        let mut got = want.clone();
                                        super::super::packed_luma_difference_mask_row_scalar(
                                            prev_channels,
                                            current_channels,
                                            width,
                                            mode,
                                            threshold,
                                            &prev,
                                            &current,
                                            &mut want,
                                        );
                                        // The rule itself, beside the scalar route.
                                        let luma =
                                            |row: &[u8], channels: PackedChannels, x: usize| {
                                                let (r, g, b) =
                                                    super::super::packed_rgb_offsets(channels);
                                                let base = x * channels.bytes_per_pixel();
                                                super::super::packed_luma_rgb(
                                                    row[base + r],
                                                    row[base + g],
                                                    row[base + b],
                                                )
                                            };
                                        for x in 0..n.min(width) {
                                            let (p, c) = (
                                                luma(&prev, prev_channels, x),
                                                luma(&current, current_channels, x),
                                            );
                                            let diff = match mode {
                                                LumaDifferenceMode::Absolute => p.abs_diff(c),
                                                LumaDifferenceMode::CurrentBrighter => {
                                                    c.saturating_sub(p)
                                                }
                                                LumaDifferenceMode::CurrentDarker => {
                                                    p.saturating_sub(c)
                                                }
                                            };
                                            assert_eq!(
                                                want[x],
                                                if diff > threshold { 255 } else { 0 },
                                                "rule x={x}"
                                            );
                                        }
                                        let ran = packed_luma_difference_mask_row(
                                            prev_channels,
                                            current_channels,
                                            width,
                                            mode,
                                            threshold,
                                            &prev,
                                            &current,
                                            &mut got,
                                        );
                                        assert_eq!(ran, available());
                                        if ran {
                                            assert_eq!(
                                                got, want,
                                                "{prev_channels:?}/{current_channels:?} n={n} {mode:?} t={threshold}"
                                            );
                                        }
                                        let mut public = vec![5u8; n + 4];
                                        super::super::packed_luma_difference_mask_row(
                                            prev_channels,
                                            current_channels,
                                            width,
                                            mode,
                                            threshold,
                                            &prev,
                                            &current,
                                            &mut public,
                                        );
                                        assert_eq!(public, want, "dispatch");
                                    }
                                }
                            }
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn rvv_saturating_heat_rows_match_scalar() {
        crate::accel::conform_all(
            &[
                ("eidos.motion.heat_map_fade", daedalus_accel::Backend::Rvv),
                ("eidos.motion.trail_motion", daedalus_accel::Backend::Rvv),
            ],
            || {
                for &n in &LENGTHS {
                    let base = bytes(0xE5 + n as u64, n);
                    // Every mask byte value counts: nonzero is set.
                    let mask: Vec<u8> = bytes(0xF6 + n as u64, n)
                        .iter()
                        .map(|&v| if v & 3 == 0 { 0 } else { v })
                        .collect();
                    for (add, sub) in [(0u8, 0u8), (1, 1), (17, 40), (255, 255), (128, 3)] {
                        let mut got = base.clone();
                        let ran = saturating_sub_constant_u8_row(&mut got, sub);
                        assert_eq!(ran, available());
                        let want: Vec<u8> = base.iter().map(|v| v.saturating_sub(sub)).collect();
                        if ran {
                            assert_eq!(got, want, "fade n={n} sub={sub}");
                        }
                        let mut public = base.clone();
                        super::super::saturating_sub_constant_u8_row(n, &mut public, sub);
                        assert_eq!(public, want, "fade dispatch n={n}");

                        let mut got = base.clone();
                        let ran = masked_saturating_add_else_sub_u8_row(&mask, &mut got, add, sub);
                        assert_eq!(ran, available());
                        let want: Vec<u8> = base
                            .iter()
                            .zip(&mask)
                            .map(|(&v, &m)| {
                                if m != 0 {
                                    v.saturating_add(add)
                                } else {
                                    v.saturating_sub(sub)
                                }
                            })
                            .collect();
                        if ran {
                            assert_eq!(got, want, "trail n={n} add={add} sub={sub}");
                        }
                        let mut public = base.clone();
                        super::super::masked_saturating_add_else_sub_u8_row(
                            n,
                            &mask,
                            &mut public,
                            add,
                            sub,
                        );
                        assert_eq!(public, want, "trail dispatch n={n}");
                    }
                }
            },
        );
    }

    #[test]
    fn rvv_replace_overlay_rows_match_scalar() {
        crate::accel::conform(
            "eidos.draw.overlay_frame_replace",
            daedalus_accel::Backend::Rvv,
            || {
                let all = [
                    PackedChannels::Rgb,
                    PackedChannels::Bgr,
                    PackedChannels::Rgba,
                    PackedChannels::Bgra,
                ];
                // The channel index of red, green, blue and alpha.
                let order = |c: PackedChannels| match c {
                    PackedChannels::Rgb | PackedChannels::Rgba => [0, 1, 2, 3],
                    PackedChannels::Bgr | PackedChannels::Bgra => [2, 1, 0, 3],
                };
                let widths = (0..=70).chain([95, 127, 128, 129, 257, 1000, 1283]);
                for n in widths {
                    for &from in &all {
                        for &to in &all {
                            let (sb, db) = (from.bytes_per_pixel(), to.bytes_per_pixel());
                            let src = bytes(0x63 + n as u64 * 7 + sb as u64, n * sb);
                            let base = bytes(0x74 + n as u64, n * db + 3);
                            let mut want = base.clone();
                            for x in 0..n {
                                let (so, d) = (order(from), order(to));
                                for c in 0..3 {
                                    want[x * db + d[c]] = src[x * sb + so[c]];
                                }
                                if db == 4 {
                                    want[x * db + 3] = if sb == 4 { src[x * sb + 3] } else { 255 };
                                }
                            }
                            let mut got = base.clone();
                            let ran = replace_packed_row(from, to, n, &src, &mut got);
                            assert_eq!(ran, available() && from != to);
                            if ran {
                                assert_eq!(got, want, "{from:?} -> {to:?} n={n}");
                            }
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn rvv_packed4_overlay_rows_match_scalar() {
        crate::accel::conform_all(
            &[
                ("eidos.draw.overlay_frame", daedalus_accel::Backend::Rvv),
                (
                    "eidos.draw.overlay_frame_source_over",
                    daedalus_accel::Backend::Rvv,
                ),
            ],
            || {
                for &n in &LENGTHS {
                    let src = bytes(0x41 + n as u64, n * 4);
                    let mut src_edges = src.clone();
                    // Alpha 0 and 255 on some pixels.
                    for (i, px) in src_edges.chunks_exact_mut(4).enumerate() {
                        match i % 5 {
                            0 => px[3] = 0,
                            1 => px[3] = 255,
                            _ => {}
                        }
                    }
                    let base = bytes(0x52 + n as u64, n * 4);
                    let mut over = base.clone();
                    let mut add = base.clone();
                    let mut want_over = base.clone();
                    let mut want_add = base.clone();
                    for (i, s) in src_edges.chunks_exact(4).enumerate() {
                        let a = u16::from(s[3]);
                        for c in 0..3 {
                            let d = u16::from(base[i * 4 + c]);
                            let v = u16::from(s[c]);
                            want_over[i * 4 + c] = ((v * a + d * (255 - a) + 127) / 255) as u8;
                            want_add[i * 4 + c] =
                                base[i * 4 + c].saturating_add(((v * a + 127) / 255) as u8);
                        }
                        want_over[i * 4 + 3] = 255;
                        want_add[i * 4 + 3] = 255;
                    }
                    let ran = source_over_packed4_row(n, &src_edges, &mut over);
                    assert_eq!(ran, available());
                    let ran_add = additive_packed4_row(n, &src_edges, &mut add);
                    assert_eq!(ran_add, available());
                    if ran {
                        assert_eq!(over, want_over, "source-over n={n}");
                        assert_eq!(add, want_add, "additive n={n}");
                    }
                    for channels in [PackedChannels::Rgba, PackedChannels::Bgra] {
                        let mut public = base.clone();
                        let backend = super::super::source_over_packed4_row_with_backend(
                            channels,
                            channels,
                            n,
                            &src_edges,
                            &mut public,
                        );
                        assert_eq!(public, want_over, "source-over dispatch n={n}");
                        if available() {
                            assert_eq!(backend, Some(eidos_core::CvBackendKind::Rvv));
                        }
                        let mut public = base.clone();
                        let backend = super::super::additive_packed4_row_with_backend(
                            channels,
                            channels,
                            n,
                            &src_edges,
                            &mut public,
                        );
                        assert_eq!(public, want_add, "additive dispatch n={n}");
                        if available() {
                            assert_eq!(backend, Some(eidos_core::CvBackendKind::Rvv));
                        }
                    }
                }
            },
        );
    }
}
