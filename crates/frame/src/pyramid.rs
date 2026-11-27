//! Multi-level 2x box-downscaled luma pyramids over Styx `FrameLease`s (A10).

use crate::BayerPattern;
use crate::rgb565::rgb565_to_luma_u8;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    EidosError, EidosResult, FOURCC_RGB565, FOURCC_RGB565_BE, FourCc, FrameLease, FrameMutability,
    MediaFormat, Resolution, allocate_host_frame, box2_row, box4_row,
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
    pub fn from_frame(frame: &FrameLease) -> Option<Self> {
        Self::from_fourcc(frame.format().code)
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
pub fn is_box_downscale_luma_source(src: &FrameLease) -> bool {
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
            let (t_pre, t_u32, _) = unsafe { top[..aligned_src].align_to::<u32>() };
            let (b_pre, b_u32, _) = unsafe { bottom[..aligned_src].align_to::<u32>() };
            let (d_pre, d_u32, _) = unsafe { dst[..aligned_px].align_to_mut::<u32>() };
            debug_assert!(t_pre.is_empty() && b_pre.is_empty() && d_pre.is_empty());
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
            let _ = (t_pre, t_u32, b_pre, b_u32, d_pre, d_u32);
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
            let (p0, w0, _) = unsafe { r0[..aligned_src].align_to::<u32>() };
            let (p1, w1, _) = unsafe { r1[..aligned_src].align_to::<u32>() };
            let (p2, w2, _) = unsafe { r2[..aligned_src].align_to::<u32>() };
            let (p3, w3, _) = unsafe { r3[..aligned_src].align_to::<u32>() };
            let (pd, wd, _) = unsafe { dst[..aligned_px].align_to_mut::<u32>() };
            debug_assert!(
                p0.is_empty() && p1.is_empty() && p2.is_empty() && p3.is_empty() && pd.is_empty()
            );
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

/// 2×2 box downscale row kernel directly from any [`DirectLumaFormat`]
/// (`Plane1Bpp`, `Bayer8`, `Yuyv`, `Uyvy`, `Rgb565Le`, `Rgb565Be`) into `dst[..width]`.
///
/// `top` and `bottom` must have at least `width * 2 * fmt.bytes_per_pixel()` bytes.
#[inline]
pub fn box2_row_direct(
    fmt: DirectLumaFormat,
    top: &[u8],
    bottom: &[u8],
    dst: &mut [u8],
    width: usize,
) {
    match fmt {
        DirectLumaFormat::Plane1Bpp | DirectLumaFormat::Bayer8 => {
            box2_row_aligned(top, bottom, dst, width);
        }
        DirectLumaFormat::Yuyv => {
            let need = width * 4;
            for ((t, b), out) in top[..need]
                .chunks_exact(4)
                .zip(bottom[..need].chunks_exact(4))
                .zip(dst[..width].iter_mut())
            {
                let sum = u16::from(t[0]) + u16::from(t[2]) + u16::from(b[0]) + u16::from(b[2]);
                *out = ((sum + 2) >> 2) as u8;
            }
        }
        DirectLumaFormat::Uyvy => {
            let need = width * 4;
            for ((t, b), out) in top[..need]
                .chunks_exact(4)
                .zip(bottom[..need].chunks_exact(4))
                .zip(dst[..width].iter_mut())
            {
                let sum = u16::from(t[1]) + u16::from(t[3]) + u16::from(b[1]) + u16::from(b[3]);
                *out = ((sum + 2) >> 2) as u8;
            }
        }
        DirectLumaFormat::Rgb565Le => {
            let need = width * 4;
            for ((t, b), out) in top[..need]
                .chunks_exact(4)
                .zip(bottom[..need].chunks_exact(4))
                .zip(dst[..width].iter_mut())
            {
                let sum = u16::from(rgb565_to_luma_u8(u16::from_le_bytes([t[0], t[1]])))
                    + u16::from(rgb565_to_luma_u8(u16::from_le_bytes([t[2], t[3]])))
                    + u16::from(rgb565_to_luma_u8(u16::from_le_bytes([b[0], b[1]])))
                    + u16::from(rgb565_to_luma_u8(u16::from_le_bytes([b[2], b[3]])));
                *out = ((sum + 2) >> 2) as u8;
            }
        }
        DirectLumaFormat::Rgb565Be => {
            let need = width * 4;
            for ((t, b), out) in top[..need]
                .chunks_exact(4)
                .zip(bottom[..need].chunks_exact(4))
                .zip(dst[..width].iter_mut())
            {
                let sum = u16::from(rgb565_to_luma_u8(u16::from_be_bytes([t[0], t[1]])))
                    + u16::from(rgb565_to_luma_u8(u16::from_be_bytes([t[2], t[3]])))
                    + u16::from(rgb565_to_luma_u8(u16::from_be_bytes([b[0], b[1]])))
                    + u16::from(rgb565_to_luma_u8(u16::from_be_bytes([b[2], b[3]])));
                *out = ((sum + 2) >> 2) as u8;
            }
        }
    }
}

/// 4×4 box downscale row kernel directly from any [`DirectLumaFormat`]
/// (`Plane1Bpp`, `Bayer8`, `Yuyv`, `Uyvy`, `Rgb565Le`, `Rgb565Be`) into `dst[..width]`.
///
/// `r0..r3` must each have at least `width * 4 * fmt.bytes_per_pixel()` bytes.
#[inline]
pub fn box4_row_direct(
    fmt: DirectLumaFormat,
    r0: &[u8],
    r1: &[u8],
    r2: &[u8],
    r3: &[u8],
    dst: &mut [u8],
    width: usize,
) {
    match fmt {
        DirectLumaFormat::Plane1Bpp | DirectLumaFormat::Bayer8 => {
            box4_row_aligned(r0, r1, r2, r3, dst, width);
        }
        DirectLumaFormat::Yuyv => {
            let need = width * 8;
            let row_sum = |r: &[u8]| -> u16 {
                u16::from(r[0]) + u16::from(r[2]) + u16::from(r[4]) + u16::from(r[6])
            };
            for ((((a, b), c), d), out) in r0[..need]
                .chunks_exact(8)
                .zip(r1[..need].chunks_exact(8))
                .zip(r2[..need].chunks_exact(8))
                .zip(r3[..need].chunks_exact(8))
                .zip(dst[..width].iter_mut())
            {
                let sum = row_sum(a) + row_sum(b) + row_sum(c) + row_sum(d);
                *out = ((sum + 8) >> 4) as u8;
            }
        }
        DirectLumaFormat::Uyvy => {
            let need = width * 8;
            let row_sum = |r: &[u8]| -> u16 {
                u16::from(r[1]) + u16::from(r[3]) + u16::from(r[5]) + u16::from(r[7])
            };
            for ((((a, b), c), d), out) in r0[..need]
                .chunks_exact(8)
                .zip(r1[..need].chunks_exact(8))
                .zip(r2[..need].chunks_exact(8))
                .zip(r3[..need].chunks_exact(8))
                .zip(dst[..width].iter_mut())
            {
                let sum = row_sum(a) + row_sum(b) + row_sum(c) + row_sum(d);
                *out = ((sum + 8) >> 4) as u8;
            }
        }
        DirectLumaFormat::Rgb565Le => {
            let need = width * 8;
            let row_sum = |r: &[u8]| -> u16 {
                u16::from(rgb565_to_luma_u8(u16::from_le_bytes([r[0], r[1]])))
                    + u16::from(rgb565_to_luma_u8(u16::from_le_bytes([r[2], r[3]])))
                    + u16::from(rgb565_to_luma_u8(u16::from_le_bytes([r[4], r[5]])))
                    + u16::from(rgb565_to_luma_u8(u16::from_le_bytes([r[6], r[7]])))
            };
            for ((((a, b), c), d), out) in r0[..need]
                .chunks_exact(8)
                .zip(r1[..need].chunks_exact(8))
                .zip(r2[..need].chunks_exact(8))
                .zip(r3[..need].chunks_exact(8))
                .zip(dst[..width].iter_mut())
            {
                let sum = row_sum(a) + row_sum(b) + row_sum(c) + row_sum(d);
                *out = ((sum + 8) >> 4) as u8;
            }
        }
        DirectLumaFormat::Rgb565Be => {
            let need = width * 8;
            let row_sum = |r: &[u8]| -> u16 {
                u16::from(rgb565_to_luma_u8(u16::from_be_bytes([r[0], r[1]])))
                    + u16::from(rgb565_to_luma_u8(u16::from_be_bytes([r[2], r[3]])))
                    + u16::from(rgb565_to_luma_u8(u16::from_be_bytes([r[4], r[5]])))
                    + u16::from(rgb565_to_luma_u8(u16::from_be_bytes([r[6], r[7]])))
            };
            for ((((a, b), c), d), out) in r0[..need]
                .chunks_exact(8)
                .zip(r1[..need].chunks_exact(8))
                .zip(r2[..need].chunks_exact(8))
                .zip(r3[..need].chunks_exact(8))
                .zip(dst[..width].iter_mut())
            {
                let sum = row_sum(a) + row_sum(b) + row_sum(c) + row_sum(d);
                *out = ((sum + 8) >> 4) as u8;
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
    box_downscale_luma_into(src, &mut dst)?;
    Ok(dst)
}

/// Downscales `src`'s luma (or raw Bayer8) plane 2x using a 2x2 box average
/// into pre-allocated `dst` without allocating.
pub fn box_downscale_luma_into(src: &FrameLease, dst: &mut FrameLease) -> EidosResult<()> {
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
pub fn box_downscale_luma_with_executor(
    src: &FrameLease,
    stride_align: usize,
    exec: &impl eidos_core::BandExecutor,
) -> EidosResult<FrameLease> {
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
pub fn box_downscale_luma_into_with_executor(
    src: &FrameLease,
    dst: &mut FrameLease,
    exec: &impl eidos_core::BandExecutor,
) -> EidosResult<()> {
    if exec.worker_count() <= 1 {
        return box_downscale_luma_into(src, dst);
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
pub fn box4_downscale_luma_with_executor(
    src: &FrameLease,
    stride_align: usize,
    exec: &impl eidos_core::BandExecutor,
) -> EidosResult<FrameLease> {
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
pub fn box4_downscale_luma_into_with_executor(
    src: &FrameLease,
    dst: &mut FrameLease,
    exec: &impl eidos_core::BandExecutor,
) -> EidosResult<()> {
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
            assert_eq!(g2, want_565_2x, "{fourcc:?} 2x");
            let g4 = box4_downscale_luma_with_executor(&src, 4, &TestScopedExecutor(&[1, 1]))
                .expect("4x")
                .to_visible_vec()
                .expect("vis");
            assert_eq!(g4, want_565_4x, "{fourcc:?} 4x");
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
}
