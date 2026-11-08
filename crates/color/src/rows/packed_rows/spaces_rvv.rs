#![allow(unsafe_code)]
#![allow(unsafe_op_in_unsafe_fn)]

//! The HLS rows (`super::opencv_space_rows`) on riscv64 in RVV 1.0 (inline
//! assembly in `.option arch, +v`, the V bit read from `AT_HWCAP` by
//! `eidos_frame::rvv`; without V the scalar rows run). Written, untested on
//! board.
//!
//! Pixels are `f32` lanes: the channels deinterleave with segment loads
//! (alpha copied, or 255 from a three-byte source, as the scalar walkers
//! do), every operation is the scalar one in its order (unfused products
//! and sums, IEEE division), the branches become compares and merges, and
//! the results round half to even (`vfcvt` under the default rounding mode)
//! and saturate, so every pixel is the scalar pixel. L*u*v* stays scalar
//! (`cbrt`).

use core::arch::asm;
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

/// `rgb_to_luv_row`: scalar (`cbrt`).
pub(super) fn rgb_to_luv_row(
    _: PackedChannels,
    _: PackedChannels,
    _: usize,
    _: &[u8],
    _: &mut [u8],
) -> Option<CvBackendKind> {
    None
}

/// `luv_to_rgb_row`: scalar.
pub(super) fn luv_to_rgb_row(
    _: PackedChannels,
    _: PackedChannels,
    _: usize,
    _: &[u8],
    _: &mut [u8],
) -> Option<CvBackendKind> {
    None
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Rgb8;
    use crate::rows::color_math::{encoded_hls_to_rgb, rgb_to_encoded_hls};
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
}
