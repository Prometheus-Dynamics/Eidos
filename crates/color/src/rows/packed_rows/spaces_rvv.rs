#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The HLS rows (`super::opencv_space_rows`), and the YCbCr and XYZ rows
//! as one integer 3x3 loop ([`Affine3`]), on riscv64 in RVV 1.0 (inline
//! assembly in `.option arch, +v`, the V bit read from `AT_HWCAP` by
//! `eidos_frame::rvv`; without V the scalar rows run). Written, untested on
//! board.
//!
//! Pixels are `f32` lanes: the channels deinterleave with segment loads
//! (alpha copied, or 255 from a three-byte source, as the scalar walkers
//! do), every operation is the scalar one in its order (unfused products
//! and sums, IEEE division), the branches become compares and merges, and
//! the results round half to even (`vfcvt` under the default rounding mode)
//! and saturate, so every pixel is the scalar pixel. The L*u*v* rows run
//! the same way in batches, with the libm steps (`cbrt`, `powf`) done per
//! pixel by the scalar functions, and the 8-bit sRGB decode from a table
//! that the scalar function fills.

use crate::rows::color_math::luv_rvv_parts;
use core::arch::asm;
use core::sync::atomic::{AtomicU8, AtomicU32, Ordering};
use eidos_core::CvBackendKind;
use eidos_frame::PackedChannels;

/// Whether red comes first in the layout.
fn red_first(channels: PackedChannels) -> bool {
    matches!(channels, PackedChannels::Rgb | PackedChannels::Rgba)
}

fn run(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
    to_hls: bool,
) -> Option<CvBackendKind> {
    if !eidos_frame::rvv::available() {
        return None;
    }
    let (sbpp, dbpp) = (
        src_channels.bytes_per_pixel(),
        dst_channels.bytes_per_pixel(),
    );
    let n = width.min(src.len() / sbpp).min(dst.len() / dbpp);
    if n != 0 {
        let flags = usize::from(sbpp == 4)
            | usize::from(dbpp == 4) << 1
            | usize::from(!red_first(src_channels)) << 2
            | usize::from(!red_first(dst_channels)) << 3;
        // SAFETY: V is present; `n` pixels of each layout lie inside the rows.
        unsafe {
            if to_hls {
                to_hls_loop(src.as_ptr(), dst.as_mut_ptr(), n, flags)
            } else {
                from_hls_loop(src.as_ptr(), dst.as_mut_ptr(), n, flags)
            }
        };
    }
    Some(CvBackendKind::Rvv)
}

/// `rgb_to_hls_row`; `None` without V.
pub(super) fn rgb_to_hls_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> Option<CvBackendKind> {
    run(src_channels, dst_channels, width, src, dst, true)
}

/// `hls_to_rgb_row`; `None` without V.
pub(super) fn hls_to_rgb_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> Option<CvBackendKind> {
    run(src_channels, dst_channels, width, src, dst, false)
}

/// Pixels per L*u*v* batch: the lanes' results wait here for the scalar
/// `cbrt` and `powf` steps.
const LUV_BATCH: usize = 32;

/// The batch as four columns of `LUV_BATCH` values, the asm's layout.
#[repr(C, align(4))]
struct LuvColumns([f32; 4 * LUV_BATCH]);

static DECODE: [AtomicU32; 256] = [const { AtomicU32::new(0) }; 256];
/// 0 empty, 1 being filled, 2 ready.
static DECODE_STATE: AtomicU8 = AtomicU8::new(0);

/// The 8-bit sRGB decode table (once filled; `None` while another thread
/// fills it: that thread's rows and this one stay scalar).
fn decode_table() -> Option<*const u32> {
    if DECODE_STATE.load(Ordering::Acquire) != 2 {
        if DECODE_STATE
            .compare_exchange(0, 1, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return None;
        }
        for (value, slot) in DECODE.iter().enumerate() {
            slot.store(
                luv_rvv_parts::decode_byte(value as u8).to_bits(),
                Ordering::Relaxed,
            );
        }
        DECODE_STATE.store(2, Ordering::Release);
    }
    Some(DECODE.as_ptr().cast())
}

fn luv_flags(src_channels: PackedChannels, dst_channels: PackedChannels) -> usize {
    usize::from(src_channels.bytes_per_pixel() == 4)
        | usize::from(dst_channels.bytes_per_pixel() == 4) << 1
        | usize::from(!red_first(src_channels)) << 2
        | usize::from(!red_first(dst_channels)) << 3
}

/// `rgb_to_luv_row`: lanes for the decode, the matrix and the encoding, the
/// scalar `cbrt` per pixel between them. `None` without V.
pub(super) fn rgb_to_luv_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> Option<CvBackendKind> {
    if !eidos_frame::rvv::available() {
        return None;
    }
    let table = decode_table()?;
    let (sbpp, dbpp) = (
        src_channels.bytes_per_pixel(),
        dst_channels.bytes_per_pixel(),
    );
    let n = width.min(src.len() / sbpp).min(dst.len() / dbpp);
    let flags = luv_flags(src_channels, dst_channels);
    let m = luv_rvv_parts::RGB_TO_XYZ;
    let matrix = [
        m[0][0], m[0][1], m[0][2], m[1][0], m[1][1], m[1][2], m[2][0], m[2][1], m[2][2],
    ];
    let (un, vn) = luv_rvv_parts::white_uv();
    let k: [f32; 14] = [
        116.0,
        16.0,
        4.0 * 13.0,
        15.0,
        3.0,
        f32::EPSILON,
        13.0 * un,
        13.0 * vn,
        9.0 * 0.25,
        2.55,
        0.720_339,
        96.525_42,
        0.973_282_44,
        136.259_54,
    ];
    let mut done = 0;
    while done < n {
        let count = (n - done).min(LUV_BATCH);
        let mut columns = LuvColumns([0.0; 4 * LUV_BATCH]);
        let p = columns.0.as_mut_ptr();
        let s = src[done * sbpp..].as_ptr();
        // SAFETY: V is present; `count` pixels lie inside the row and fit the columns.
        unsafe { rgb_to_xyz_loop(s, count, flags, table, matrix.as_ptr(), p) };
        for i in 0..count {
            columns.0[3 * LUV_BATCH + i] = luv_rvv_parts::fy(columns.0[LUV_BATCH + i]);
        }
        let d = dst[done * dbpp..].as_mut_ptr();
        // SAFETY: as above, and `count` destination pixels lie inside `dst`.
        unsafe { xyz_to_luv_loop(s, d, count, flags, columns.0.as_ptr(), k.as_ptr()) };
        done += count;
    }
    Some(CvBackendKind::Rvv)
}

/// `luv_to_rgb_row`: lanes up to the linear channels, the scalar sRGB
/// `powf` per channel after them. `None` without V.
pub(super) fn luv_to_rgb_row(
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> Option<CvBackendKind> {
    if !eidos_frame::rvv::available() {
        return None;
    }
    let (sbpp, dbpp) = (
        src_channels.bytes_per_pixel(),
        dst_channels.bytes_per_pixel(),
    );
    let n = width.min(src.len() / sbpp).min(dst.len() / dbpp);
    let flags = luv_flags(src_channels, dst_channels);
    let (un, vn) = luv_rvv_parts::white_uv();
    let m = luv_rvv_parts::XYZ_TO_RGB;
    let k: [f32; 29] = [
        100.0 / 255.0,
        1.388_235_3,
        134.0,
        1.027_451,
        140.0,
        16.0,
        1.0 / 116.0,
        1.0 / 903.3,
        8.0,
        13.0,
        un,
        vn,
        3.0,
        0.25,
        -0.25,
        12.0 * 13.0,
        5.0,
        2.0,
        0.0,
        1.0,
        m[0][0],
        m[0][1],
        m[0][2],
        m[1][0],
        m[1][1],
        m[1][2],
        m[2][0],
        m[2][1],
        m[2][2],
    ];
    let red = if red_first(dst_channels) { 0 } else { 2 };
    let mut done = 0;
    while done < n {
        let count = (n - done).min(LUV_BATCH);
        let mut columns = LuvColumns([0.0; 4 * LUV_BATCH]);
        let s = src[done * sbpp..].as_ptr();
        // SAFETY: V is present; `count` pixels lie inside the row and fit the columns.
        unsafe { luv_to_linear_loop(s, count, flags, k.as_ptr(), columns.0.as_mut_ptr()) };
        for i in 0..count {
            let q = &mut dst[(done + i) * dbpp..(done + i + 1) * dbpp];
            q[red] = luv_rvv_parts::encode_unit(columns.0[i]);
            q[1] = luv_rvv_parts::encode_unit(columns.0[LUV_BATCH + i]);
            q[2 - red] = luv_rvv_parts::encode_unit(columns.0[2 * LUV_BATCH + i]);
            if dbpp == 4 {
                q[3] = if sbpp == 4 {
                    src[(done + i) * 4 + 3]
                } else {
                    255
                };
            }
        }
        done += count;
    }
    Some(CvBackendKind::Rvv)
}

// The shared strip prologue and epilogue: load the three channels into
// v1-v3 (memory order) and alpha into v4, then put red first; store v1-v4
// back in the destination order. `flags`: 1 four-byte source, 2 four-byte
// destination, 4 source blue first, 8 destination blue first.
macro_rules! strip_load {
    () => {
        concat!(
            "vsetvli {vl}, {n}, e8, mf4, ta, mu\n",
            "andi {t}, {flags}, 1\n",
            "bnez {t}, 31f\n",
            "vlseg3e8.v v1, ({src})\n",
            "vmv.v.x v4, {c255}\n",
            "mul {t}, {vl}, {three}\n",
            "j 32f\n",
            "31:\n",
            "vlseg4e8.v v1, ({src})\n",
            "slli {t}, {vl}, 2\n",
            "32:\n",
            "add {src}, {src}, {t}\n",
            "andi {t}, {flags}, 4\n",
            "beqz {t}, 33f\n",
            "vmv1r.v v5, v1\n",
            "vmv1r.v v1, v3\n",
            "vmv1r.v v3, v5\n",
            "33:\n",
        )
    };
}

macro_rules! strip_store {
    () => {
        concat!(
            "vsetvli zero, {vl}, e8, mf4, ta, mu\n",
            "andi {t}, {flags}, 8\n",
            "beqz {t}, 34f\n",
            "vmv1r.v v5, v1\n",
            "vmv1r.v v1, v3\n",
            "vmv1r.v v3, v5\n",
            "34:\n",
            "andi {t}, {flags}, 2\n",
            "bnez {t}, 35f\n",
            "vsseg3e8.v v1, ({dst})\n",
            "mul {t}, {vl}, {three}\n",
            "j 36f\n",
            "35:\n",
            "vsseg4e8.v v1, ({dst})\n",
            "slli {t}, {vl}, 2\n",
            "36:\n",
            "add {dst}, {dst}, {t}\n",
            "sub {n}, {n}, {vl}\n",
        )
    };
}

// f32 lanes v8, v9, v10 to saturated bytes in v1, v2, v3.
macro_rules! saturate3 {
    () => {
        concat!(
            "vsetvli zero, {vl}, e32, m1, ta, mu\n",
            "vfcvt.x.f.v v8, v8\n",
            "vfcvt.x.f.v v9, v9\n",
            "vfcvt.x.f.v v10, v10\n",
            "vmax.vx v8, v8, zero\n",
            "vmax.vx v9, v9, zero\n",
            "vmax.vx v10, v10, zero\n",
            "vmin.vx v8, v8, {c255}\n",
            "vmin.vx v9, v9, {c255}\n",
            "vmin.vx v10, v10, {c255}\n",
            "vsetvli zero, {vl}, e16, mf2, ta, mu\n",
            "vnsrl.wi v8, v8, 0\n",
            "vnsrl.wi v9, v9, 0\n",
            "vnsrl.wi v10, v10, 0\n",
            "vsetvli zero, {vl}, e8, mf4, ta, mu\n",
            "vnsrl.wi v1, v8, 0\n",
            "vnsrl.wi v2, v9, 0\n",
            "vnsrl.wi v3, v10, 0\n",
        )
    };
}

// Bytes v1, v2, v3 to f32 lanes v8, v9, v10.
macro_rules! widen3 {
    () => {
        concat!(
            "vsetvli zero, {vl}, e32, m1, ta, mu\n",
            "vzext.vf4 v8, v1\n",
            "vzext.vf4 v9, v2\n",
            "vzext.vf4 v10, v3\n",
            "vfcvt.f.xu.v v8, v8\n",
            "vfcvt.f.xu.v v9, v9\n",
            "vfcvt.f.xu.v v10, v10\n",
        )
    };
}

/// `rgb_to_encoded_hls` per lane.
#[inline(never)]
unsafe fn to_hls_loop(src: *const u8, dst: *mut u8, n: usize, flags: usize) {
    let k = [
        1.0f32 / 255.0,
        0.5,
        f32::EPSILON,
        2.0,
        60.0,
        120.0,
        240.0,
        360.0,
        255.0,
    ];
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        strip_load!(),
        widen3!(),
        "vfmul.vf v8, v8, {inv}",
        "vfmul.vf v9, v9, {inv}",
        "vfmul.vf v10, v10, {inv}",
        // vmax v11, vmin v12, diff v13, vmax + vmin v14, l v15.
        "vfmax.vv v11, v8, v9",
        "vfmax.vv v11, v11, v10",
        "vfmin.vv v12, v8, v9",
        "vfmin.vv v12, v12, v10",
        "vfsub.vv v13, v11, v12",
        "vfadd.vv v14, v11, v12",
        "vfmul.vf v15, v14, {half}",
        "vmfgt.vf v7, v13, {eps}",
        // s: l < 0.5 ? diff / (vmax + vmin) : diff / (2 - vmax - vmin).
        "vfdiv.vv v16, v13, v14",
        "vfrsub.vf v17, v11, {two}",
        "vfsub.vv v17, v17, v12",
        "vfdiv.vv v17, v13, v17",
        "vmflt.vf v0, v15, {half}",
        "vmerge.vvm v16, v17, v16, v0",
        // h by the channel that is the maximum (red first, then green).
        "vfrdiv.vf v18, v13, {sixty}",
        "vfsub.vv v19, v9, v10",
        "vfmul.vv v19, v19, v18",
        "vfsub.vv v20, v10, v8",
        "vfmul.vv v20, v20, v18",
        "vfadd.vf v20, v20, {c120}",
        "vfsub.vv v21, v8, v9",
        "vfmul.vv v21, v21, v18",
        "vfadd.vf v21, v21, {c240}",
        "vmfeq.vv v0, v11, v9",
        "vmerge.vvm v22, v21, v20, v0",
        "vmfeq.vv v0, v11, v8",
        "vmerge.vvm v22, v22, v19, v0",
        "vmflt.vf v0, v22, {zero}",
        "vfadd.vf v22, v22, {c360}, v0.t",
        // No chroma: h = s = 0.
        "vmv1r.v v0, v7",
        "vmv.v.i v23, 0",
        "vmerge.vvm v22, v23, v22, v0",
        "vmerge.vvm v16, v23, v16, v0",
        "vfmul.vf v8, v22, {half}",
        "vfmul.vf v9, v15, {f255}",
        "vfmul.vf v10, v16, {f255}",
        saturate3!(),
        strip_store!(),
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        dst = inout(reg) dst => _,
        flags = in(reg) flags,
        three = in(reg) 3usize,
        c255 = in(reg) 255usize,
        inv = in(freg) k[0],
        half = in(freg) k[1],
        eps = in(freg) k[2],
        two = in(freg) k[3],
        sixty = in(freg) k[4],
        c120 = in(freg) k[5],
        c240 = in(freg) k[6],
        c360 = in(freg) k[7],
        f255 = in(freg) k[8],
        zero = in(freg) 0.0f32,
        options(nostack),
    );
}

/// `encoded_hls_to_rgb` per lane.
#[inline(never)]
unsafe fn from_hls_loop(src: *const u8, dst: *mut u8, n: usize, flags: usize) {
    let k = [1.0f32 / 255.0, 0.5, 1.0, 2.0, 6.0 / 180.0, 6.0, 255.0];
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        strip_load!(),
        widen3!(),
        // h v8, l v9, s v10.
        "vfmul.vf v9, v9, {inv}",
        "vfmul.vf v10, v10, {inv}",
        "vfmul.vf v8, v8, {six180}",
        // p2 v11: l <= 0.5 ? l (1 + s) : l + s - l s.
        "vfadd.vf v11, v10, {one}",
        "vfmul.vv v11, v9, v11",
        "vfadd.vv v12, v9, v10",
        "vfmul.vv v13, v9, v10",
        "vfsub.vv v12, v12, v13",
        "vmfle.vf v0, v9, {half}",
        "vmerge.vvm v11, v12, v11, v0",
        // p1 v12 = 2 l - p2.
        "vfmul.vf v12, v9, {two}",
        "vfsub.vv v12, v12, v11",
        // h below 6, the sector v14, the fraction in v8.
        "vmfge.vf v0, v8, {six}",
        "vfsub.vf v8, v8, {six}, v0.t",
        "vfcvt.rtz.x.f.v v14, v8",
        "vfcvt.f.x.v v15, v14",
        "vfsub.vv v8, v8, v15",
        // Falling v16 = p1 + (p2 - p1)(1 - h), rising v17 = p1 + (p2 - p1) h.
        "vfsub.vv v13, v11, v12",
        "vfrsub.vf v16, v8, {one}",
        "vfmul.vv v16, v13, v16",
        "vfadd.vv v16, v12, v16",
        "vfmul.vv v17, v13, v8",
        "vfadd.vv v17, v12, v17",
        // b v18: p1; sector 2 rising; 3, 4 p2; 5 falling.
        "vmv.v.v v18, v12",
        "vmseq.vi v0, v14, 2",
        "vmerge.vvm v18, v18, v17, v0",
        "vmseq.vi v0, v14, 3",
        "vmerge.vvm v18, v18, v11, v0",
        "vmseq.vi v0, v14, 4",
        "vmerge.vvm v18, v18, v11, v0",
        "vmseq.vi v0, v14, 5",
        "vmerge.vvm v18, v18, v16, v0",
        // g v19: rising; sectors 1, 2 p2; 3 falling; 4, 5 p1.
        "vmv.v.v v19, v17",
        "vmseq.vi v0, v14, 1",
        "vmerge.vvm v19, v19, v11, v0",
        "vmseq.vi v0, v14, 2",
        "vmerge.vvm v19, v19, v11, v0",
        "vmseq.vi v0, v14, 3",
        "vmerge.vvm v19, v19, v16, v0",
        "vmseq.vi v0, v14, 4",
        "vmerge.vvm v19, v19, v12, v0",
        "vmseq.vi v0, v14, 5",
        "vmerge.vvm v19, v19, v12, v0",
        // r v20: p2; sector 1 falling; 2, 3 p1; 4 rising.
        "vmv.v.v v20, v11",
        "vmseq.vi v0, v14, 1",
        "vmerge.vvm v20, v20, v16, v0",
        "vmseq.vi v0, v14, 2",
        "vmerge.vvm v20, v20, v12, v0",
        "vmseq.vi v0, v14, 3",
        "vmerge.vvm v20, v20, v12, v0",
        "vmseq.vi v0, v14, 4",
        "vmerge.vvm v20, v20, v17, v0",
        // No saturation: every channel l.
        "vmfeq.vf v0, v10, {zero}",
        "vmerge.vvm v18, v18, v9, v0",
        "vmerge.vvm v19, v19, v9, v0",
        "vmerge.vvm v20, v20, v9, v0",
        "vfmul.vf v8, v20, {f255}",
        "vfmul.vf v9, v19, {f255}",
        "vfmul.vf v10, v18, {f255}",
        saturate3!(),
        strip_store!(),
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        dst = inout(reg) dst => _,
        flags = in(reg) flags,
        three = in(reg) 3usize,
        c255 = in(reg) 255usize,
        inv = in(freg) k[0],
        half = in(freg) k[1],
        one = in(freg) k[2],
        two = in(freg) k[3],
        six180 = in(freg) k[4],
        six = in(freg) k[5],
        f255 = in(freg) k[6],
        zero = in(freg) 0.0f32,
        options(nostack),
    );
}

// `strip_load!` for f32 lanes at LMUL 2 (bytes at mf2): the same layouts.
macro_rules! strip_load2 {
    () => {
        concat!(
            "vsetvli {vl}, {n}, e8, mf2, ta, mu\n",
            "andi {t}, {flags}, 1\n",
            "bnez {t}, 31f\n",
            "vlseg3e8.v v1, ({src})\n",
            "vmv.v.x v4, {c255}\n",
            "mul {t}, {vl}, {three}\n",
            "j 32f\n",
            "31:\n",
            "vlseg4e8.v v1, ({src})\n",
            "slli {t}, {vl}, 2\n",
            "32:\n",
            "add {src}, {src}, {t}\n",
            "andi {t}, {flags}, 4\n",
            "beqz {t}, 33f\n",
            "vmv1r.v v5, v1\n",
            "vmv1r.v v1, v3\n",
            "vmv1r.v v3, v5\n",
            "33:\n",
        )
    };
}

// The XYZ columns of `count` pixels: the table decode and the unfused matrix.
#[inline(never)]
unsafe fn rgb_to_xyz_loop(
    src: *const u8,
    n: usize,
    flags: usize,
    table: *const u32,
    matrix: *const f32,
    columns: *mut f32,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        strip_load2!(),
        "vsetvli zero, {vl}, e32, m2, ta, mu",
        "vzext.vf4 v8, v1",
        "vzext.vf4 v10, v2",
        "vzext.vf4 v12, v3",
        "vsll.vi v8, v8, 2",
        "vsll.vi v10, v10, 2",
        "vsll.vi v12, v12, 2",
        "vluxei32.v v14, ({table}), v8",
        "vluxei32.v v16, ({table}), v10",
        "vluxei32.v v18, ({table}), v12",
        // Three rows of (m0 r + m1 g) + m2 b.
        "li {row}, 0",
        "3:",
        "slli {t}, {row}, 1",
        "add {t}, {t}, {row}",
        "slli {t}, {t}, 2",
        "add {t}, {t}, {matrix}",
        "flw {f}, 0({t})",
        "vfmul.vf v20, v14, {f}",
        "flw {f}, 4({t})",
        "vfmul.vf v22, v16, {f}",
        "vfadd.vv v20, v20, v22",
        "flw {f}, 8({t})",
        "vfmul.vf v22, v18, {f}",
        "vfadd.vv v20, v20, v22",
        "slli {t}, {row}, 7",
        "add {t}, {t}, {p}",
        "vse32.v v20, ({t})",
        "addi {row}, {row}, 1",
        "bltu {row}, {three}, 3b",
        "slli {t}, {vl}, 2",
        "add {p}, {p}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        row = out(reg) _,
        f = out(freg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        p = inout(reg) columns => _,
        flags = in(reg) flags,
        table = in(reg) table,
        matrix = in(reg) matrix,
        three = in(reg) 3usize,
        c255 = in(reg) 255usize,
        options(nostack),
    );
}

// L, u, v from the X, Y, Z and fy columns, saturated and stored; alpha from
// the source, or 255. `k` is `rgb_to_luv_row`'s table.
#[inline(never)]
unsafe fn xyz_to_luv_loop(
    src: *const u8,
    dst: *mut u8,
    n: usize,
    flags: usize,
    columns: *const f32,
    k: *const f32,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        strip_load2!(),
        "vsetvli zero, {vl}, e32, m2, ta, mu",
        "vle32.v v8, ({p})",
        "addi {t}, {p}, 128",
        "vle32.v v10, ({t})",
        "addi {t}, {p}, 256",
        "vle32.v v12, ({t})",
        "addi {t}, {p}, 384",
        "vle32.v v14, ({t})",
        "slli {t}, {vl}, 2",
        "add {p}, {p}, {t}",
        // l v16 = 116 fy - 16.
        "flw {f}, 0({k})",
        "vfmul.vf v16, v14, {f}",
        "flw {f}, 4({k})",
        "vfsub.vf v16, v16, {f}",
        // d v18 = 52 / max((x + 15 y) + 3 z, eps).
        "flw {f}, 12({k})",
        "vfmul.vf v18, v10, {f}",
        "vfadd.vv v18, v8, v18",
        "flw {f}, 16({k})",
        "vfmul.vf v20, v12, {f}",
        "vfadd.vv v18, v18, v20",
        "flw {f}, 20({k})",
        "vfmax.vf v18, v18, {f}",
        "flw {f}, 8({k})",
        "vfrdiv.vf v18, v18, {f}",
        // u v20 = l (x d - 13 un).
        "vfmul.vv v20, v8, v18",
        "flw {f}, 24({k})",
        "vfsub.vf v20, v20, {f}",
        "vfmul.vv v20, v16, v20",
        // v v22 = l (2.25 y d - 13 vn).
        "flw {f}, 32({k})",
        "vfmul.vf v22, v10, {f}",
        "vfmul.vv v22, v22, v18",
        "flw {f}, 28({k})",
        "vfsub.vf v22, v22, {f}",
        "vfmul.vv v22, v16, v22",
        // The encoding.
        "flw {f}, 36({k})",
        "vfmul.vf v8, v16, {f}",
        "flw {f}, 40({k})",
        "vfmul.vf v10, v20, {f}",
        "flw {f}, 44({k})",
        "vfadd.vf v10, v10, {f}",
        "flw {f}, 48({k})",
        "vfmul.vf v12, v22, {f}",
        "flw {f}, 52({k})",
        "vfadd.vf v12, v12, {f}",
        // Round half to even, saturate, narrow to bytes.
        "vfcvt.x.f.v v8, v8",
        "vfcvt.x.f.v v10, v10",
        "vfcvt.x.f.v v12, v12",
        "vmax.vx v8, v8, zero",
        "vmax.vx v10, v10, zero",
        "vmax.vx v12, v12, zero",
        "vmin.vx v8, v8, {c255}",
        "vmin.vx v10, v10, {c255}",
        "vmin.vx v12, v12, {c255}",
        "vsetvli zero, {vl}, e16, m1, ta, mu",
        "vnsrl.wi v8, v8, 0",
        "vnsrl.wi v10, v10, 0",
        "vnsrl.wi v12, v12, 0",
        "vsetvli zero, {vl}, e8, mf2, ta, mu",
        "vnsrl.wi v1, v8, 0",
        "vnsrl.wi v2, v10, 0",
        "vnsrl.wi v3, v12, 0",
        "andi {t}, {flags}, 8",
        "beqz {t}, 34f",
        "vmv1r.v v5, v1",
        "vmv1r.v v1, v3",
        "vmv1r.v v3, v5",
        "34:",
        "andi {t}, {flags}, 2",
        "bnez {t}, 35f",
        "vsseg3e8.v v1, ({dst})",
        "mul {t}, {vl}, {three}",
        "j 36f",
        "35:",
        "vsseg4e8.v v1, ({dst})",
        "slli {t}, {vl}, 2",
        "36:",
        "add {dst}, {dst}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        f = out(freg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        dst = inout(reg) dst => _,
        p = inout(reg) columns => _,
        flags = in(reg) flags,
        k = in(reg) k,
        three = in(reg) 3usize,
        c255 = in(reg) 255usize,
        options(nostack),
    );
}

// The clamped linear R, G, B columns of `count` L*u*v* pixels, in the scalar
// operation order. `k` is `luv_to_rgb_row`'s table.
#[inline(never)]
unsafe fn luv_to_linear_loop(
    src: *const u8,
    n: usize,
    flags: usize,
    k: *const f32,
    columns: *mut f32,
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        strip_load2!(),
        "vsetvli zero, {vl}, e32, m2, ta, mu",
        "vzext.vf4 v8, v1",
        "vzext.vf4 v10, v2",
        "vzext.vf4 v12, v3",
        "vfcvt.f.xu.v v8, v8",
        "vfcvt.f.xu.v v10, v10",
        "vfcvt.f.xu.v v12, v12",
        // l v8, u v10, v v12.
        "flw {f}, 0({k})",
        "vfmul.vf v8, v8, {f}",
        "flw {f}, 4({k})",
        "vfmul.vf v10, v10, {f}",
        "flw {f}, 8({k})",
        "vfsub.vf v10, v10, {f}",
        "flw {f}, 12({k})",
        "vfmul.vf v12, v12, {f}",
        "flw {f}, 16({k})",
        "vfsub.vf v12, v12, {f}",
        // y v14: l >= 8 ? t t t : l / 903.3.
        "flw {f}, 20({k})",
        "vfadd.vf v14, v8, {f}",
        "flw {f}, 24({k})",
        "vfmul.vf v14, v14, {f}",
        "vfmul.vv v16, v14, v14",
        "vfmul.vv v16, v16, v14",
        "flw {f}, 28({k})",
        "vfmul.vf v18, v8, {f}",
        "flw {f}, 32({k})",
        "vmfge.vf v0, v8, {f}",
        "vmerge.vvm v14, v18, v16, v0",
        // l 13 v16; up v18 = 3 (u + l 13 un).
        "flw {f}, 36({k})",
        "vfmul.vf v16, v8, {f}",
        "flw {f}, 40({k})",
        "vfmul.vf v18, v16, {f}",
        "vfadd.vv v18, v10, v18",
        "flw {f}, 48({k})",
        "vfmul.vf v18, v18, {f}",
        // vp v20 = clamp(0.25 / (v + l 13 vn), -0.25, 0.25).
        "flw {f}, 44({k})",
        "vfmul.vf v20, v16, {f}",
        "vfadd.vv v20, v12, v20",
        "flw {f}, 52({k})",
        "vfrdiv.vf v20, v20, {f}",
        "vfmin.vf v20, v20, {f}",
        "flw {f}, 56({k})",
        "vfmax.vf v20, v20, {f}",
        // x v22 = clamp(3 up vp y, 0, 2).
        "flw {f}, 48({k})",
        "vfmul.vf v22, v18, {f}",
        "vfmul.vv v22, v22, v20",
        "vfmul.vv v22, v22, v14",
        "flw {f}, 72({k})",
        "vfmax.vf v22, v22, {f}",
        "flw {f}, 68({k})",
        "vfmin.vf v22, v22, {f}",
        // z v24 = clamp(y ((156 l - up) vp - 5), 0, 2).
        "flw {f}, 60({k})",
        "vfmul.vf v24, v8, {f}",
        "vfsub.vv v24, v24, v18",
        "vfmul.vv v24, v24, v20",
        "flw {f}, 64({k})",
        "vfsub.vf v24, v24, {f}",
        "vfmul.vv v24, v14, v24",
        "flw {f}, 72({k})",
        "vfmax.vf v24, v24, {f}",
        "flw {f}, 68({k})",
        "vfmin.vf v24, v24, {f}",
        // Three rows of (m0 x + m1 y) + m2 z, clamped to 0..=1.
        "li {row}, 0",
        "3:",
        "slli {t}, {row}, 1",
        "add {t}, {t}, {row}",
        "slli {t}, {t}, 2",
        "add {t}, {t}, {k}",
        "flw {f}, 80({t})",
        "vfmul.vf v26, v22, {f}",
        "flw {f}, 84({t})",
        "vfmul.vf v28, v14, {f}",
        "vfadd.vv v26, v26, v28",
        "flw {f}, 88({t})",
        "vfmul.vf v28, v24, {f}",
        "vfadd.vv v26, v26, v28",
        "flw {f}, 72({k})",
        "vfmax.vf v26, v26, {f}",
        "flw {f}, 76({k})",
        "vfmin.vf v26, v26, {f}",
        "slli {t}, {row}, 7",
        "add {t}, {t}, {p}",
        "vse32.v v26, ({t})",
        "addi {row}, {row}, 1",
        "bltu {row}, {three}, 3b",
        "slli {t}, {vl}, 2",
        "add {p}, {p}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        row = out(reg) _,
        f = out(freg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        p = inout(reg) columns => _,
        flags = in(reg) flags,
        k = in(reg) k,
        three = in(reg) 3usize,
        c255 = in(reg) 255usize,
        options(nostack),
    );
}

/// A 3x3 integer matrix with a constant term per output row:
/// `clamp((base + c0 * r + c1 * g + c2 * b) >> shift, 0, 255)` on wrapping
/// 32-bit lanes, rows in output order (the R, G, B slots). Every scalar
/// rule it stands for is that sum in wrapping `i32` arithmetic, so the lanes
/// give the same 32-bit value before the arithmetic shift.
pub(super) struct Affine3 {
    rows: [[i32; 4]; 3],
    shift: usize,
}

/// `rgb_to_ycbcr`: BT.601 full range, `bt601_i32_to_u8` rounding.
pub(super) const RGB_TO_YCBCR: Affine3 = Affine3 {
    rows: [
        [32_768, 19_595, 38_470, 7_471],
        [8_388_608 + 32_768, -11_059, -21_709, 32_768],
        [8_388_608 + 32_768, 32_768, -27_439, -5_329],
    ],
    shift: 16,
};

/// `ycbcr_to_rgb`: `(y << 16) + 32768 + k * (c - 128)`, its offsets folded
/// into the constant (the same value modulo 2^32).
pub(super) const YCBCR_TO_RGB: Affine3 = Affine3 {
    rows: [
        [32_768 - 128 * 91_881, 65_536, 0, 91_881],
        [
            32_768 + 128 * 22_553 + 128 * 46_802,
            65_536,
            -22_553,
            -46_802,
        ],
        [32_768 - 128 * 116_130, 65_536, 116_130, 0],
    ],
    shift: 16,
};

/// OpenCV's 12-bit fixed-point XYZ matrices, `(sum + 2^11) >> 12`.
const fn xyz(m: &[[i32; 3]; 3]) -> Affine3 {
    Affine3 {
        rows: [
            [1 << 11, m[0][0], m[0][1], m[0][2]],
            [1 << 11, m[1][0], m[1][1], m[1][2]],
            [1 << 11, m[2][0], m[2][1], m[2][2]],
        ],
        shift: 12,
    }
}

pub(super) const RGB_TO_XYZ: Affine3 = xyz(&crate::rows::color_math::RGB_TO_XYZ_FIXED);
pub(super) const XYZ_TO_RGB: Affine3 = xyz(&crate::rows::color_math::XYZ_TO_RGB_FIXED);

/// One row through `affine`; `None` without V.
pub(super) fn affine3_row(
    affine: &Affine3,
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
) -> Option<CvBackendKind> {
    if !eidos_frame::rvv::available() {
        return None;
    }
    let (sbpp, dbpp) = (
        src_channels.bytes_per_pixel(),
        dst_channels.bytes_per_pixel(),
    );
    let n = width.min(src.len() / sbpp).min(dst.len() / dbpp);
    if n != 0 {
        // Coefficients in the source's memory order, rows in the
        // destination's: the loop then never swaps a register.
        let mut k = [0isize; 12];
        for (slot, row) in k.chunks_exact_mut(4).enumerate() {
            let out = if red_first(dst_channels) {
                slot
            } else {
                2 - slot
            };
            let [base, cr, cg, cb] = affine.rows[out];
            let [c0, c2] = if red_first(src_channels) {
                [cr, cb]
            } else {
                [cb, cr]
            };
            row.copy_from_slice(&[base as isize, c0 as isize, cg as isize, c2 as isize]);
        }
        let flags = usize::from(sbpp == 4) | usize::from(dbpp == 4) << 1;
        // SAFETY: V is present; `n` pixels of each layout lie inside the rows.
        unsafe { affine3_loop(src.as_ptr(), dst.as_mut_ptr(), n, flags, affine.shift, &k) };
    }
    Some(CvBackendKind::Rvv)
}

/// [`affine3_row`] over every visible row; `None` without V.
pub(super) fn affine3_rows(
    affine: &Affine3,
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
    src: &eidos_core::VisibleRows<'_>,
    dst: &mut eidos_core::VisibleRowsMut<'_>,
) -> Option<crate::EidosResult<CvBackendKind>> {
    if !eidos_frame::rvv::available() {
        return None;
    }
    let mut result = Ok(CvBackendKind::Rvv);
    dst.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        match src.row(y) {
            Some(src_row) => {
                affine3_row(
                    affine,
                    src_channels,
                    dst_channels,
                    width,
                    src_row.data(),
                    dst_row.data(),
                );
            }
            None => {
                result = Err(eidos_core::EidosError::InvalidFrameDescriptor {
                    reason: "packed color conversion source row is outside frame data",
                })
            }
        }
    });
    Some(result)
}

/// Strips of `e8, m1` pixels: segment loads, the three sums at `e32, m4`
/// (`vmacc` in the scalar order of terms; wrapping, so order is moot),
/// arithmetic shift, `max(0)` and two unsigned saturating narrows (shift 0,
/// so the rounding mode never applies): the scalar `clamp(0, 255)`. Alpha is
/// the source's, else 255. `flags`: 1 four-byte source, 2 four-byte
/// destination.
#[inline(never)]
unsafe fn affine3_loop(
    src: *const u8,
    dst: *mut u8,
    n: usize,
    flags: usize,
    shift: usize,
    k: &[isize; 12],
) {
    asm!(
        ".option push",
        ".option arch, +v",
        "2:",
        "vsetvli {vl}, {n}, e8, m1, ta, ma",
        "andi {t}, {flags}, 1",
        "bnez {t}, 31f",
        "vlseg3e8.v v1, ({src})",
        "slli {t}, {vl}, 1",
        "add {t}, {t}, {vl}",
        "j 32f",
        "31:",
        "vlseg4e8.v v1, ({src})",
        "slli {t}, {vl}, 2",
        "32:",
        "add {src}, {src}, {t}",
        "vsetvli zero, {vl}, e32, m4, ta, ma",
        "vzext.vf4 v8, v1",
        "vzext.vf4 v12, v2",
        "vzext.vf4 v16, v3",
        "vmv.v.x v20, {b0}",
        "vmacc.vx v20, {a0}, v8",
        "vmacc.vx v20, {g0}, v12",
        "vmacc.vx v20, {c0}, v16",
        "vmv.v.x v24, {b1}",
        "vmacc.vx v24, {a1}, v8",
        "vmacc.vx v24, {g1}, v12",
        "vmacc.vx v24, {c1}, v16",
        "vmv.v.x v28, {b2}",
        "vmacc.vx v28, {a2}, v8",
        "vmacc.vx v28, {g2}, v12",
        "vmacc.vx v28, {c2}, v16",
        "vsra.vx v20, v20, {shift}",
        "vsra.vx v24, v24, {shift}",
        "vsra.vx v28, v28, {shift}",
        "vmax.vx v20, v20, zero",
        "vmax.vx v24, v24, zero",
        "vmax.vx v28, v28, zero",
        "vsetvli zero, {vl}, e16, m2, ta, ma",
        "vnclipu.wi v8, v20, 0",
        "vnclipu.wi v10, v24, 0",
        "vnclipu.wi v12, v28, 0",
        "vsetvli zero, {vl}, e8, m1, ta, ma",
        "vnclipu.wi v1, v8, 0",
        "vnclipu.wi v2, v10, 0",
        "vnclipu.wi v3, v12, 0",
        "andi {t}, {flags}, 2",
        "bnez {t}, 35f",
        "vsseg3e8.v v1, ({dst})",
        "slli {t}, {vl}, 1",
        "add {t}, {t}, {vl}",
        "j 36f",
        "35:",
        "andi {t}, {flags}, 1",
        "bnez {t}, 37f",
        "vmv.v.i v4, -1",
        "37:",
        "vsseg4e8.v v1, ({dst})",
        "slli {t}, {vl}, 2",
        "36:",
        "add {dst}, {dst}, {t}",
        "sub {n}, {n}, {vl}",
        "bnez {n}, 2b",
        ".option pop",
        vl = out(reg) _,
        t = out(reg) _,
        n = inout(reg) n => _,
        src = inout(reg) src => _,
        dst = inout(reg) dst => _,
        flags = in(reg) flags,
        shift = in(reg) shift,
        b0 = in(reg) k[0],
        a0 = in(reg) k[1],
        g0 = in(reg) k[2],
        c0 = in(reg) k[3],
        b1 = in(reg) k[4],
        a1 = in(reg) k[5],
        g1 = in(reg) k[6],
        c1 = in(reg) k[7],
        b2 = in(reg) k[8],
        a2 = in(reg) k[9],
        g2 = in(reg) k[10],
        c2 = in(reg) k[11],
        options(nostack),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rgb8;
    use crate::rows::color_math::{
        encoded_hls_to_rgb, encoded_luv_to_rgb, rgb_to_encoded_hls, rgb_to_encoded_luv,
    };
    use std::vec::Vec;

    const LAYOUTS: [PackedChannels; 4] = [
        PackedChannels::Rgb,
        PackedChannels::Bgr,
        PackedChannels::Rgba,
        PackedChannels::Bgra,
    ];

    /// The channel index of red, green, blue and alpha.
    fn order(c: PackedChannels) -> [usize; 4] {
        if red_first(c) {
            [0, 1, 2, 3]
        } else {
            [2, 1, 0, 3]
        }
    }

    /// The scalar walker's semantics: converted colour, alpha copied or 255.
    fn scalar(
        from: PackedChannels,
        to: PackedChannels,
        n: usize,
        src: &[u8],
        dst: &mut [u8],
        f: impl Fn(Rgb8) -> Rgb8,
    ) {
        let (sb, db) = (from.bytes_per_pixel(), to.bytes_per_pixel());
        let (so, d) = (order(from), order(to));
        for x in 0..n {
            let p = &src[x * sb..];
            let out = f(Rgb8 {
                r: p[so[0]],
                g: p[so[1]],
                b: p[so[2]],
            });
            let q = &mut dst[x * db..];
            q[d[0]] = out.r;
            q[d[1]] = out.g;
            q[d[2]] = out.b;
            if db == 4 {
                q[3] = if sb == 4 { p[3] } else { 255 };
            }
        }
    }

    #[test]
    fn rvv_hls_rows_match_scalar() {
        crate::accel::conform_all(
            &[
                ("eidos.color.rgb_to_hls", daedalus_accel::Backend::Rvv),
                ("eidos.color.hls_to_rgb", daedalus_accel::Backend::Rvv),
            ],
            || {
                if !eidos_frame::rvv::available() {
                    return;
                }
                // Every 24-bit value through RGB to RGB rows, both directions.
                let every: Vec<u8> = (0u32..1 << 24)
                    .flat_map(|v| [(v >> 16) as u8, (v >> 8) as u8, v as u8])
                    .collect();
                let n = 1 << 24;
                for to_hls in [true, false] {
                    let f = |p: Rgb8| {
                        if to_hls {
                            rgb_to_encoded_hls(p)
                        } else {
                            encoded_hls_to_rgb(p.r, p.g, p.b)
                        }
                    };
                    let mut want = std::vec![0u8; every.len()];
                    scalar(
                        PackedChannels::Rgb,
                        PackedChannels::Rgb,
                        n,
                        &every,
                        &mut want,
                        f,
                    );
                    let mut got = std::vec![0u8; every.len()];
                    assert!(
                        run(
                            PackedChannels::Rgb,
                            PackedChannels::Rgb,
                            n,
                            &every,
                            &mut got,
                            to_hls
                        )
                        .is_some()
                    );
                    if let Some(i) =
                        (0..n).find(|&i| got[3 * i..3 * i + 3] != want[3 * i..3 * i + 3])
                    {
                        panic!(
                            "to_hls {to_hls} pixel {:?}: {:?} != {:?}",
                            &every[3 * i..3 * i + 3],
                            &got[3 * i..3 * i + 3],
                            &want[3 * i..3 * i + 3]
                        );
                    }
                    // Every layout pair at every width up to 70 and odd sizes.
                    for from in LAYOUTS {
                        for to in LAYOUTS {
                            for n in (0..=70).chain([95, 127, 128, 129, 257, 1283]) {
                                let src: Vec<u8> = (0..n * from.bytes_per_pixel())
                                    .map(|i| (i * 97 + n) as u8)
                                    .collect();
                                let base: Vec<u8> = (0..n * to.bytes_per_pixel() + 3)
                                    .map(|i| (i * 13) as u8)
                                    .collect();
                                let mut want = base.clone();
                                scalar(from, to, n, &src, &mut want, f);
                                let mut got = base.clone();
                                assert!(run(from, to, n, &src, &mut got, to_hls).is_some());
                                assert_eq!(got, want, "{from:?} -> {to:?} n {n} to_hls {to_hls}");
                            }
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn rvv_affine_rows_match_scalar() {
        use crate::rows::color_math::{rgb_to_xyz8, rgb_to_ycbcr, xyz8_to_rgb, ycbcr_to_rgb};
        crate::accel::conform_all(
            &[
                ("eidos.color.rgb_to_ycbcr", daedalus_accel::Backend::Rvv),
                ("eidos.color.ycbcr_to_rgb", daedalus_accel::Backend::Rvv),
                ("eidos.color.rgb_to_xyz", daedalus_accel::Backend::Rvv),
                ("eidos.color.xyz_to_rgb", daedalus_accel::Backend::Rvv),
            ],
            || {
                if !eidos_frame::rvv::available() {
                    return;
                }
                let every: Vec<u8> = (0u32..1 << 24)
                    .flat_map(|v| [(v >> 16) as u8, (v >> 8) as u8, v as u8])
                    .collect();
                let n = 1 << 24;
                type Convert = fn(Rgb8) -> Rgb8;
                let cases: [(&Affine3, Convert); 4] = [
                    (&RGB_TO_YCBCR, rgb_to_ycbcr),
                    (&YCBCR_TO_RGB, ycbcr_to_rgb),
                    (&RGB_TO_XYZ, rgb_to_xyz8),
                    (&XYZ_TO_RGB, xyz8_to_rgb),
                ];
                for (case, (affine, f)) in cases.into_iter().enumerate() {
                    // Every 24-bit value, RGB to RGB.
                    let mut want = std::vec![0u8; every.len()];
                    scalar(
                        PackedChannels::Rgb,
                        PackedChannels::Rgb,
                        n,
                        &every,
                        &mut want,
                        f,
                    );
                    let mut got = std::vec![0u8; every.len()];
                    let rgb = PackedChannels::Rgb;
                    assert!(affine3_row(affine, rgb, rgb, n, &every, &mut got).is_some());
                    if let Some(i) =
                        (0..n).find(|&i| got[3 * i..3 * i + 3] != want[3 * i..3 * i + 3])
                    {
                        panic!(
                            "case {case} pixel {:?}: {:?} != {:?}",
                            &every[3 * i..3 * i + 3],
                            &got[3 * i..3 * i + 3],
                            &want[3 * i..3 * i + 3]
                        );
                    }
                    // Every layout pair at every width up to 70 and odd sizes.
                    for from in LAYOUTS {
                        for to in LAYOUTS {
                            for n in (0..=70).chain([95, 127, 128, 129, 257, 1283]) {
                                let src: Vec<u8> = (0..n * from.bytes_per_pixel())
                                    .map(|i| (i * 97 + n) as u8)
                                    .collect();
                                let base: Vec<u8> = (0..n * to.bytes_per_pixel() + 3)
                                    .map(|i| (i * 13) as u8)
                                    .collect();
                                let mut want = base.clone();
                                scalar(from, to, n, &src, &mut want, f);
                                let mut got = base.clone();
                                assert!(affine3_row(affine, from, to, n, &src, &mut got).is_some());
                                assert_eq!(got, want, "{from:?} -> {to:?} n {n} case {case}");
                            }
                        }
                    }
                }
            },
        );
    }

    #[test]
    fn rvv_luv_rows_match_scalar() {
        crate::accel::conform_all(
            &[
                ("eidos.color.rgb_to_luv", daedalus_accel::Backend::Rvv),
                ("eidos.color.luv_to_rgb", daedalus_accel::Backend::Rvv),
            ],
            || {
                if !eidos_frame::rvv::available() {
                    return;
                }
                // Each batch-sized grid of colours, then every layout pair
                // at every width up to 70 and odd sizes, both directions.
                let grid: Vec<u8> = (0u32..1 << 24)
                    .step_by(211)
                    .flat_map(|v| [(v >> 16) as u8, (v >> 8) as u8, v as u8])
                    .collect();
                let count = grid.len() / 3;
                for to_luv in [true, false] {
                    let f = |p: Rgb8| {
                        if to_luv {
                            rgb_to_encoded_luv(p)
                        } else {
                            encoded_luv_to_rgb(p.r, p.g, p.b)
                        }
                    };
                    let row = if to_luv {
                        rgb_to_luv_row
                    } else {
                        luv_to_rgb_row
                    };
                    let mut want = std::vec![0u8; grid.len()];
                    scalar(
                        PackedChannels::Rgb,
                        PackedChannels::Rgb,
                        count,
                        &grid,
                        &mut want,
                        f,
                    );
                    let mut got = std::vec![0u8; grid.len()];
                    assert!(
                        row(
                            PackedChannels::Rgb,
                            PackedChannels::Rgb,
                            count,
                            &grid,
                            &mut got
                        )
                        .is_some()
                    );
                    if let Some(i) =
                        (0..count).find(|&i| got[3 * i..3 * i + 3] != want[3 * i..3 * i + 3])
                    {
                        panic!(
                            "to_luv {to_luv} pixel {:?}: {:?} != {:?}",
                            &grid[3 * i..3 * i + 3],
                            &got[3 * i..3 * i + 3],
                            &want[3 * i..3 * i + 3]
                        );
                    }
                    for from in LAYOUTS {
                        for to in LAYOUTS {
                            for n in (0..=70).chain([95, 127, 128, 129, 257, 1283]) {
                                let src: Vec<u8> = (0..n * from.bytes_per_pixel())
                                    .map(|i| (i * 97 + n) as u8)
                                    .collect();
                                let base: Vec<u8> = (0..n * to.bytes_per_pixel() + 3)
                                    .map(|i| (i * 13) as u8)
                                    .collect();
                                let mut want = base.clone();
                                scalar(from, to, n, &src, &mut want, f);
                                let mut got = base.clone();
                                assert!(row(from, to, n, &src, &mut got).is_some());
                                assert_eq!(got, want, "{from:?} -> {to:?} n {n} to_luv {to_luv}");
                            }
                        }
                    }
                }
            },
        );
    }
}
