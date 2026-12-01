//! Multi-level 2x box-downscaled luma pyramids over Styx `FrameLease`s (A10).

use crate::BayerPattern;
use crate::rgb565::rgb565_to_luma_u8;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    EidosError, EidosResult, FOURCC_RGB565, FOURCC_RGB565_BE, FourCc, FrameLease, FrameLeaseCompat,
    FrameMutability, FrameRef, MediaFormat, Resolution, allocate_host_frame, box2_row, box4_row,
};

/// Single-plane pixel format supported by zero-copy direct luma ingest across
/// box downscaling, fused adaptive thresholding, temporal change cues, and
/// fiducial decode/sub-pixel edge refinement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DirectLumaFormat {
    /// 1 byte/pixel native luma (`R8`, `GREY`, `NV12`/`NV21`/`I420`/`YV12` Y plane).
    Plane1Bpp,
    /// 1 byte/pixel raw Bayer8 CFA (`RGGB`, `BGGR`, `GRBG`, `GBRG`, `BA81`),
    /// where every aligned 2×2 cell holds `R + 2G + B`.
    Bayer8,
    /// 2 bytes/pixel packed 4:2:2 YUV with luma in the even bytes (`YUYV`, `YVYU`).
    Yuyv,
    /// 2 bytes/pixel packed 4:2:2 YUV with luma in the odd bytes (`UYVY`, `VYUY`).
    Uyvy,
    /// 2 bytes/pixel packed little-endian RGB565 (`FOURCC_RGB565`, `[lo, hi]`).
    Rgb565Le,
    /// 2 bytes/pixel packed big-endian RGB565 (`FOURCC_RGB565_BE`, `[hi, lo]`).
    Rgb565Be,
}

impl DirectLumaFormat {
    /// Classifies `code` if it supports zero-copy direct luma ingest.
    #[inline]
    pub fn from_fourcc(code: FourCc) -> Option<Self> {
        if code.has_luma_plane() {
            Some(Self::Plane1Bpp)
        } else if BayerPattern::from_fourcc(code).is_some() {
            Some(Self::Bayer8)
        } else if matches!(code, FourCc::YUYV | FourCc::YVYU) {
            Some(Self::Yuyv)
        } else if matches!(code, FourCc::UYVY | FourCc::VYUY) {
            Some(Self::Uyvy)
        } else if code == FOURCC_RGB565 {
            Some(Self::Rgb565Le)
        } else if code == FOURCC_RGB565_BE {
            Some(Self::Rgb565Be)
        } else {
            None
        }
    }

    /// Classifies `frame`'s pixel format for zero-copy direct luma ingest.
    #[inline]
    pub fn from_frame<'a>(frame: impl Into<FrameRef<'a>>) -> Option<Self> {
        Self::from_fourcc(frame.into().format().code)
    }

    /// Bytes per pixel in plane 0 (`1` for luma/Bayer8, `2` for YUYV/UYVY/RGB565).
    #[inline(always)]
    pub const fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Plane1Bpp | Self::Bayer8 => 1,
            Self::Yuyv | Self::Uyvy | Self::Rgb565Le | Self::Rgb565Be => 2,
        }
    }

    /// Reads the 8-bit luma of pixel `x` from a plane-0 row slice `row` in `self`
    /// format (`Plane1Bpp` / `Yuyv` / `Uyvy` / `Rgb565Le` / `Rgb565Be`).
    /// For `Bayer8`, returns the raw CFA sample at `x`.
    #[inline(always)]
    pub fn sample_row_u8(self, row: &[u8], x: usize) -> u8 {
        match self {
            Self::Plane1Bpp | Self::Bayer8 => row[x],
            Self::Yuyv => row[x * 2],
            Self::Uyvy => row[x * 2 + 1],
            Self::Rgb565Le => rgb565_to_luma_u8(u16::from_le_bytes([row[x * 2], row[x * 2 + 1]])),
            Self::Rgb565Be => rgb565_to_luma_u8(u16::from_be_bytes([row[x * 2], row[x * 2 + 1]])),
        }
    }
}

/// Whether `src` supports zero-copy 2×2 / 4×4 box downscaling directly into
/// grayscale luma without an intermediate conversion buffer: native luma
/// (`R8`, `GREY`, `NV12`/etc.), raw Bayer8 CFA (`RGGB`/`BGGR`/`GRBG`/`GBRG`/`BA81`),
/// packed 4:2:2 YUV (`YUYV`/`YVYU`/`UYVY`/`VYUY`), or packed 16-bit RGB565
/// (`FOURCC_RGB565` / `FOURCC_RGB565_BE`).
#[inline]
pub fn is_box_downscale_luma_source<'a>(src: impl Into<FrameRef<'a>>) -> bool {
    DirectLumaFormat::from_frame(src).is_some()
}

/// 2×2 box downscale row kernel with aligned-`u32` native `lw`/`sw` loads and
/// stores on strict-alignment 32-bit MCUs (`riscv32`, `xtensa`, `thumbv7em`)
/// whenever `top`, `bottom`, and `dst` are 4-byte aligned.
#[inline]
pub fn box2_row_aligned(top: &[u8], bottom: &[u8], dst: &mut [u8], width: usize) {
    #[cfg(any(
        test,
        all(
            target_pointer_width = "32",
            not(all(target_arch = "arm", target_os = "linux"))
        )
    ))]
    #[allow(unsafe_code)]
    {
        let word_count = width / 4;
        if word_count > 0
            && (top.as_ptr() as usize) & 3 == 0
            && (bottom.as_ptr() as usize) & 3 == 0
            && (dst.as_ptr() as usize) & 3 == 0
            && top.len() >= width * 2
            && bottom.len() >= width * 2
            && dst.len() >= width
        {
            let aligned_px = word_count * 4;
            let aligned_src = aligned_px * 2;
            // SAFETY: Pointers are verified 4-byte aligned above, lengths are exact
            // multiples of 4 bytes within slice bounds, and `u32` has no invalid
            // bit patterns.
            let t_u32 =
                unsafe { core::slice::from_raw_parts(top.as_ptr().cast::<u32>(), word_count * 2) };
            let b_u32 = unsafe {
                core::slice::from_raw_parts(bottom.as_ptr().cast::<u32>(), word_count * 2)
            };
            let d_u32 = unsafe {
                core::slice::from_raw_parts_mut(dst.as_mut_ptr().cast::<u32>(), word_count)
            };
            #[cfg(all(
                target_pointer_width = "32",
                not(all(target_arch = "arm", target_os = "linux"))
            ))]
            {
                eidos_core::box2_row_u32(t_u32, b_u32, d_u32);
                let rem = width - aligned_px;
                if rem > 0 {
                    eidos_core::box2_row_swar32(
                        &top[aligned_src..],
                        &bottom[aligned_src..],
                        &mut dst[aligned_px..],
                        rem,
                    );
                }
                return;
            }
            #[cfg(not(all(
                target_pointer_width = "32",
                not(all(target_arch = "arm", target_os = "linux"))
            )))]
            let _ = (aligned_src, t_u32, b_u32, d_u32);
        }
    }
    box2_row(top, bottom, dst, width);
}

/// 4×4 box downscale row kernel with aligned-`u32` native `lw`/`sw` loads and
/// stores on strict-alignment 32-bit MCUs (`riscv32`, `xtensa`, `thumbv7em`)
/// whenever `r0..r3` and `dst` are 4-byte aligned.
#[inline]
pub fn box4_row_aligned(r0: &[u8], r1: &[u8], r2: &[u8], r3: &[u8], dst: &mut [u8], width: usize) {
    #[cfg(all(
        target_pointer_width = "32",
        not(all(target_arch = "arm", target_os = "linux"))
    ))]
    #[allow(unsafe_code)]
    {
        let word_count = width / 4;
        let span = width * 4;
        if word_count > 0
            && (r0.as_ptr() as usize) & 3 == 0
            && (r1.as_ptr() as usize) & 3 == 0
            && (r2.as_ptr() as usize) & 3 == 0
            && (r3.as_ptr() as usize) & 3 == 0
            && (dst.as_ptr() as usize) & 3 == 0
            && r0.len() >= span
            && r1.len() >= span
            && r2.len() >= span
            && r3.len() >= span
            && dst.len() >= width
        {
            let aligned_px = word_count * 4;
            let aligned_src = aligned_px * 4;
            // SAFETY: All 5 row pointers are verified 4-byte aligned above, lengths
            // are exact multiples of 4 bytes within slice bounds, and `u32` has no
            // invalid bit patterns.
            let src_words = word_count * 4;
            let w0 = unsafe { core::slice::from_raw_parts(r0.as_ptr().cast::<u32>(), src_words) };
            let w1 = unsafe { core::slice::from_raw_parts(r1.as_ptr().cast::<u32>(), src_words) };
            let w2 = unsafe { core::slice::from_raw_parts(r2.as_ptr().cast::<u32>(), src_words) };
            let w3 = unsafe { core::slice::from_raw_parts(r3.as_ptr().cast::<u32>(), src_words) };
            let wd = unsafe {
                core::slice::from_raw_parts_mut(dst.as_mut_ptr().cast::<u32>(), word_count)
            };
            eidos_core::box4_row_u32(w0, w1, w2, w3, wd);
            let rem = width - aligned_px;
            if rem > 0 {
                eidos_core::box4_row_swar32(
                    &r0[aligned_src..],
                    &r1[aligned_src..],
                    &r2[aligned_src..],
                    &r3[aligned_src..],
                    &mut dst[aligned_px..],
                    rem,
                );
            }
            return;
        }
    }
    box4_row(r0, r1, r2, r3, dst, width);
}

#[cold]
#[inline(never)]
fn box2_yuv422_tail<const OFF: usize>(
    top: &[u8],
    bottom: &[u8],
    dst: &mut [u8],
    done: usize,
    width: usize,
) {
    let need = width * 4;
    for ((t, b), out) in top[done * 4..need]
        .chunks_exact(4)
        .zip(bottom[done * 4..need].chunks_exact(4))
        .zip(dst[done..width].iter_mut())
    {
        let sum =
            u16::from(t[OFF]) + u16::from(t[OFF + 2]) + u16::from(b[OFF]) + u16::from(b[OFF + 2]);
        *out = ((sum + 2) >> 2) as u8;
    }
}

#[cold]
#[inline(never)]
fn box2_rgb565_row<const BE: bool>(top: &[u8], bottom: &[u8], dst: &mut [u8], width: usize) {
    let word_count = width / 4;
    let aligned_px = word_count * 4;
    let aligned_src = aligned_px * 4;
    let done = if word_count > 0
        && (top.as_ptr() as usize) & 3 == 0
        && (bottom.as_ptr() as usize) & 3 == 0
        && (dst.as_ptr() as usize) & 3 == 0
        && top.len() >= aligned_src
        && bottom.len() >= aligned_src
        && dst.len() >= aligned_px
    {
        #[allow(unsafe_code)]
        // SAFETY: All 3 row pointers are verified 4-byte aligned above and
        // lengths are exact multiples of 4 bytes within slice bounds.
        let (wt, wb, wd) = unsafe {
            (
                core::slice::from_raw_parts(top.as_ptr().cast::<u32>(), word_count * 4),
                core::slice::from_raw_parts(bottom.as_ptr().cast::<u32>(), word_count * 4),
                core::slice::from_raw_parts_mut(dst.as_mut_ptr().cast::<u32>(), word_count),
            )
        };
        #[inline(always)]
        fn rgb565_pair_avg<const BIG: bool>(tw: u32, bw: u32) -> u32 {
            let mut t = u32::from_le(tw);
            let mut b = u32::from_le(bw);
            if BIG {
                t = ((t & 0xFF00_FF00) >> 8) | ((t & 0x00FF_00FF) << 8);
                b = ((b & 0xFF00_FF00) >> 8) | ((b & 0x00FF_00FF) << 8);
            }
            // Dual-lane 16-bit SWAR luma: lane max 62*79 + 126*76 + 62*30 = 16_334 <= 65_535.
            let r = ((t >> 11) & 0x001F_001F) + ((b >> 11) & 0x001F_001F);
            let g = ((t >> 5) & 0x003F_003F) + ((b >> 5) & 0x003F_003F);
            let bl = (t & 0x001F_001F) + (b & 0x001F_001F);
            let l = r * 79 + g * 76 + bl * 30;
            (((l & 0xFFFF) + (l >> 16) + 64) >> 7) & 0xFF
        }
        for ((d, ct), cb) in wd
            .iter_mut()
            .zip(wt.chunks_exact(4))
            .zip(wb.chunks_exact(4))
        {
            let p0 = rgb565_pair_avg::<BE>(ct[0], cb[0]);
            let p1 = rgb565_pair_avg::<BE>(ct[1], cb[1]);
            let p2 = rgb565_pair_avg::<BE>(ct[2], cb[2]);
            let p3 = rgb565_pair_avg::<BE>(ct[3], cb[3]);
            *d = (p0 | (p1 << 8) | (p2 << 16) | (p3 << 24)).to_le();
        }
        aligned_px
    } else {
        0
    };
    if done < width {
        let need = width * 4;
        for ((t, b), out) in top[done * 4..need]
            .chunks_exact(4)
            .zip(bottom[done * 4..need].chunks_exact(4))
            .zip(dst[done..width].iter_mut())
        {
            let (p00, p01, p10, p11) = if BE {
                (
                    u16::from_be_bytes([t[0], t[1]]),
                    u16::from_be_bytes([t[2], t[3]]),
                    u16::from_be_bytes([b[0], b[1]]),
                    u16::from_be_bytes([b[2], b[3]]),
                )
            } else {
                (
                    u16::from_le_bytes([t[0], t[1]]),
                    u16::from_le_bytes([t[2], t[3]]),
                    u16::from_le_bytes([b[0], b[1]]),
                    u16::from_le_bytes([b[2], b[3]]),
                )
            };
            let rs = u32::from(p00 >> 11)
                + u32::from(p01 >> 11)
                + u32::from(p10 >> 11)
                + u32::from(p11 >> 11);
            let gs = u32::from((p00 >> 5) & 0x3F)
                + u32::from((p01 >> 5) & 0x3F)
                + u32::from((p10 >> 5) & 0x3F)
                + u32::from((p11 >> 5) & 0x3F);
            let bs = u32::from(p00 & 0x1F)
                + u32::from(p01 & 0x1F)
                + u32::from(p10 & 0x1F)
                + u32::from(p11 & 0x1F);
            *out = ((rs * 79 + gs * 76 + bs * 30 + 64) >> 7) as u8;
        }
    }
}

/// 2×2 box downscale row kernel directly from any [`DirectLumaFormat`]
/// (`Plane1Bpp`, `Bayer8`, `Yuyv`, `Uyvy`, `Rgb565Le`, `Rgb565Be`) into `dst[..width]`.
///
/// Uses aligned 32-bit SWAR loads/stores (`lw`/`sw`, 2 source pixels per `u32`,
/// 4 output bytes per `u32`) whenever row slices are 4-byte aligned, falling
/// back cleanly to byte-level loops for unaligned or trailing pixels.
///
/// `top` and `bottom` must have at least `width * 2 * fmt.bytes_per_pixel()` bytes.
#[cfg_attr(target_pointer_width = "32", inline(never))]
pub fn box2_row_direct(
    fmt: DirectLumaFormat,
    top: &[u8],
    bottom: &[u8],
    dst: &mut [u8],
    width: usize,
) {
    #[inline(always)]
    fn box2_yuv422_swar<const SHIFT: u32>(
        top: &[u8],
        bottom: &[u8],
        dst: &mut [u8],
        width: usize,
    ) -> usize {
        let word_count = width / 4;
        let aligned_px = word_count * 4;
        let aligned_src = aligned_px * 4;
        if word_count == 0
            || (top.as_ptr() as usize) & 3 != 0
            || (bottom.as_ptr() as usize) & 3 != 0
            || (dst.as_ptr() as usize) & 3 != 0
            || top.len() < aligned_src
            || bottom.len() < aligned_src
            || dst.len() < aligned_px
        {
            return 0;
        }
        #[inline(always)]
        fn ypair<const S: u32>(tw: u32, bw: u32) -> u32 {
            let t = (u32::from_le(tw) >> S) & 0x00FF_00FF;
            let b = (u32::from_le(bw) >> S) & 0x00FF_00FF;
            let s = t + b;
            // High 16 bits hold `(s & 0xFFFF) + (s >> 16) + 2 <= 1022` with zero
            // carry from low 16 bits, so `>> 18` yields `0..=255` with upper bits zero.
            s.wrapping_add(s << 16).wrapping_add(0x0002_0000) >> 18
        }
        #[allow(unsafe_code)]
        // SAFETY: All 3 row pointers are verified 4-byte aligned above and
        // cover `word_count * 4` source words and `word_count` output words.
        unsafe {
            let mut pt = top.as_ptr().cast::<u32>();
            let mut pb = bottom.as_ptr().cast::<u32>();
            let mut pd = dst.as_mut_ptr().cast::<u32>();
            let pd_end = pd.add(word_count);
            while pd < pd_end {
                let p0 = ypair::<SHIFT>(*pt, *pb);
                let p1 = ypair::<SHIFT>(*pt.add(1), *pb.add(1));
                let p2 = ypair::<SHIFT>(*pt.add(2), *pb.add(2));
                let p3 = ypair::<SHIFT>(*pt.add(3), *pb.add(3));
                *pd = (p0 | (p1 << 8) | (p2 << 16) | (p3 << 24)).to_le();
                pt = pt.add(4);
                pb = pb.add(4);
                pd = pd.add(1);
            }
        }
        aligned_px
    }

    match fmt {
        DirectLumaFormat::Plane1Bpp | DirectLumaFormat::Bayer8 => {
            box2_row_aligned(top, bottom, dst, width);
        }
        DirectLumaFormat::Yuyv => {
            let done = box2_yuv422_swar::<0>(top, bottom, dst, width);
            if done < width {
                box2_yuv422_tail::<0>(top, bottom, dst, done, width);
            }
        }
        DirectLumaFormat::Uyvy => {
            let done = box2_yuv422_swar::<8>(top, bottom, dst, width);
            if done < width {
                box2_yuv422_tail::<1>(top, bottom, dst, done, width);
            }
        }
        DirectLumaFormat::Rgb565Le => {
            box2_rgb565_row::<false>(top, bottom, dst, width);
        }
        DirectLumaFormat::Rgb565Be => {
            box2_rgb565_row::<true>(top, bottom, dst, width);
        }
    }
}

#[cold]
#[inline(never)]
fn box4_yuv422_tail<const OFF: usize>(
    r0: &[u8],
    r1: &[u8],
    r2: &[u8],
    r3: &[u8],
    dst: &mut [u8],
    done: usize,
    width: usize,
) {
    let need = width * 8;
    let row_sum = |r: &[u8]| -> u16 {
        u16::from(r[OFF]) + u16::from(r[OFF + 2]) + u16::from(r[OFF + 4]) + u16::from(r[OFF + 6])
    };
    for ((((a, b), c), d), out) in r0[done * 8..need]
        .chunks_exact(8)
        .zip(r1[done * 8..need].chunks_exact(8))
        .zip(r2[done * 8..need].chunks_exact(8))
        .zip(r3[done * 8..need].chunks_exact(8))
        .zip(dst[done..width].iter_mut())
    {
        let sum = row_sum(a) + row_sum(b) + row_sum(c) + row_sum(d);
        *out = ((sum + 8) >> 4) as u8;
    }
}

#[cold]
#[inline(never)]
fn box4_rgb565_row<const BE: bool>(
    r0: &[u8],
    r1: &[u8],
    r2: &[u8],
    r3: &[u8],
    dst: &mut [u8],
    width: usize,
) {
    let word_count = width / 4;
    let aligned_px = word_count * 4;
    let aligned_src = aligned_px * 8;
    let done = if word_count > 0
        && (r0.as_ptr() as usize) & 3 == 0
        && (r1.as_ptr() as usize) & 3 == 0
        && (r2.as_ptr() as usize) & 3 == 0
        && (r3.as_ptr() as usize) & 3 == 0
        && (dst.as_ptr() as usize) & 3 == 0
        && r0.len() >= aligned_src
        && r1.len() >= aligned_src
        && r2.len() >= aligned_src
        && r3.len() >= aligned_src
        && dst.len() >= aligned_px
    {
        #[allow(unsafe_code)]
        // SAFETY: All 5 row pointers are verified 4-byte aligned above and
        // lengths are exact multiples of 4 bytes within slice bounds.
        let (w0, w1, w2, w3, wd) = unsafe {
            let src_words = word_count * 8;
            (
                core::slice::from_raw_parts(r0.as_ptr().cast::<u32>(), src_words),
                core::slice::from_raw_parts(r1.as_ptr().cast::<u32>(), src_words),
                core::slice::from_raw_parts(r2.as_ptr().cast::<u32>(), src_words),
                core::slice::from_raw_parts(r3.as_ptr().cast::<u32>(), src_words),
                core::slice::from_raw_parts_mut(dst.as_mut_ptr().cast::<u32>(), word_count),
            )
        };
        #[inline(always)]
        fn rgb4<const BIG: bool>(c0: &[u32], c1: &[u32], c2: &[u32], c3: &[u32], k: usize) -> u32 {
            let mut r = 0u32;
            let mut g = 0u32;
            let mut b = 0u32;
            for raw in [
                c0[k],
                c0[k + 1],
                c1[k],
                c1[k + 1],
                c2[k],
                c2[k + 1],
                c3[k],
                c3[k + 1],
            ] {
                let mut w = u32::from_le(raw);
                if BIG {
                    w = ((w & 0xFF00_FF00) >> 8) | ((w & 0x00FF_00FF) << 8);
                }
                r += (w >> 11) & 0x001F_001F;
                g += (w >> 5) & 0x003F_003F;
                b += w & 0x001F_001F;
            }
            // Dual-lane 16-bit SWAR luma: lane max 248*79 + 504*76 + 248*30 = 65_336 <= 65_535.
            let l = r * 79 + g * 76 + b * 30;
            (((l & 0xFFFF) + (l >> 16) + 256) >> 9) & 0xFF
        }
        for ((((d, c0), c1), c2), c3) in wd
            .iter_mut()
            .zip(w0.chunks_exact(8))
            .zip(w1.chunks_exact(8))
            .zip(w2.chunks_exact(8))
            .zip(w3.chunks_exact(8))
        {
            let p0 = rgb4::<BE>(c0, c1, c2, c3, 0);
            let p1 = rgb4::<BE>(c0, c1, c2, c3, 2);
            let p2 = rgb4::<BE>(c0, c1, c2, c3, 4);
            let p3 = rgb4::<BE>(c0, c1, c2, c3, 6);
            *d = (p0 | (p1 << 8) | (p2 << 16) | (p3 << 24)).to_le();
        }
        aligned_px
    } else {
        0
    };
    if done < width {
        let need = width * 8;
        let acc_row = |r: &[u8], rs: &mut u32, gs: &mut u32, bs: &mut u32| {
            let pixels = if BE {
                [
                    u16::from_be_bytes([r[0], r[1]]),
                    u16::from_be_bytes([r[2], r[3]]),
                    u16::from_be_bytes([r[4], r[5]]),
                    u16::from_be_bytes([r[6], r[7]]),
                ]
            } else {
                [
                    u16::from_le_bytes([r[0], r[1]]),
                    u16::from_le_bytes([r[2], r[3]]),
                    u16::from_le_bytes([r[4], r[5]]),
                    u16::from_le_bytes([r[6], r[7]]),
                ]
            };
            for px in pixels {
                *rs += u32::from(px >> 11);
                *gs += u32::from((px >> 5) & 0x3F);
                *bs += u32::from(px & 0x1F);
            }
        };
        for ((((a, b), c), d), out) in r0[done * 8..need]
            .chunks_exact(8)
            .zip(r1[done * 8..need].chunks_exact(8))
            .zip(r2[done * 8..need].chunks_exact(8))
            .zip(r3[done * 8..need].chunks_exact(8))
            .zip(dst[done..width].iter_mut())
        {
            let (mut rs, mut gs, mut bs) = (0u32, 0u32, 0u32);
            acc_row(a, &mut rs, &mut gs, &mut bs);
            acc_row(b, &mut rs, &mut gs, &mut bs);
            acc_row(c, &mut rs, &mut gs, &mut bs);
            acc_row(d, &mut rs, &mut gs, &mut bs);
            *out = ((rs * 79 + gs * 76 + bs * 30 + 256) >> 9) as u8;
        }
    }
}

/// 4×4 box downscale row kernel directly from any [`DirectLumaFormat`]
/// (`Plane1Bpp`, `Bayer8`, `Yuyv`, `Uyvy`, `Rgb565Le`, `Rgb565Be`) into `dst[..width]`.
///
/// Uses aligned 32-bit SWAR loads/stores (`lw`/`sw`, 2 source pixels per `u32`,
/// 4 output bytes per `u32`) whenever row slices are 4-byte aligned, summing
/// 16 packed RGB565 channels in parallel before a single luma multiply.
///
/// `r0..r3` must each have at least `width * 4 * fmt.bytes_per_pixel()` bytes.
#[cfg_attr(target_pointer_width = "32", inline(never))]
pub fn box4_row_direct(
    fmt: DirectLumaFormat,
    r0: &[u8],
    r1: &[u8],
    r2: &[u8],
    r3: &[u8],
    dst: &mut [u8],
    width: usize,
) {
    #[inline(always)]
    fn box4_yuv422_swar<const SHIFT: u32>(
        r0: &[u8],
        r1: &[u8],
        r2: &[u8],
        r3: &[u8],
        dst: &mut [u8],
        width: usize,
    ) -> usize {
        let word_count = width / 4;
        let aligned_px = word_count * 4;
        let aligned_src = aligned_px * 8;
        if word_count == 0
            || (r0.as_ptr() as usize) & 3 != 0
            || (r1.as_ptr() as usize) & 3 != 0
            || (r2.as_ptr() as usize) & 3 != 0
            || (r3.as_ptr() as usize) & 3 != 0
            || (dst.as_ptr() as usize) & 3 != 0
            || r0.len() < aligned_src
            || r1.len() < aligned_src
            || r2.len() < aligned_src
            || r3.len() < aligned_src
            || dst.len() < aligned_px
        {
            return 0;
        }
        #[inline(always)]
        #[allow(unsafe_code)]
        unsafe fn y4_ptr<const S: u32>(
            p0: *const u32,
            p1: *const u32,
            p2: *const u32,
            p3: *const u32,
            k: usize,
        ) -> u32 {
            // SAFETY: Caller guarantees `p0..p3` each cover at least `k + 2` words.
            let s = unsafe {
                ((u32::from_le(*p0.add(k)) >> S) & 0x00FF_00FF)
                    + ((u32::from_le(*p0.add(k + 1)) >> S) & 0x00FF_00FF)
                    + ((u32::from_le(*p1.add(k)) >> S) & 0x00FF_00FF)
                    + ((u32::from_le(*p1.add(k + 1)) >> S) & 0x00FF_00FF)
                    + ((u32::from_le(*p2.add(k)) >> S) & 0x00FF_00FF)
                    + ((u32::from_le(*p2.add(k + 1)) >> S) & 0x00FF_00FF)
                    + ((u32::from_le(*p3.add(k)) >> S) & 0x00FF_00FF)
                    + ((u32::from_le(*p3.add(k + 1)) >> S) & 0x00FF_00FF)
            };
            // High 16 bits hold `(s & 0xFFFF) + (s >> 16) + 8 <= 4088` with zero
            // carry from low 16 bits, so `>> 20` yields `0..=255` with upper bits zero.
            s.wrapping_add(s << 16).wrapping_add(0x0008_0000) >> 20
        }
        #[allow(unsafe_code)]
        // SAFETY: All 5 row pointers are verified 4-byte aligned above and cover
        // `word_count * 8` source words and `word_count` output words.
        unsafe {
            let mut p0 = r0.as_ptr().cast::<u32>();
            let mut p1 = r1.as_ptr().cast::<u32>();
            let mut p2 = r2.as_ptr().cast::<u32>();
            let mut p3 = r3.as_ptr().cast::<u32>();
            let mut pd = dst.as_mut_ptr().cast::<u32>();
            let pd_end = pd.add(word_count);
            while pd < pd_end {
                let q0 = y4_ptr::<SHIFT>(p0, p1, p2, p3, 0);
                let q1 = y4_ptr::<SHIFT>(p0, p1, p2, p3, 2);
                let q2 = y4_ptr::<SHIFT>(p0, p1, p2, p3, 4);
                let q3 = y4_ptr::<SHIFT>(p0, p1, p2, p3, 6);
                *pd = (q0 | (q1 << 8) | (q2 << 16) | (q3 << 24)).to_le();
                p0 = p0.add(8);
                p1 = p1.add(8);
                p2 = p2.add(8);
                p3 = p3.add(8);
                pd = pd.add(1);
            }
        }
        aligned_px
    }

    match fmt {
        DirectLumaFormat::Plane1Bpp | DirectLumaFormat::Bayer8 => {
            box4_row_aligned(r0, r1, r2, r3, dst, width);
        }
        DirectLumaFormat::Yuyv => {
            let done = box4_yuv422_swar::<0>(r0, r1, r2, r3, dst, width);
            if done < width {
                box4_yuv422_tail::<0>(r0, r1, r2, r3, dst, done, width);
            }
        }
        DirectLumaFormat::Uyvy => {
            let done = box4_yuv422_swar::<8>(r0, r1, r2, r3, dst, width);
            if done < width {
                box4_yuv422_tail::<1>(r0, r1, r2, r3, dst, done, width);
            }
        }
        DirectLumaFormat::Rgb565Le => {
            box4_rgb565_row::<false>(r0, r1, r2, r3, dst, width);
        }
        DirectLumaFormat::Rgb565Be => {
            box4_rgb565_row::<true>(r0, r1, r2, r3, dst, width);
        }
    }
}

/// 4-wide SWAR rounded average `(Ya_i + Yb_i + 1) >> 1` across four packed
/// 4:2:2 YUV words (`SHIFT == 0` for YUYV, `SHIFT == 8` for UYVY), packing all
/// four output luma bytes into one little-endian `u32` with zero inter-lane
/// borrow (`(a | b) - (((a ^ b) >> 1) & 0x7F7F_7F7F)`).
#[inline(always)]
fn avg4_yuv422_words<const SHIFT: u32>(w0: u32, w1: u32, w2: u32, w3: u32) -> u32 {
    let (w0, w1, w2, w3) = (
        u32::from_le(w0),
        u32::from_le(w1),
        u32::from_le(w2),
        u32::from_le(w3),
    );
    let (t01, t23) = if SHIFT == 8 {
        (
            ((w0 >> 8) & 0x00FF_00FF) | (w1 & 0xFF00_FF00),
            ((w2 >> 8) & 0x00FF_00FF) | (w3 & 0xFF00_FF00),
        )
    } else {
        (
            (w0 & 0x00FF_00FF) | ((w1 & 0x00FF_00FF) << 8),
            (w2 & 0x00FF_00FF) | ((w3 & 0x00FF_00FF) << 8),
        )
    };
    let a = (t01 & 0x0000_FFFF) | (t23 << 16);
    let b = (t01 >> 16) | (t23 & 0xFFFF_0000);
    (a | b).wrapping_sub(((a ^ b) >> 1) & 0x7F7F_7F7F).to_le()
}

/// Bandwidth-reduced 4× coarse downscale row kernel directly from any
/// [`DirectLumaFormat`] into `dst[..width]` for fast discovery strips and
/// dense-board fallback (`shift == 2`, e.g., `1280×960 -> 320×240`).
///
/// - For 2-bpp formats (`Yuyv`, `Uyvy`, `Rgb565Le`, `Rgb565Be`), averages 4
///   horizontal pixels on `r0` alone (typically source row `4*y + 2`, ignoring
///   `r1` so only 25% of source rows — 4× less external RAM bandwidth — are
///   read).
/// - For 1-bpp formats (`Plane1Bpp`, `Bayer8`), averages an aligned 4×2 pixel
///   pair across `r0` and `r1` (typically source rows `4*y + 2` and `4*y + 3`,
///   preserving exact `R + 2G + B` balance on Bayer8 with zero CFA ripple while
///   reading 50% of source rows).
///
/// Uses aligned 32-bit SWAR loads/stores (`lw`/`sw`, 4 output bytes per `u32`)
/// whenever row slices are 4-byte aligned, with bit-exact scalar tail handling.
///
/// `r0` (and `r1` for 1-bpp formats) must each have at least
/// `width * 4 * fmt.bytes_per_pixel()` bytes.
#[cfg_attr(target_pointer_width = "32", inline(never))]
pub fn box4_coarse_row_direct(
    fmt: DirectLumaFormat,
    r0: &[u8],
    r1: &[u8],
    dst: &mut [u8],
    width: usize,
) {
    #[inline(always)]
    fn box4_1bpp_2row_swar(r0: &[u8], r1: &[u8], dst: &mut [u8], width: usize) -> usize {
        let word_count = width / 4;
        let aligned_px = word_count * 4;
        let aligned_src = aligned_px * 4;
        if word_count == 0
            || (r0.as_ptr() as usize) & 3 != 0
            || (r1.as_ptr() as usize) & 3 != 0
            || (dst.as_ptr() as usize) & 3 != 0
            || r0.len() < aligned_src
            || r1.len() < aligned_src
            || dst.len() < aligned_px
        {
            return 0;
        }
        #[allow(unsafe_code)]
        // SAFETY: All 3 row pointers are verified 4-byte aligned above and
        // lengths are exact multiples of 4 bytes within slice bounds.
        let (w0, w1, wd) = unsafe {
            (
                core::slice::from_raw_parts(r0.as_ptr().cast::<u32>(), word_count * 4),
                core::slice::from_raw_parts(r1.as_ptr().cast::<u32>(), word_count * 4),
                core::slice::from_raw_parts_mut(dst.as_mut_ptr().cast::<u32>(), word_count),
            )
        };
        #[inline(always)]
        fn avg8(a: u32, b: u32) -> u32 {
            let a = u32::from_le(a);
            let b = u32::from_le(b);
            let s = (a & 0x00FF_00FF)
                + ((a >> 8) & 0x00FF_00FF)
                + (b & 0x00FF_00FF)
                + ((b >> 8) & 0x00FF_00FF);
            s.wrapping_add(s << 16).wrapping_add(0x0004_0000) >> 19
        }
        for ((d, c0), c1) in wd
            .iter_mut()
            .zip(w0.chunks_exact(4))
            .zip(w1.chunks_exact(4))
        {
            let p0 = avg8(c0[0], c1[0]);
            let p1 = avg8(c0[1], c1[1]);
            let p2 = avg8(c0[2], c1[2]);
            let p3 = avg8(c0[3], c1[3]);
            *d = (p0 | (p1 << 8) | (p2 << 16) | (p3 << 24)).to_le();
        }
        aligned_px
    }

    #[inline(always)]
    fn box4_yuv422_1row_swar<const SHIFT: u32>(r0: &[u8], dst: &mut [u8], width: usize) -> usize {
        let word_count = width / 4;
        let aligned_px = word_count * 4;
        let aligned_src = aligned_px * 8;
        if word_count == 0
            || (r0.as_ptr() as usize) & 3 != 0
            || (dst.as_ptr() as usize) & 3 != 0
            || r0.len() < aligned_src
            || dst.len() < aligned_px
        {
            return 0;
        }
        #[allow(unsafe_code)]
        // SAFETY: Both row pointers are verified 4-byte aligned above and
        // lengths are exact multiples of 4 bytes within slice bounds.
        let (w0, wd) = unsafe {
            (
                core::slice::from_raw_parts(r0.as_ptr().cast::<u32>(), word_count * 8),
                core::slice::from_raw_parts_mut(dst.as_mut_ptr().cast::<u32>(), word_count),
            )
        };
        for (d, c0) in wd.iter_mut().zip(w0.chunks_exact(8)) {
            // Average center 2 of 4 pixels (`px 2, 3`) across 4 output pixels
            // simultaneously using 4-wide SWAR byte averaging.
            *d = avg4_yuv422_words::<SHIFT>(c0[1], c0[3], c0[5], c0[7]);
        }
        aligned_px
    }

    #[inline(always)]
    fn box4_rgb565_1row_swar<const BE: bool>(r0: &[u8], dst: &mut [u8], width: usize) -> usize {
        let word_count = width / 4;
        let aligned_px = word_count * 4;
        let aligned_src = aligned_px * 8;
        if word_count == 0
            || (r0.as_ptr() as usize) & 3 != 0
            || (dst.as_ptr() as usize) & 3 != 0
            || r0.len() < aligned_src
            || dst.len() < aligned_px
        {
            return 0;
        }
        #[allow(unsafe_code)]
        // SAFETY: Both row pointers are verified 4-byte aligned above and
        // lengths are exact multiples of 4 bytes within slice bounds.
        let (w0, wd) = unsafe {
            (
                core::slice::from_raw_parts(r0.as_ptr().cast::<u32>(), word_count * 8),
                core::slice::from_raw_parts_mut(dst.as_mut_ptr().cast::<u32>(), word_count),
            )
        };
        #[inline(always)]
        fn rgb4_1row<const BIG: bool>(c0: &[u32], k: usize) -> u32 {
            // Average center 2 of 4 RGB565 pixels (`px 2, 3`): 1 aligned `lw`.
            let mut w = u32::from_le(c0[k + 1]);
            if BIG {
                w = ((w & 0xFF00_FF00) >> 8) | ((w & 0x00FF_00FF) << 8);
            }
            let r = (w >> 11) & 0x001F_001F;
            let g = (w >> 5) & 0x003F_003F;
            let b = w & 0x001F_001F;
            let l = r * 79 + g * 76 + b * 30;
            (((l & 0xFFFF) + (l >> 16) + 32) >> 6) & 0xFF
        }
        for (d, c0) in wd.iter_mut().zip(w0.chunks_exact(8)) {
            let p0 = rgb4_1row::<BE>(c0, 0);
            let p1 = rgb4_1row::<BE>(c0, 2);
            let p2 = rgb4_1row::<BE>(c0, 4);
            let p3 = rgb4_1row::<BE>(c0, 6);
            *d = (p0 | (p1 << 8) | (p2 << 16) | (p3 << 24)).to_le();
        }
        aligned_px
    }

    #[inline(always)]
    fn box4_1bpp_1row_swar(r0: &[u8], dst: &mut [u8], width: usize) -> usize {
        let word_count = width / 4;
        let aligned_px = word_count * 4;
        let aligned_src = aligned_px * 4;
        if word_count == 0
            || (r0.as_ptr() as usize) & 3 != 0
            || (dst.as_ptr() as usize) & 3 != 0
            || r0.len() < aligned_src
            || dst.len() < aligned_px
        {
            return 0;
        }
        #[allow(unsafe_code)]
        // SAFETY: Both pointers are verified 4-byte aligned above and
        // lengths are exact multiples of 4 bytes within slice bounds.
        let (w0, wd) = unsafe {
            (
                core::slice::from_raw_parts(r0.as_ptr().cast::<u32>(), word_count * 4),
                core::slice::from_raw_parts_mut(dst.as_mut_ptr().cast::<u32>(), word_count),
            )
        };
        #[inline(always)]
        fn avg4(a: u32) -> u32 {
            let a = u32::from_le(a);
            let s = (a & 0x00FF_00FF) + ((a >> 8) & 0x00FF_00FF);
            s.wrapping_add(s << 16).wrapping_add(0x0002_0000) >> 18
        }
        for (d, c0) in wd.iter_mut().zip(w0.chunks_exact(4)) {
            let p0 = avg4(c0[0]);
            let p1 = avg4(c0[1]);
            let p2 = avg4(c0[2]);
            let p3 = avg4(c0[3]);
            *d = (p0 | (p1 << 8) | (p2 << 16) | (p3 << 24)).to_le();
        }
        aligned_px
    }

    match fmt {
        DirectLumaFormat::Plane1Bpp => {
            let done = box4_1bpp_1row_swar(r0, dst, width);
            if done < width {
                let need = width * 4;
                for (a, out) in r0[done * 4..need]
                    .chunks_exact(4)
                    .zip(dst[done..width].iter_mut())
                {
                    let sum = u16::from(a[0]) + u16::from(a[1]) + u16::from(a[2]) + u16::from(a[3]);
                    *out = ((sum + 2) >> 2) as u8;
                }
            }
        }
        DirectLumaFormat::Bayer8 => {
            let done = box4_1bpp_2row_swar(r0, r1, dst, width);
            if done < width {
                let need = width * 4;
                for ((a, b), out) in r0[done * 4..need]
                    .chunks_exact(4)
                    .zip(r1[done * 4..need].chunks_exact(4))
                    .zip(dst[done..width].iter_mut())
                {
                    let sum = u16::from(a[0])
                        + u16::from(a[1])
                        + u16::from(a[2])
                        + u16::from(a[3])
                        + u16::from(b[0])
                        + u16::from(b[1])
                        + u16::from(b[2])
                        + u16::from(b[3]);
                    *out = ((sum + 4) >> 3) as u8;
                }
            }
        }
        DirectLumaFormat::Yuyv => {
            let done = box4_yuv422_1row_swar::<0>(r0, dst, width);
            if done < width {
                let need = width * 8;
                for (a, out) in r0[done * 8..need]
                    .chunks_exact(8)
                    .zip(dst[done..width].iter_mut())
                {
                    let sum = u16::from(a[4]) + u16::from(a[6]);
                    *out = ((sum + 1) >> 1) as u8;
                }
            }
        }
        DirectLumaFormat::Uyvy => {
            let done = box4_yuv422_1row_swar::<8>(r0, dst, width);
            if done < width {
                let need = width * 8;
                for (a, out) in r0[done * 8..need]
                    .chunks_exact(8)
                    .zip(dst[done..width].iter_mut())
                {
                    let sum = u16::from(a[5]) + u16::from(a[7]);
                    *out = ((sum + 1) >> 1) as u8;
                }
            }
        }
        DirectLumaFormat::Rgb565Le => {
            let done = box4_rgb565_1row_swar::<false>(r0, dst, width);
            if done < width {
                let need = width * 8;
                for (a, out) in r0[done * 8..need]
                    .chunks_exact(8)
                    .zip(dst[done..width].iter_mut())
                {
                    let p0 = u16::from_le_bytes([a[4], a[5]]);
                    let p1 = u16::from_le_bytes([a[6], a[7]]);
                    let rs = u32::from(p0 >> 11) + u32::from(p1 >> 11);
                    let gs = u32::from((p0 >> 5) & 0x3F) + u32::from((p1 >> 5) & 0x3F);
                    let bs = u32::from(p0 & 0x1F) + u32::from(p1 & 0x1F);
                    *out = ((rs * 79 + gs * 76 + bs * 30 + 32) >> 6) as u8;
                }
            }
        }
        DirectLumaFormat::Rgb565Be => {
            let done = box4_rgb565_1row_swar::<true>(r0, dst, width);
            if done < width {
                let need = width * 8;
                for (a, out) in r0[done * 8..need]
                    .chunks_exact(8)
                    .zip(dst[done..width].iter_mut())
                {
                    let p0 = u16::from_be_bytes([a[4], a[5]]);
                    let p1 = u16::from_be_bytes([a[6], a[7]]);
                    let rs = u32::from(p0 >> 11) + u32::from(p1 >> 11);
                    let gs = u32::from((p0 >> 5) & 0x3F) + u32::from((p1 >> 5) & 0x3F);
                    let bs = u32::from(p0 & 0x1F) + u32::from(p1 & 0x1F);
                    *out = ((rs * 79 + gs * 76 + bs * 30 + 32) >> 6) as u8;
                }
            }
        }
    }
}

/// Bandwidth-reduced 8× coarse downscale row kernel directly from any
/// [`DirectLumaFormat`] into `dst[..width]` for coarse whole-frame tag
/// discovery (`shift == 3`, e.g., `1280×960 -> 160×120`).
///
/// - For 1-bpp formats (`Plane1Bpp`, `Bayer8`), averages an aligned 8×2 pixel
///   pair across `r0` and `r1` (typically source rows `8*y + 2` and `8*y + 3`,
///   preserving exact `R + 2G + B` balance on Bayer8 with zero CFA ripple while
///   reading only 25% of source rows).
/// - For 2-bpp formats (`Yuyv`, `Uyvy`, `Rgb565Le`, `Rgb565Be`), averages 8
///   horizontal pixels on `r0` alone (typically source row `8*y + 4`, ignoring
///   `r1` so only 12.5% of source rows are read from external RAM).
///
/// Uses aligned 32-bit SWAR loads/stores (`lw`/`sw`, 4 output bytes per `u32`)
/// whenever row slices are 4-byte aligned, with bit-exact scalar tail handling.
///
/// `r0` (and `r1` for 1-bpp formats) must each have at least
/// `width * 8 * fmt.bytes_per_pixel()` bytes.
#[cfg_attr(target_pointer_width = "32", inline(never))]
pub fn box8_coarse_row_direct(
    fmt: DirectLumaFormat,
    r0: &[u8],
    r1: &[u8],
    dst: &mut [u8],
    width: usize,
) {
    #[inline(always)]
    fn box8_1bpp_swar(r0: &[u8], r1: &[u8], dst: &mut [u8], width: usize) -> usize {
        let word_count = width / 4;
        let aligned_px = word_count * 4;
        let aligned_src = aligned_px * 8;
        if word_count == 0
            || (r0.as_ptr() as usize) & 3 != 0
            || (r1.as_ptr() as usize) & 3 != 0
            || (dst.as_ptr() as usize) & 3 != 0
            || r0.len() < aligned_src
            || r1.len() < aligned_src
            || dst.len() < aligned_px
        {
            return 0;
        }
        #[allow(unsafe_code)]
        // SAFETY: All 3 row pointers are verified 4-byte aligned above and
        // lengths are exact multiples of 4 bytes within slice bounds.
        let (w0, w1, wd) = unsafe {
            (
                core::slice::from_raw_parts(r0.as_ptr().cast::<u32>(), word_count * 8),
                core::slice::from_raw_parts(r1.as_ptr().cast::<u32>(), word_count * 8),
                core::slice::from_raw_parts_mut(dst.as_mut_ptr().cast::<u32>(), word_count),
            )
        };
        #[inline(always)]
        fn avg16(c0: &[u32], c1: &[u32], k: usize) -> u32 {
            let a0 = u32::from_le(c0[k]);
            let a1 = u32::from_le(c0[k + 1]);
            let b0 = u32::from_le(c1[k]);
            let b1 = u32::from_le(c1[k + 1]);
            let even =
                (a0 & 0x00FF_00FF) + (a1 & 0x00FF_00FF) + (b0 & 0x00FF_00FF) + (b1 & 0x00FF_00FF);
            let odd = ((a0 >> 8) & 0x00FF_00FF)
                + ((a1 >> 8) & 0x00FF_00FF)
                + ((b0 >> 8) & 0x00FF_00FF)
                + ((b1 >> 8) & 0x00FF_00FF);
            let s = even + odd;
            s.wrapping_add(s << 16).wrapping_add(0x0008_0000) >> 20
        }
        for ((d, c0), c1) in wd
            .iter_mut()
            .zip(w0.chunks_exact(8))
            .zip(w1.chunks_exact(8))
        {
            let p0 = avg16(c0, c1, 0);
            let p1 = avg16(c0, c1, 2);
            let p2 = avg16(c0, c1, 4);
            let p3 = avg16(c0, c1, 6);
            *d = (p0 | (p1 << 8) | (p2 << 16) | (p3 << 24)).to_le();
        }
        aligned_px
    }

    #[inline(always)]
    fn box8_yuv422_swar<const SHIFT: u32>(r0: &[u8], dst: &mut [u8], width: usize) -> usize {
        let word_count = width / 4;
        let aligned_px = word_count * 4;
        let aligned_src = aligned_px * 16;
        if word_count == 0
            || (r0.as_ptr() as usize) & 3 != 0
            || (dst.as_ptr() as usize) & 3 != 0
            || r0.len() < aligned_src
            || dst.len() < aligned_px
        {
            return 0;
        }
        #[allow(unsafe_code)]
        // SAFETY: Both row pointers are verified 4-byte aligned above and
        // lengths are exact multiples of 4 bytes within slice bounds.
        let (w0, wd) = unsafe {
            (
                core::slice::from_raw_parts(r0.as_ptr().cast::<u32>(), word_count * 16),
                core::slice::from_raw_parts_mut(dst.as_mut_ptr().cast::<u32>(), word_count),
            )
        };
        for (d, c0) in wd.iter_mut().zip(w0.chunks_exact(16)) {
            // Average the center 2 of 8 pixels (`px 4, 5`) across 4 output
            // pixels simultaneously using 4-wide SWAR byte averaging.
            *d = avg4_yuv422_words::<SHIFT>(c0[2], c0[6], c0[10], c0[14]);
        }
        aligned_px
    }

    #[inline(always)]
    fn box8_rgb565_swar<const BE: bool>(r0: &[u8], dst: &mut [u8], width: usize) -> usize {
        let word_count = width / 4;
        let aligned_px = word_count * 4;
        let aligned_src = aligned_px * 16;
        if word_count == 0
            || (r0.as_ptr() as usize) & 3 != 0
            || (dst.as_ptr() as usize) & 3 != 0
            || r0.len() < aligned_src
            || dst.len() < aligned_px
        {
            return 0;
        }
        #[allow(unsafe_code)]
        // SAFETY: Both row pointers are verified 4-byte aligned above and
        // lengths are exact multiples of 4 bytes within slice bounds.
        let (w0, wd) = unsafe {
            let (_, w0, _) = r0[..aligned_src].align_to::<u32>();
            let (_, wd, _) = dst[..aligned_px].align_to_mut::<u32>();
            (w0, wd)
        };
        #[inline(always)]
        fn rgb8<const BIG: bool>(c0: &[u32], k: usize) -> u32 {
            let mut r = 0u32;
            let mut g = 0u32;
            let mut b = 0u32;
            for j in 0..4 {
                let mut w = u32::from_le(c0[k + j]);
                if BIG {
                    w = ((w & 0xFF00_FF00) >> 8) | ((w & 0x00FF_00FF) << 8);
                }
                r += (w >> 11) & 0x001F_001F;
                g += (w >> 5) & 0x003F_003F;
                b += w & 0x001F_001F;
            }
            // Lane max: 124*79 + 252*76 + 124*30 = 32_668 <= 65_535.
            let l = r * 79 + g * 76 + b * 30;
            (((l & 0xFFFF) + (l >> 16) + 128) >> 8) & 0xFF
        }
        for (d, c0) in wd.iter_mut().zip(w0.chunks_exact(16)) {
            let p0 = rgb8::<BE>(c0, 0);
            let p1 = rgb8::<BE>(c0, 4);
            let p2 = rgb8::<BE>(c0, 8);
            let p3 = rgb8::<BE>(c0, 12);
            *d = (p0 | (p1 << 8) | (p2 << 16) | (p3 << 24)).to_le();
        }
        aligned_px
    }

    match fmt {
        DirectLumaFormat::Plane1Bpp | DirectLumaFormat::Bayer8 => {
            let done = box8_1bpp_swar(r0, r1, dst, width);
            if done < width {
                let need = width * 8;
                for ((a, b), out) in r0[done * 8..need]
                    .chunks_exact(8)
                    .zip(r1[done * 8..need].chunks_exact(8))
                    .zip(dst[done..width].iter_mut())
                {
                    let mut sum = 0u16;
                    for i in 0..8 {
                        sum += u16::from(a[i]) + u16::from(b[i]);
                    }
                    *out = ((sum + 8) >> 4) as u8;
                }
            }
        }
        DirectLumaFormat::Yuyv => {
            let done = box8_yuv422_swar::<0>(r0, dst, width);
            if done < width {
                let need = width * 16;
                for (a, out) in r0[done * 16..need]
                    .chunks_exact(16)
                    .zip(dst[done..width].iter_mut())
                {
                    let sum = u16::from(a[8]) + u16::from(a[10]);
                    *out = ((sum + 1) >> 1) as u8;
                }
            }
        }
        DirectLumaFormat::Uyvy => {
            let done = box8_yuv422_swar::<8>(r0, dst, width);
            if done < width {
                let need = width * 16;
                for (a, out) in r0[done * 16..need]
                    .chunks_exact(16)
                    .zip(dst[done..width].iter_mut())
                {
                    let sum = u16::from(a[9]) + u16::from(a[11]);
                    *out = ((sum + 1) >> 1) as u8;
                }
            }
        }
        DirectLumaFormat::Rgb565Le => {
            let done = box8_rgb565_swar::<false>(r0, dst, width);
            if done < width {
                let need = width * 16;
                for (a, out) in r0[done * 16..need]
                    .chunks_exact(16)
                    .zip(dst[done..width].iter_mut())
                {
                    let (mut rs, mut gs, mut bs) = (0u32, 0u32, 0u32);
                    for ch in a.chunks_exact(2) {
                        let px = u16::from_le_bytes([ch[0], ch[1]]);
                        rs += u32::from(px >> 11);
                        gs += u32::from((px >> 5) & 0x3F);
                        bs += u32::from(px & 0x1F);
                    }
                    *out = ((rs * 79 + gs * 76 + bs * 30 + 128) >> 8) as u8;
                }
            }
        }
        DirectLumaFormat::Rgb565Be => {
            let done = box8_rgb565_swar::<true>(r0, dst, width);
            if done < width {
                let need = width * 16;
                for (a, out) in r0[done * 16..need]
                    .chunks_exact(16)
                    .zip(dst[done..width].iter_mut())
                {
                    let (mut rs, mut gs, mut bs) = (0u32, 0u32, 0u32);
                    for ch in a.chunks_exact(2) {
                        let px = u16::from_be_bytes([ch[0], ch[1]]);
                        rs += u32::from(px >> 11);
                        gs += u32::from((px >> 5) & 0x3F);
                        bs += u32::from(px & 0x1F);
                    }
                    *out = ((rs * 79 + gs * 76 + bs * 30 + 128) >> 8) as u8;
                }
            }
        }
    }
}

/// Bandwidth-reduced 16× coarse row downscale directly from 1 or 2 source rows
/// into `width` luma bytes (`dst[..width]`), designed for whole-frame giant-tag
/// discovery (`shift == 4`, e.g. `80×45` on `1280×720` = `3,600` pixels):
///
/// - For 1-bpp formats (`Plane1Bpp`, `Bayer8`), averages the center 4×2 pixel
///   block (`px 4..8`) across `r0` and `r1` (typically aligned rows `16*y + 6`
///   and `16*y + 7`, preserving exact `R + 2G + B` balance on Bayer8 while
///   reading only 12.5% of source rows).
/// - For 2-bpp formats (`Yuyv`, `Uyvy`, `Rgb565Le`, `Rgb565Be`), averages the
///   center 2 pixels (`px 8, 9`) on `r0` alone (typically row `16*y + 8`, 1
///   aligned `lw` load per 32 bytes, reading only 6.25% of source rows).
///
/// `r0` (and `r1` for 1-bpp formats) must each have at least
/// `width * 16 * fmt.bytes_per_pixel()` bytes.
#[cfg_attr(target_pointer_width = "32", inline(never))]
pub fn box16_coarse_row_direct(
    fmt: DirectLumaFormat,
    r0: &[u8],
    r1: &[u8],
    dst: &mut [u8],
    width: usize,
) {
    #[inline(always)]
    fn box16_1bpp_swar(r0: &[u8], r1: &[u8], dst: &mut [u8], width: usize) -> usize {
        let word_count = width / 4;
        let aligned_px = word_count * 4;
        let aligned_src = aligned_px * 16;
        if word_count == 0
            || (r0.as_ptr() as usize) & 3 != 0
            || (r1.as_ptr() as usize) & 3 != 0
            || (dst.as_ptr() as usize) & 3 != 0
            || r0.len() < aligned_src
            || r1.len() < aligned_src
            || dst.len() < aligned_px
        {
            return 0;
        }
        #[allow(unsafe_code)]
        // SAFETY: All 3 row pointers are verified 4-byte aligned above and
        // lengths are exact multiples of 4 bytes within slice bounds.
        let (w0, w1, wd) = unsafe {
            (
                core::slice::from_raw_parts(r0.as_ptr().cast::<u32>(), word_count * 16),
                core::slice::from_raw_parts(r1.as_ptr().cast::<u32>(), word_count * 16),
                core::slice::from_raw_parts_mut(dst.as_mut_ptr().cast::<u32>(), word_count),
            )
        };
        #[inline(always)]
        fn avg8(a: u32, b: u32) -> u32 {
            let a = u32::from_le(a);
            let b = u32::from_le(b);
            let s = (a & 0x00FF_00FF)
                + ((a >> 8) & 0x00FF_00FF)
                + (b & 0x00FF_00FF)
                + ((b >> 8) & 0x00FF_00FF);
            s.wrapping_add(s << 16).wrapping_add(0x0004_0000) >> 19
        }
        for ((d, c0), c1) in wd
            .iter_mut()
            .zip(w0.chunks_exact(16))
            .zip(w1.chunks_exact(16))
        {
            let p0 = avg8(c0[1], c1[1]);
            let p1 = avg8(c0[5], c1[5]);
            let p2 = avg8(c0[9], c1[9]);
            let p3 = avg8(c0[13], c1[13]);
            *d = (p0 | (p1 << 8) | (p2 << 16) | (p3 << 24)).to_le();
        }
        aligned_px
    }

    #[inline(always)]
    fn box16_yuv422_swar<const SHIFT: u32>(r0: &[u8], dst: &mut [u8], width: usize) -> usize {
        let word_count = width / 4;
        let aligned_px = word_count * 4;
        let aligned_src = aligned_px * 32;
        if word_count == 0
            || (r0.as_ptr() as usize) & 3 != 0
            || (dst.as_ptr() as usize) & 3 != 0
            || r0.len() < aligned_src
            || dst.len() < aligned_px
        {
            return 0;
        }
        #[allow(unsafe_code)]
        // SAFETY: Both row pointers are verified 4-byte aligned above and
        // lengths are exact multiples of 4 bytes within slice bounds.
        let (w0, wd) = unsafe {
            (
                core::slice::from_raw_parts(r0.as_ptr().cast::<u32>(), word_count * 32),
                core::slice::from_raw_parts_mut(dst.as_mut_ptr().cast::<u32>(), word_count),
            )
        };
        for (d, c0) in wd.iter_mut().zip(w0.chunks_exact(32)) {
            // Single aligned `lw` load per 32 bytes (center 2 pixels `px 8, 9`)
            // averaged 4-wide via SWAR byte averaging.
            *d = avg4_yuv422_words::<SHIFT>(c0[4], c0[12], c0[20], c0[28]);
        }
        aligned_px
    }

    #[inline(always)]
    fn box16_rgb565_swar<const BE: bool>(r0: &[u8], dst: &mut [u8], width: usize) -> usize {
        let word_count = width / 4;
        let aligned_px = word_count * 4;
        let aligned_src = aligned_px * 32;
        if word_count == 0
            || (r0.as_ptr() as usize) & 3 != 0
            || (dst.as_ptr() as usize) & 3 != 0
            || r0.len() < aligned_src
            || dst.len() < aligned_px
        {
            return 0;
        }
        #[allow(unsafe_code)]
        // SAFETY: Both row pointers are verified 4-byte aligned above and
        // lengths are exact multiples of 4 bytes within slice bounds.
        let (w0, wd) = unsafe {
            let (_, w0, _) = r0[..aligned_src].align_to::<u32>();
            let (_, wd, _) = dst[..aligned_px].align_to_mut::<u32>();
            (w0, wd)
        };
        #[inline(always)]
        fn rgb16<const BIG: bool>(c0: &[u32], k: usize) -> u32 {
            let mut w = u32::from_le(c0[k + 4]);
            if BIG {
                w = ((w & 0xFF00_FF00) >> 8) | ((w & 0x00FF_00FF) << 8);
            }
            let r = (w >> 11) & 0x001F_001F;
            let g = (w >> 5) & 0x003F_003F;
            let b = w & 0x001F_001F;
            let l = r * 79 + g * 76 + b * 30;
            (((l & 0xFFFF) + (l >> 16) + 32) >> 6) & 0xFF
        }
        for (d, c0) in wd.iter_mut().zip(w0.chunks_exact(32)) {
            let p0 = rgb16::<BE>(c0, 0);
            let p1 = rgb16::<BE>(c0, 8);
            let p2 = rgb16::<BE>(c0, 16);
            let p3 = rgb16::<BE>(c0, 24);
            *d = (p0 | (p1 << 8) | (p2 << 16) | (p3 << 24)).to_le();
        }
        aligned_px
    }

    match fmt {
        DirectLumaFormat::Plane1Bpp | DirectLumaFormat::Bayer8 => {
            let done = box16_1bpp_swar(r0, r1, dst, width);
            if done < width {
                let need = width * 16;
                for ((a, b), out) in r0[done * 16..need]
                    .chunks_exact(16)
                    .zip(r1[done * 16..need].chunks_exact(16))
                    .zip(dst[done..width].iter_mut())
                {
                    let sum = u16::from(a[4])
                        + u16::from(a[5])
                        + u16::from(a[6])
                        + u16::from(a[7])
                        + u16::from(b[4])
                        + u16::from(b[5])
                        + u16::from(b[6])
                        + u16::from(b[7]);
                    *out = ((sum + 4) >> 3) as u8;
                }
            }
        }
        DirectLumaFormat::Yuyv => {
            let done = box16_yuv422_swar::<0>(r0, dst, width);
            if done < width {
                let need = width * 32;
                for (a, out) in r0[done * 32..need]
                    .chunks_exact(32)
                    .zip(dst[done..width].iter_mut())
                {
                    let sum = u16::from(a[16]) + u16::from(a[18]);
                    *out = ((sum + 1) >> 1) as u8;
                }
            }
        }
        DirectLumaFormat::Uyvy => {
            let done = box16_yuv422_swar::<8>(r0, dst, width);
            if done < width {
                let need = width * 32;
                for (a, out) in r0[done * 32..need]
                    .chunks_exact(32)
                    .zip(dst[done..width].iter_mut())
                {
                    let sum = u16::from(a[17]) + u16::from(a[19]);
                    *out = ((sum + 1) >> 1) as u8;
                }
            }
        }
        DirectLumaFormat::Rgb565Le => {
            let done = box16_rgb565_swar::<false>(r0, dst, width);
            if done < width {
                let need = width * 32;
                for (a, out) in r0[done * 32..need]
                    .chunks_exact(32)
                    .zip(dst[done..width].iter_mut())
                {
                    let p0 = u16::from_le_bytes([a[16], a[17]]);
                    let p1 = u16::from_le_bytes([a[18], a[19]]);
                    let rs = u32::from(p0 >> 11) + u32::from(p1 >> 11);
                    let gs = u32::from((p0 >> 5) & 0x3F) + u32::from((p1 >> 5) & 0x3F);
                    let bs = u32::from(p0 & 0x1F) + u32::from(p1 & 0x1F);
                    *out = ((rs * 79 + gs * 76 + bs * 30 + 32) >> 6) as u8;
                }
            }
        }
        DirectLumaFormat::Rgb565Be => {
            let done = box16_rgb565_swar::<true>(r0, dst, width);
            if done < width {
                let need = width * 32;
                for (a, out) in r0[done * 32..need]
                    .chunks_exact(32)
                    .zip(dst[done..width].iter_mut())
                {
                    let p0 = u16::from_be_bytes([a[16], a[17]]);
                    let p1 = u16::from_be_bytes([a[18], a[19]]);
                    let rs = u32::from(p0 >> 11) + u32::from(p1 >> 11);
                    let gs = u32::from((p0 >> 5) & 0x3F) + u32::from((p1 >> 5) & 0x3F);
                    let bs = u32::from(p0 & 0x1F) + u32::from(p1 & 0x1F);
                    *out = ((rs * 79 + gs * 76 + bs * 30 + 32) >> 6) as u8;
                }
            }
        }
    }
}

/// A sequence of downscaled pyramid levels (1-based indexing: level 1 is half
/// resolution of the source frame, level 2 is quarter resolution, and so on).
#[derive(Clone, Debug, Default)]
pub struct FrameLevels {
    levels: Vec<FrameLease>,
}

impl FrameLevels {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_levels(levels: Vec<FrameLease>) -> Self {
        Self { levels }
    }

    /// Returns the 1-based pyramid level (`level == 1` is index 0; `level == 0`
    /// returns `None`).
    pub fn level(&self, level: u8) -> Option<&FrameLease> {
        let index = usize::from(level).checked_sub(1)?;
        self.levels.get(index)
    }

    pub fn push(&mut self, frame: FrameLease) {
        self.levels.push(frame);
    }

    pub fn len(&self) -> usize {
        self.levels.len()
    }

    pub fn is_empty(&self) -> bool {
        self.levels.is_empty()
    }

    pub fn as_slice(&self) -> &[FrameLease] {
        &self.levels
    }

    pub fn clear(&mut self) {
        self.levels.clear();
    }
}

/// Downscales `src`'s luma (or raw Bayer8) plane 2x using a 2x2 box average
/// into a newly allocated host-backed `GREY` frame with `stride_align` row
/// alignment.
pub fn box_downscale_luma(src: &FrameLease, stride_align: usize) -> EidosResult<FrameLease> {
    box_downscale_luma_ref(src.frame_ref(), stride_align)
}

/// [`box_downscale_luma`] from a [`FrameRef`] (a frame of any pool).
pub fn box_downscale_luma_ref(src: FrameRef<'_>, stride_align: usize) -> EidosResult<FrameLease> {
    if DirectLumaFormat::from_fourcc(src.format().code).is_none() {
        return Err(EidosError::UnsupportedFormat {
            fourcc: src.format().code,
        });
    }
    let src_fmt = *src.format();
    let dst_w = src_fmt.resolution.width.get() / 2;
    let dst_h = src_fmt.resolution.height.get() / 2;
    let dst_res = Resolution::new(dst_w, dst_h).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "source frame is too small to downscale 2x",
    })?;
    let dst_fmt = MediaFormat::new(FourCc::GREY, dst_res, src_fmt.color, src_fmt.range);
    let align = (stride_align > 1).then_some(stride_align);
    let mut dst = allocate_host_frame(dst_fmt, src.timestamp_ns(), align, Some(16))?;
    box_downscale_luma_into_ref(src, &mut dst)?;
    Ok(dst)
}

/// Downscales `src`'s luma (or raw Bayer8) plane 2x using a 2x2 box average
/// into pre-allocated `dst` without allocating.
pub fn box_downscale_luma_into(src: &FrameLease, dst: &mut FrameLease) -> EidosResult<()> {
    box_downscale_luma_into_ref(src.frame_ref(), dst)
}

/// [`box_downscale_luma_into`] from a [`FrameRef`] (a frame of any pool).
pub fn box_downscale_luma_into_ref(src: FrameRef<'_>, dst: &mut FrameLease) -> EidosResult<()> {
    let Some(fmt) = DirectLumaFormat::from_fourcc(src.format().code) else {
        return Err(EidosError::UnsupportedFormat {
            fourcc: src.format().code,
        });
    };
    if !dst.has_luma_plane() {
        return Err(EidosError::UnsupportedFormat {
            fourcc: dst.format().code,
        });
    }
    let src_shape = src.plane_shape(0)?;
    let src_rows = src.visible_rows(0)?;
    let dst_w = src_shape.width / 2;
    let dst_h = src_shape.height / 2;
    if dst_w == 0 || dst_h == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "source frame is too small to downscale 2x",
        });
    }
    let dst_shape = dst.plane_shape(0)?;
    if dst_shape.row_bytes != dst_w || dst_shape.height != dst_h {
        return Err(EidosError::IncompatibleFrames {
            reason: "downscale destination dimensions do not match half of source",
        });
    }
    let mut entry = *dst.entry();
    entry.timestamp_ns = src.timestamp_ns();
    dst.set_entry(entry)
        .map_err(|_| EidosError::FrameNotWritable {
            mutability: FrameMutability::ReadOnly,
        })?;
    let mut dst_rows = dst.visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut out| {
        if result.is_err() {
            return;
        }
        let (Some(top), Some(bottom)) = (src_rows.row(y * 2), src_rows.row(y * 2 + 1)) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "downscale source row is outside plane bounds",
            });
            return;
        };
        box2_row_direct(fmt, top.data(), bottom.data(), out.data(), dst_w);
    });
    result
}

/// Downscales `src`'s luma (or raw Bayer8) plane 2x using a 2x2 box average
/// into a newly allocated host-backed `GREY` frame with `stride_align` row
/// alignment, dispatching row bands through `exec`.
pub fn box_downscale_luma_with_executor<'a>(
    src: impl Into<FrameRef<'a>>,
    stride_align: usize,
    exec: &impl eidos_core::BandExecutor,
) -> EidosResult<FrameLease> {
    let src: FrameRef<'a> = src.into();
    if !is_box_downscale_luma_source(src) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: src.format().code,
        });
    }
    let src_fmt = *src.format();
    let dst_w = src_fmt.resolution.width.get() / 2;
    let dst_h = src_fmt.resolution.height.get() / 2;
    let dst_res = Resolution::new(dst_w, dst_h).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "source frame is too small to downscale 2x",
    })?;
    let dst_fmt = MediaFormat::new(FourCc::GREY, dst_res, src_fmt.color, src_fmt.range);
    let align = (stride_align > 1).then_some(stride_align);
    let mut dst = allocate_host_frame(dst_fmt, src.timestamp_ns(), align, Some(16))?;
    box_downscale_luma_into_with_executor(src, &mut dst, exec)?;
    Ok(dst)
}

/// Downscales `src`'s luma (or raw Bayer8) plane 2x using a 2x2 box average
/// into pre-allocated `dst` without allocating, dispatching disjoint output
/// row bands through `exec`.
///
/// Produces byte-identical output to [`box_downscale_luma_into`] for any worker
/// count or heterogeneous band weights.
pub fn box_downscale_luma_into_with_executor<'a>(
    src: impl Into<FrameRef<'a>>,
    dst: &mut FrameLease,
    exec: &impl eidos_core::BandExecutor,
) -> EidosResult<()> {
    let src: FrameRef<'a> = src.into();
    if exec.worker_count() <= 1 {
        return box_downscale_luma_into_ref(src, dst);
    }
    let Some(fmt) = DirectLumaFormat::from_frame(src) else {
        return Err(EidosError::UnsupportedFormat {
            fourcc: src.format().code,
        });
    };
    if !dst.has_luma_plane() {
        return Err(EidosError::UnsupportedFormat {
            fourcc: dst.format().code,
        });
    }
    let src_shape = src.plane_shape(0)?;
    let src_w = src_shape.width;
    let src_h = src_shape.height;
    let dst_w = src_w / 2;
    let dst_h = src_h / 2;
    if dst_w == 0 || dst_h == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "source frame is too small to downscale 2x",
        });
    }
    let dst_shape = dst.plane_shape(0)?;
    if dst_shape.row_bytes != dst_w || dst_shape.height != dst_h {
        return Err(EidosError::IncompatibleFrames {
            reason: "downscale destination dimensions do not match half of source",
        });
    }
    let src_planes = src.planes();
    let Some(src_plane) = src_planes.first() else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "downscale source plane is missing",
        });
    };
    let src_stride = src_plane.stride();
    let src_data = src_plane.data();
    let bpp = fmt.bytes_per_pixel();
    let src_row_bytes = dst_w
        .checked_mul(2 * bpp)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "downscale source plane bounds overflow",
        })?;
    let needed_src = (dst_h * 2 - 1)
        .checked_mul(src_stride)
        .and_then(|o| o.checked_add(src_row_bytes))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "downscale source plane bounds overflow",
        })?;
    if src_data.len() < needed_src {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "downscale source plane is smaller than declared dimensions",
        });
    }
    let mut entry = *dst.entry();
    entry.timestamp_ns = src.timestamp_ns();
    dst.set_entry(entry)
        .map_err(|_| EidosError::FrameNotWritable {
            mutability: FrameMutability::ReadOnly,
        })?;
    let mut write = dst.write().ok_or(EidosError::FrameNotWritable {
        mutability: FrameMutability::ReadOnly,
    })?;
    let dst_plane = write.plane(0).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "downscale destination plane is missing",
    })?;
    let dst_stride = dst_plane.stride;
    let dst_data = dst_plane.data;
    let needed_dst = (dst_h - 1)
        .checked_mul(dst_stride)
        .and_then(|o| o.checked_add(dst_w))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "downscale destination plane bounds overflow",
        })?;
    if dst_data.len() < needed_dst {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "downscale destination plane is smaller than declared dimensions",
        });
    }
    exec.run_bands_mut(dst_h, dst_stride, dst_data, |_idx, y_range, dst_band| {
        for (local_y, y) in y_range.enumerate() {
            let top_start = (y * 2) * src_stride;
            let bot_start = (y * 2 + 1) * src_stride;
            let out_start = local_y * dst_stride;
            box2_row_direct(
                fmt,
                &src_data[top_start..top_start + src_row_bytes],
                &src_data[bot_start..bot_start + src_row_bytes],
                &mut dst_band[out_start..out_start + dst_w],
                dst_w,
            );
        }
    });
    Ok(())
}

/// Downscales `src`'s luma (or raw Bayer8) plane 4x in a single pass using a
/// 4x4 box average into a newly allocated host-backed `GREY` frame,
/// dispatching row bands through `exec`.
pub fn box4_downscale_luma_with_executor<'a>(
    src: impl Into<FrameRef<'a>>,
    stride_align: usize,
    exec: &impl eidos_core::BandExecutor,
) -> EidosResult<FrameLease> {
    let src: FrameRef<'a> = src.into();
    if !is_box_downscale_luma_source(src) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: src.format().code,
        });
    }
    let src_fmt = *src.format();
    let dst_w = src_fmt.resolution.width.get() / 4;
    let dst_h = src_fmt.resolution.height.get() / 4;
    let dst_res = Resolution::new(dst_w, dst_h).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "source frame is too small to downscale 4x",
    })?;
    let dst_fmt = MediaFormat::new(FourCc::GREY, dst_res, src_fmt.color, src_fmt.range);
    let align = (stride_align > 1).then_some(stride_align);
    let mut dst = allocate_host_frame(dst_fmt, src.timestamp_ns(), align, Some(16))?;
    box4_downscale_luma_into_with_executor(src, &mut dst, exec)?;
    Ok(dst)
}

/// Downscales `src`'s luma (or raw Bayer8) plane 4x in a single pass into
/// pre-allocated `dst` (`src_w / 4` x `src_h / 4`), dispatching disjoint
/// destination row bands through `exec`.
pub fn box4_downscale_luma_into_with_executor<'a>(
    src: impl Into<FrameRef<'a>>,
    dst: &mut FrameLease,
    exec: &impl eidos_core::BandExecutor,
) -> EidosResult<()> {
    let src: FrameRef<'a> = src.into();
    let Some(fmt) = DirectLumaFormat::from_frame(src) else {
        return Err(EidosError::UnsupportedFormat {
            fourcc: src.format().code,
        });
    };
    if !dst.has_luma_plane() {
        return Err(EidosError::UnsupportedFormat {
            fourcc: dst.format().code,
        });
    }
    let src_shape = src.plane_shape(0)?;
    let src_w = src_shape.width;
    let src_h = src_shape.height;
    let dst_w = src_w / 4;
    let dst_h = src_h / 4;
    if dst_w == 0 || dst_h == 0 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "source frame is too small to downscale 4x",
        });
    }
    let dst_shape = dst.plane_shape(0)?;
    if dst_shape.row_bytes != dst_w || dst_shape.height != dst_h {
        return Err(EidosError::IncompatibleFrames {
            reason: "downscale destination dimensions do not match quarter of source",
        });
    }
    let src_planes = src.planes();
    let Some(src_plane) = src_planes.first() else {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "downscale source plane is missing",
        });
    };
    let src_stride = src_plane.stride();
    let src_data = src_plane.data();
    let bpp = fmt.bytes_per_pixel();
    let src_row_bytes = dst_w
        .checked_mul(4 * bpp)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "downscale source plane bounds overflow",
        })?;
    let needed_src = (dst_h * 4 - 1)
        .checked_mul(src_stride)
        .and_then(|o| o.checked_add(src_row_bytes))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "downscale source plane bounds overflow",
        })?;
    if src_data.len() < needed_src {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "downscale source plane is smaller than declared dimensions",
        });
    }
    let mut entry = *dst.entry();
    entry.timestamp_ns = src.timestamp_ns();
    dst.set_entry(entry)
        .map_err(|_| EidosError::FrameNotWritable {
            mutability: FrameMutability::ReadOnly,
        })?;
    let mut write = dst.write().ok_or(EidosError::FrameNotWritable {
        mutability: FrameMutability::ReadOnly,
    })?;
    let dst_plane = write.plane(0).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "downscale destination plane is missing",
    })?;
    let dst_stride = dst_plane.stride;
    let dst_data = dst_plane.data;
    let needed_dst = (dst_h - 1)
        .checked_mul(dst_stride)
        .and_then(|o| o.checked_add(dst_w))
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "downscale destination plane bounds overflow",
        })?;
    if dst_data.len() < needed_dst {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "downscale destination plane is smaller than declared dimensions",
        });
    }
    exec.run_bands_mut(dst_h, dst_stride, dst_data, |_idx, y_range, dst_band| {
        for (local_y, y) in y_range.enumerate() {
            let r0 = (y * 4) * src_stride;
            let r1 = (y * 4 + 1) * src_stride;
            let r2 = (y * 4 + 2) * src_stride;
            let r3 = (y * 4 + 3) * src_stride;
            let out_start = local_y * dst_stride;
            box4_row_direct(
                fmt,
                &src_data[r0..r0 + src_row_bytes],
                &src_data[r1..r1 + src_row_bytes],
                &src_data[r2..r2 + src_row_bytes],
                &src_data[r3..r3 + src_row_bytes],
                &mut dst_band[out_start..out_start + dst_w],
                dst_w,
            );
        }
    });
    Ok(())
}

/// Builds `levels` sequential 2x box-downscaled luma levels starting from `src`.
pub fn build_box_pyramid(
    src: &FrameLease,
    levels: u8,
    stride_align: usize,
) -> EidosResult<FrameLevels> {
    let mut out = FrameLevels::with_levels(Vec::with_capacity(usize::from(levels)));
    if levels == 0 {
        return Ok(out);
    }
    let first = box_downscale_luma(src, stride_align)?;
    out.push(first);
    for _ in 1..levels {
        let prev = out
            .as_slice()
            .last()
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "pyramid previous level missing",
            })?;
        let next = box_downscale_luma(prev, stride_align)?;
        out.push(next);
    }
    Ok(out)
}

#[cfg(test)]
mod executor_tests {
    use super::*;

    struct TestScopedExecutor(&'static [u32]);

    impl eidos_core::BandExecutor for TestScopedExecutor {
        fn worker_count(&self) -> usize {
            self.0.iter().filter(|&&w| w > 0).count().max(1)
        }

        fn run_bands<F>(&self, total_rows: usize, f: F)
        where
            F: Fn(usize, core::ops::Range<usize>) + Sync,
        {
            std::thread::scope(|s| {
                eidos_core::for_each_weighted_band(total_rows, self.0, |idx, range| {
                    let f_ref = &f;
                    s.spawn(move || f_ref(idx, range));
                });
            });
        }

        fn run_bands_mut<F>(&self, total_rows: usize, dst_stride: usize, dst: &mut [u8], f: F)
        where
            F: Fn(usize, core::ops::Range<usize>, &mut [u8]) + Sync,
        {
            std::thread::scope(|s| {
                eidos_core::for_each_weighted_band_mut(
                    total_rows,
                    dst_stride,
                    dst,
                    self.0,
                    |idx, range, slice| {
                        let f_ref = &f;
                        s.spawn(move || f_ref(idx, range, slice));
                    },
                );
            });
        }
    }

    #[test]
    fn box_downscale_with_executor_matches_serial_byte_for_byte() {
        let (w, h) = (131u32, 99u32);
        let pixels: Vec<u8> = (0..(w * h) as usize)
            .map(|i| ((i * 37 + (i / w as usize) * 19) & 0xff) as u8)
            .collect();
        let src = crate::from_bytes(FourCc::R8, w, h, &pixels).expect("src");
        for align in [1usize, 16] {
            let want = box_downscale_luma(&src, align)
                .expect("serial")
                .to_visible_vec()
                .expect("visible");
            let inline = box_downscale_luma_with_executor(&src, align, &eidos_core::InlineExecutor)
                .expect("inline")
                .to_visible_vec()
                .expect("visible");
            assert_eq!(inline, want);

            for weights in [&[1u32, 1][..], &[9, 1], &[5, 3, 1], &[1, 1, 1, 1]] {
                let got =
                    box_downscale_luma_with_executor(&src, align, &TestScopedExecutor(weights))
                        .expect("ncore")
                        .to_visible_vec()
                        .expect("visible");
                assert_eq!(got, want, "align={align} weights={weights:?}");
            }
        }
    }

    #[test]
    fn box4_downscale_with_executor_matches_exact_4x4_average() {
        let (w, h) = (131u32, 99u32);
        let pixels: Vec<u8> = (0..(w * h) as usize)
            .map(|i| ((i * 53 + (i / w as usize) * 29) & 0xff) as u8)
            .collect();
        let src = crate::from_bytes(FourCc::R8, w, h, &pixels).expect("src");
        let dst_w = (w / 4) as usize;
        let dst_h = (h / 4) as usize;
        let mut want = Vec::with_capacity(dst_w * dst_h);
        for y in 0..dst_h {
            for x in 0..dst_w {
                let mut sum = 0u32;
                for dy in 0..4 {
                    let row = (y * 4 + dy) * w as usize;
                    for dx in 0..4 {
                        sum += u32::from(pixels[row + x * 4 + dx]);
                    }
                }
                want.push(((sum + 8) >> 4) as u8);
            }
        }
        for align in [1usize, 16] {
            let inline =
                box4_downscale_luma_with_executor(&src, align, &eidos_core::InlineExecutor)
                    .expect("inline")
                    .to_visible_vec()
                    .expect("visible");
            assert_eq!(inline, want);

            for weights in [&[1u32, 1][..], &[9, 1], &[5, 3, 1], &[1, 1, 1, 1]] {
                let got =
                    box4_downscale_luma_with_executor(&src, align, &TestScopedExecutor(weights))
                        .expect("ncore")
                        .to_visible_vec()
                        .expect("visible");
                assert_eq!(got, want, "align={align} weights={weights:?}");
            }
        }
    }

    #[test]
    fn bayer8_box_downscale_2x_and_4x_match_exact_r_2g_b_average() {
        let (w, h) = (64usize, 48usize);
        for fourcc in [
            FourCc::RGGB,
            FourCc::BGGR,
            FourCc::GRBG,
            FourCc::GBRG,
            FourCc::BA81,
        ] {
            let pattern = BayerPattern::from_fourcc(fourcc).expect("bayer8");
            // Unbalanced sensor gains on uniform gray: R=160, G=220, B=140 ->
            // exact (R + 2G + B + 2) >> 2 = (160 + 440 + 140 + 2) >> 2 = 185.
            let mut pixels = vec![0u8; w * h];
            for y in 0..h {
                for x in 0..w {
                    pixels[y * w + x] = match pattern.sample_color(x, y) {
                        crate::BayerSampleColor::Red => 160,
                        crate::BayerSampleColor::Green => 220,
                        crate::BayerSampleColor::Blue => 140,
                    };
                }
            }
            let src = crate::from_bytes(fourcc, w as u32, h as u32, &pixels).expect("bayer frame");
            let l2 = box_downscale_luma_with_executor(&src, 4, &TestScopedExecutor(&[1, 1]))
                .expect("2x");
            assert_eq!(l2.format().code, FourCc::GREY);
            assert_eq!(
                l2.to_visible_vec().expect("l2"),
                vec![185u8; (w / 2) * (h / 2)]
            );
            let l4 = box4_downscale_luma_with_executor(&src, 4, &TestScopedExecutor(&[1, 1]))
                .expect("4x");
            assert_eq!(l4.format().code, FourCc::GREY);
            assert_eq!(
                l4.to_visible_vec().expect("l4"),
                vec![185u8; (w / 4) * (h / 4)]
            );
        }
    }

    #[test]
    fn yuyv_uyvy_rgb565_box_downscale_2x_and_4x_match_preconverted_r8_bit_for_bit() {
        let (w, h) = (64usize, 48usize);
        let mut r8 = vec![0u8; w * h];
        let mut yuyv = vec![0u8; w * h * 2];
        let mut uyvy = vec![0u8; w * h * 2];
        let mut rgb565_le = vec![0u8; w * h * 2];
        let mut rgb565_be = vec![0u8; w * h * 2];
        let mut r8_from_565 = vec![0u8; w * h];

        for y in 0..h {
            for x in 0..w {
                let idx = y * w + x;
                let luma = ((x * 7 + y * 13 + 17) & 0xff) as u8;
                let chroma = ((x * 19 + y * 5 + 91) & 0xff) as u8;
                r8[idx] = luma;
                yuyv[idx * 2] = luma;
                yuyv[idx * 2 + 1] = chroma;
                uyvy[idx * 2] = chroma;
                uyvy[idx * 2 + 1] = luma;

                let r = ((x * 11 + y * 3) & 0xff) as u8;
                let g = ((x * 5 + y * 17) & 0xff) as u8;
                let b = ((x * 13 + y * 7) & 0xff) as u8;
                let px = crate::rgb565::pack_rgb888(r, g, b);
                rgb565_le[idx * 2..idx * 2 + 2].copy_from_slice(&px.to_le_bytes());
                rgb565_be[idx * 2..idx * 2 + 2].copy_from_slice(&px.to_be_bytes());
                r8_from_565[idx] = rgb565_to_luma_u8(px);
            }
        }

        let ref_r8 = crate::from_bytes(FourCc::R8, w as u32, h as u32, &r8).expect("r8");
        let want_yuv_2x = box_downscale_luma(&ref_r8, 4)
            .expect("2x")
            .to_visible_vec()
            .expect("vis");
        let want_yuv_4x =
            box4_downscale_luma_with_executor(&ref_r8, 4, &eidos_core::InlineExecutor)
                .expect("4x")
                .to_visible_vec()
                .expect("vis");

        for (fourcc, bytes) in [
            (FourCc::YUYV, &yuyv),
            (FourCc::YVYU, &yuyv),
            (FourCc::UYVY, &uyvy),
            (FourCc::VYUY, &uyvy),
        ] {
            let src = crate::from_bytes(fourcc, w as u32, h as u32, bytes).expect("yuv");
            let g2 = box_downscale_luma_with_executor(&src, 4, &TestScopedExecutor(&[1, 1]))
                .expect("2x")
                .to_visible_vec()
                .expect("vis");
            assert_eq!(g2, want_yuv_2x, "{fourcc:?} 2x");
            let g4 = box4_downscale_luma_with_executor(&src, 4, &TestScopedExecutor(&[1, 1]))
                .expect("4x")
                .to_visible_vec()
                .expect("vis");
            assert_eq!(g4, want_yuv_4x, "{fourcc:?} 4x");
        }

        let ref_565 =
            crate::from_bytes(FourCc::R8, w as u32, h as u32, &r8_from_565).expect("r8_565");
        let want_565_2x = box_downscale_luma(&ref_565, 4)
            .expect("2x")
            .to_visible_vec()
            .expect("vis");
        let want_565_4x =
            box4_downscale_luma_with_executor(&ref_565, 4, &eidos_core::InlineExecutor)
                .expect("4x")
                .to_visible_vec()
                .expect("vis");
        for (fourcc, bytes) in [(FOURCC_RGB565, &rgb565_le), (FOURCC_RGB565_BE, &rgb565_be)] {
            let src = crate::from_bytes(fourcc, w as u32, h as u32, bytes).expect("rgb565");
            let g2 = box_downscale_luma_with_executor(&src, 4, &TestScopedExecutor(&[1, 1]))
                .expect("2x")
                .to_visible_vec()
                .expect("vis");
            assert_eq!(g2.len(), want_565_2x.len(), "{fourcc:?} 2x len");
            let max_diff_2x = g2
                .iter()
                .zip(&want_565_2x)
                .map(|(&a, &b)| a.abs_diff(b))
                .max()
                .unwrap_or(0);
            assert!(
                max_diff_2x <= 1,
                "{fourcc:?} 2x fused RGB565 box differed by {max_diff_2x} > 1 LSB"
            );
            let g4 = box4_downscale_luma_with_executor(&src, 4, &TestScopedExecutor(&[1, 1]))
                .expect("4x")
                .to_visible_vec()
                .expect("vis");
            assert_eq!(g4.len(), want_565_4x.len(), "{fourcc:?} 4x len");
            let max_diff_4x = g4
                .iter()
                .zip(&want_565_4x)
                .map(|(&a, &b)| a.abs_diff(b))
                .max()
                .unwrap_or(0);
            assert!(
                max_diff_4x <= 1,
                "{fourcc:?} 4x fused RGB565 box differed by {max_diff_4x} > 1 LSB"
            );
        }

        // Verify aligned SWAR and unaligned/tail scalar paths are bit-identical
        // across all packed 2-bpp formats (including non-multiple-of-4 widths).
        for fmt in [
            DirectLumaFormat::Yuyv,
            DirectLumaFormat::Uyvy,
            DirectLumaFormat::Rgb565Le,
            DirectLumaFormat::Rgb565Be,
        ] {
            let row_w = 27usize; // 24 SWAR + 3 scalar tail
            let bytes_per_row2 = row_w * 4;
            let bytes_per_row4 = row_w * 8;
            let mut r0 = vec![0u8; bytes_per_row4 + 1];
            let mut r1 = vec![0u8; bytes_per_row4 + 1];
            let mut r2 = vec![0u8; bytes_per_row4 + 1];
            let mut r3 = vec![0u8; bytes_per_row4 + 1];
            for i in 0..bytes_per_row4 {
                r0[i] = ((i * 37 + 11) & 0xFF) as u8;
                r1[i] = ((i * 53 + 29) & 0xFF) as u8;
                r2[i] = ((i * 71 + 47) & 0xFF) as u8;
                r3[i] = ((i * 97 + 61) & 0xFF) as u8;
            }
            let r0_unaligned: Vec<u8> = core::iter::once(0u8)
                .chain(r0[..bytes_per_row4].iter().copied())
                .collect();
            let r1_unaligned: Vec<u8> = core::iter::once(0u8)
                .chain(r1[..bytes_per_row4].iter().copied())
                .collect();
            let r2_unaligned: Vec<u8> = core::iter::once(0u8)
                .chain(r2[..bytes_per_row4].iter().copied())
                .collect();
            let r3_unaligned: Vec<u8> = core::iter::once(0u8)
                .chain(r3[..bytes_per_row4].iter().copied())
                .collect();

            let mut out_swar2 = vec![0u8; row_w];
            let mut out_scal2 = vec![0u8; row_w + 1];
            box2_row_direct(
                fmt,
                &r0[..bytes_per_row2],
                &r1[..bytes_per_row2],
                &mut out_swar2,
                row_w,
            );
            box2_row_direct(
                fmt,
                &r0_unaligned[1..1 + bytes_per_row2],
                &r1_unaligned[1..1 + bytes_per_row2],
                &mut out_scal2[1..],
                row_w,
            );
            assert_eq!(
                out_swar2,
                &out_scal2[1..],
                "{fmt:?} box2 SWAR vs unaligned scalar"
            );

            let mut out_swar4 = vec![0u8; row_w];
            let mut out_scal4 = vec![0u8; row_w + 1];
            box4_row_direct(
                fmt,
                &r0[..bytes_per_row4],
                &r1[..bytes_per_row4],
                &r2[..bytes_per_row4],
                &r3[..bytes_per_row4],
                &mut out_swar4,
                row_w,
            );
            box4_row_direct(
                fmt,
                &r0_unaligned[1..1 + bytes_per_row4],
                &r1_unaligned[1..1 + bytes_per_row4],
                &r2_unaligned[1..1 + bytes_per_row4],
                &r3_unaligned[1..1 + bytes_per_row4],
                &mut out_scal4[1..],
                row_w,
            );
            assert_eq!(
                out_swar4,
                &out_scal4[1..],
                "{fmt:?} box4 SWAR vs unaligned scalar"
            );
        }
    }

    #[test]
    fn strided_yuv420_nv12_nv21_i420_yv12_box_downscale_matches_r8_bit_for_bit() {
        struct OwnedRoBuf(Vec<u8>);
        // SAFETY: `Vec<u8>` heap buffer stays pinned for the lifetime of `OwnedRoBuf`,
        // `cpu_writable()` is false so no mutation occurs through this pointer.
        #[allow(unsafe_code)]
        unsafe impl eidos_core::BufferMemory for OwnedRoBuf {
            fn kind(&self) -> eidos_core::MemoryKind {
                eidos_core::MemoryKind::Host
            }
            fn len(&self) -> usize {
                self.0.len()
            }
            fn cpu_ptr(&self) -> Option<core::ptr::NonNull<u8>> {
                core::ptr::NonNull::new(self.0.as_ptr().cast_mut())
            }
        }

        let (w, h) = (64usize, 48usize);
        let y_stride = w + 32; // Hardware ISP 32-byte padded stride.
        let mut r8 = vec![0u8; w * h];
        for y in 0..h {
            for x in 0..w {
                r8[y * w + x] = ((x * 9 + y * 15 + 23) & 0xff) as u8;
            }
        }
        let ref_r8 = crate::from_bytes(FourCc::R8, w as u32, h as u32, &r8).expect("r8");
        let want_2x = box_downscale_luma(&ref_r8, 4)
            .expect("2x")
            .to_visible_vec()
            .expect("vis");
        let want_4x = box4_downscale_luma_with_executor(&ref_r8, 4, &eidos_core::InlineExecutor)
            .expect("4x")
            .to_visible_vec()
            .expect("vis");

        for fourcc in [
            FourCc::NV12,
            FourCc::NV21,
            FourCc::I420,
            FourCc::YU12,
            FourCc::YV12,
        ] {
            let mut buf = vec![0xA7u8; y_stride * h * 2];
            for y in 0..h {
                buf[y * y_stride..y * y_stride + w].copy_from_slice(&r8[y * w..(y + 1) * w]);
            }
            let src =
                crate::yuv420_in_memory(fourcc, w as u32, h as u32, y_stride, OwnedRoBuf(buf))
                    .expect("yuv420");
            let g2 = box_downscale_luma_with_executor(&src, 4, &TestScopedExecutor(&[1, 1]))
                .expect("2x")
                .to_visible_vec()
                .expect("vis");
            assert_eq!(g2, want_2x, "{fourcc:?} strided 2x");
            let g4 = box4_downscale_luma_with_executor(&src, 4, &TestScopedExecutor(&[1, 1]))
                .expect("4x")
                .to_visible_vec()
                .expect("vis");
            assert_eq!(g4, want_4x, "{fourcc:?} strided 4x");
        }
    }

    #[test]
    fn box8_coarse_row_direct_swar_matches_unaligned_scalar_bit_for_bit() {
        let width = 39usize; // 9 full SWAR groups (36 px) + 3 scalar tail px
        let formats = [
            DirectLumaFormat::Plane1Bpp,
            DirectLumaFormat::Bayer8,
            DirectLumaFormat::Yuyv,
            DirectLumaFormat::Uyvy,
            DirectLumaFormat::Rgb565Le,
            DirectLumaFormat::Rgb565Be,
        ];
        for fmt in formats {
            let row_bytes = width * 8 * fmt.bytes_per_pixel();
            let mut r0_buf = vec![0u8; row_bytes + 8];
            let mut r1_buf = vec![0u8; row_bytes + 8];
            for i in 0..row_bytes {
                r0_buf[i] = ((i * 73 + 19) & 0xff) as u8;
                r1_buf[i] = ((i * 41 + 107) & 0xff) as u8;
            }
            // Aligned slices -> SWAR bulk + scalar tail.
            let mut dst_swar_buf = vec![0u8; width + 8];
            let dst_swar = &mut dst_swar_buf[..width];
            box8_coarse_row_direct(
                fmt,
                &r0_buf[..row_bytes],
                &r1_buf[..row_bytes],
                dst_swar,
                width,
            );

            // Unaligned +1 offset slices -> pure scalar path.
            let mut r0_unaligned = vec![0u8; row_bytes + 4];
            let mut r1_unaligned = vec![0u8; row_bytes + 4];
            r0_unaligned[1..1 + row_bytes].copy_from_slice(&r0_buf[..row_bytes]);
            r1_unaligned[1..1 + row_bytes].copy_from_slice(&r1_buf[..row_bytes]);
            let mut dst_scalar_buf = vec![0u8; width + 4];
            box8_coarse_row_direct(
                fmt,
                &r0_unaligned[1..1 + row_bytes],
                &r1_unaligned[1..1 + row_bytes],
                &mut dst_scalar_buf[1..1 + width],
                width,
            );
            assert_eq!(
                dst_swar,
                &dst_scalar_buf[1..1 + width],
                "box8_coarse_row_direct SWAR vs unaligned scalar mismatch for {fmt:?}"
            );

            // Also verify `box4_coarse_row_direct` SWAR vs unaligned scalar bit-for-bit.
            let row4_bytes = width * 4 * fmt.bytes_per_pixel();
            let mut dst4_swar_buf = vec![0u8; width + 8];
            let dst4_swar = &mut dst4_swar_buf[..width];
            box4_coarse_row_direct(
                fmt,
                &r0_buf[..row4_bytes],
                &r1_buf[..row4_bytes],
                dst4_swar,
                width,
            );
            let mut dst4_scalar_buf = vec![0u8; width + 4];
            box4_coarse_row_direct(
                fmt,
                &r0_unaligned[1..1 + row4_bytes],
                &r1_unaligned[1..1 + row4_bytes],
                &mut dst4_scalar_buf[1..1 + width],
                width,
            );
            assert_eq!(
                dst4_swar,
                &dst4_scalar_buf[1..1 + width],
                "box4_coarse_row_direct SWAR vs unaligned scalar mismatch for {fmt:?}"
            );

            // Also verify `box16_coarse_row_direct` SWAR vs unaligned scalar bit-for-bit.
            let w16 = 19usize;
            let row16_bytes = w16 * 16 * fmt.bytes_per_pixel();
            let r16_0: Vec<u8> = (0..row16_bytes + 8)
                .map(|i| ((i * 53 + 11) & 0xFF) as u8)
                .collect();
            let r16_1: Vec<u8> = (0..row16_bytes + 8)
                .map(|i| ((i * 71 + 29) & 0xFF) as u8)
                .collect();
            let mut r16_0_unaligned = vec![0u8; row16_bytes + 4];
            let mut r16_1_unaligned = vec![0u8; row16_bytes + 4];
            r16_0_unaligned[1..1 + row16_bytes].copy_from_slice(&r16_0[..row16_bytes]);
            r16_1_unaligned[1..1 + row16_bytes].copy_from_slice(&r16_1[..row16_bytes]);
            let mut dst16_swar_buf = vec![0u8; w16 + 8];
            let dst16_swar = &mut dst16_swar_buf[..w16];
            box16_coarse_row_direct(
                fmt,
                &r16_0[..row16_bytes],
                &r16_1[..row16_bytes],
                dst16_swar,
                w16,
            );
            let mut dst16_scalar_buf = vec![0u8; w16 + 4];
            box16_coarse_row_direct(
                fmt,
                &r16_0_unaligned[1..1 + row16_bytes],
                &r16_1_unaligned[1..1 + row16_bytes],
                &mut dst16_scalar_buf[1..1 + w16],
                w16,
            );
            assert_eq!(
                dst16_swar,
                &dst16_scalar_buf[1..1 + w16],
                "box16_coarse_row_direct SWAR vs unaligned scalar mismatch for {fmt:?}"
            );
        }
    }

    #[test]
    fn avg4_yuv422_words_matches_exact_rounded_average_across_all_byte_pairs() {
        for a in 0u16..=255 {
            for b in 0u16..=255 {
                let expected = ((a + b + 1) >> 1) as u8;
                let yuyv = u32::from_le_bytes([a as u8, 0x5A, b as u8, 0xC3]);
                let uyvy = u32::from_le_bytes([0xA5, a as u8, 0x3C, b as u8]);
                let out_yuyv = avg4_yuv422_words::<0>(yuyv, yuyv, yuyv, yuyv).to_le_bytes();
                let out_uyvy = avg4_yuv422_words::<8>(uyvy, uyvy, uyvy, uyvy).to_le_bytes();
                assert_eq!(out_yuyv, [expected; 4]);
                assert_eq!(out_uyvy, [expected; 4]);
            }
        }
    }
}
