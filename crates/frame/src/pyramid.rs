//! Multi-level 2x box-downscaled luma pyramids over Styx `FrameLease`s (A10).

use crate::BayerPattern;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    EidosError, EidosResult, FourCc, FrameLease, FrameMutability, MediaFormat, Resolution,
    allocate_host_frame, box2_row, box4_row,
};

/// Whether `src` is a single-byte-per-pixel plane whose 2×2 / 4×4 box average
/// directly yields grayscale luma: either a native luma plane (`R8`, `GREY`,
/// `NV12` Y plane, etc.) or an 8-bit raw Bayer CFA plane (`RGGB`, `BGGR`,
/// `GRBG`, `GBRG`, `BA81`), where every aligned 2×2 cell holds `R + 2G + B`.
#[inline]
pub fn is_box_downscale_luma_source(src: &FrameLease) -> bool {
    src.has_luma_plane() || BayerPattern::from_fourcc(src.format().code).is_some()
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
    if !is_box_downscale_luma_source(src) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: src.format().code,
        });
    }
    if !dst.has_luma_plane() {
        return Err(EidosError::UnsupportedFormat {
            fourcc: dst.format().code,
        });
    }
    let src_rows = src.visible_rows(0)?;
    let dst_w = src_rows.row_bytes() / 2;
    let dst_h = src_rows.len() / 2;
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
        box2_row_aligned(top.data(), bottom.data(), out.data(), dst_w);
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
    if !is_box_downscale_luma_source(src) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: src.format().code,
        });
    }
    if !dst.has_luma_plane() {
        return Err(EidosError::UnsupportedFormat {
            fourcc: dst.format().code,
        });
    }
    let src_shape = src.plane_shape(0)?;
    let src_w = src_shape.row_bytes;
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
    let needed_src = (dst_h * 2 - 1)
        .checked_mul(src_stride)
        .and_then(|o| o.checked_add(dst_w * 2))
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
    let src_row_width = dst_w * 2;
    exec.run_bands_mut(dst_h, dst_stride, dst_data, |_idx, y_range, dst_band| {
        for (local_y, y) in y_range.enumerate() {
            let top_start = (y * 2) * src_stride;
            let bot_start = (y * 2 + 1) * src_stride;
            let out_start = local_y * dst_stride;
            box2_row_aligned(
                &src_data[top_start..top_start + src_row_width],
                &src_data[bot_start..bot_start + src_row_width],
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
    if !is_box_downscale_luma_source(src) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: src.format().code,
        });
    }
    if !dst.has_luma_plane() {
        return Err(EidosError::UnsupportedFormat {
            fourcc: dst.format().code,
        });
    }
    let src_shape = src.plane_shape(0)?;
    let src_w = src_shape.row_bytes;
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
    let needed_src = (dst_h * 4 - 1)
        .checked_mul(src_stride)
        .and_then(|o| o.checked_add(dst_w * 4))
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
    let src_row_width = dst_w * 4;
    exec.run_bands_mut(dst_h, dst_stride, dst_data, |_idx, y_range, dst_band| {
        for (local_y, y) in y_range.enumerate() {
            let r0 = (y * 4) * src_stride;
            let r1 = (y * 4 + 1) * src_stride;
            let r2 = (y * 4 + 2) * src_stride;
            let r3 = (y * 4 + 3) * src_stride;
            let out_start = local_y * dst_stride;
            box4_row_aligned(
                &src_data[r0..r0 + src_row_width],
                &src_data[r1..r1 + src_row_width],
                &src_data[r2..r2 + src_row_width],
                &src_data[r3..r3 + src_row_width],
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
}
