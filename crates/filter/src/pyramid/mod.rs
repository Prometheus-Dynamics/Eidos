use crate::{
    EidosResult, FrameToOwnedPyramidArgs, ImagePyramid, ImagePyramidConfig, ImagePyramidOutput,
    LumaFrame,
};
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{
    CvBackendKind, CvDimensions, CvMetricsState, CvOperationId, CvPathDeclaration, CvPathKind,
    EidosError, FourCc, FrameLease,
};
use eidos_frame::row_execution::{self, ExecutionSummary};
use eidos_frame::{LumaPolicy, LumaSourceKind, luma_source, luma_source_ref};
use eidos_sampling::sample_luma;

mod fusion;
mod vector;

const IMAGE_PYRAMID_PATHS: &[CvPathDeclaration] = &[
    CvPathDeclaration::new(
        CvOperationId::FilterImagePyramid,
        CvPathKind::Native,
        FourCc::R8,
        FourCc::R8,
        1,
        1,
    ),
    CvPathDeclaration::new(
        CvOperationId::FilterImagePyramid,
        CvPathKind::Native,
        FourCc::GREY,
        FourCc::R8,
        1,
        1,
    ),
    CvPathDeclaration::new(
        CvOperationId::FilterImagePyramid,
        CvPathKind::Native,
        FourCc::NV12,
        FourCc::R8,
        1,
        1,
    ),
    CvPathDeclaration::new(
        CvOperationId::FilterImagePyramid,
        CvPathKind::DerivedLuma,
        FourCc::YUYV,
        FourCc::R8,
        2,
        1,
    ),
    CvPathDeclaration::new(
        CvOperationId::FilterImagePyramid,
        CvPathKind::DerivedLuma,
        FourCc::RG24,
        FourCc::R8,
        3,
        1,
    ),
    CvPathDeclaration::new(
        CvOperationId::FilterImagePyramid,
        CvPathKind::DerivedLuma,
        FourCc::RGB3,
        FourCc::R8,
        3,
        1,
    ),
    CvPathDeclaration::new(
        CvOperationId::FilterImagePyramid,
        CvPathKind::DerivedLuma,
        FourCc::BGR3,
        FourCc::R8,
        3,
        1,
    ),
    CvPathDeclaration::new(
        CvOperationId::FilterImagePyramid,
        CvPathKind::DerivedLuma,
        FourCc::BG24,
        FourCc::R8,
        3,
        1,
    ),
    CvPathDeclaration::new(
        CvOperationId::FilterImagePyramid,
        CvPathKind::DerivedLuma,
        FourCc::RGBA,
        FourCc::R8,
        4,
        1,
    ),
    CvPathDeclaration::new(
        CvOperationId::FilterImagePyramid,
        CvPathKind::DerivedLuma,
        FourCc::BGRA,
        FourCc::R8,
        4,
        1,
    ),
];

impl ImagePyramid {
    pub fn new(config: ImagePyramidConfig) -> Self {
        Self {
            config,
            metrics: CvMetricsState::new(CvOperationId::FilterImagePyramid),
        }
    }

    pub fn config(&self) -> ImagePyramidConfig {
        self.config
    }

    pub fn supported_paths() -> &'static [CvPathDeclaration] {
        IMAGE_PYRAMID_PATHS
    }

    pub fn apply(&mut self, args: FrameToOwnedPyramidArgs<'_>) -> EidosResult<ImagePyramidOutput> {
        let mut output = ImagePyramidOutput {
            levels: Vec::with_capacity(self.config.levels),
        };
        self.apply_into(args, &mut output)?;
        Ok(output)
    }

    pub fn apply_into(
        &mut self,
        args: FrameToOwnedPyramidArgs<'_>,
        output: &mut ImagePyramidOutput,
    ) -> EidosResult<()> {
        let descriptor = args.src.descriptor();
        let dimensions = CvDimensions::from(&descriptor);
        let timer = self
            .metrics
            .begin(descriptor.fourcc, FourCc::R8, dimensions, None);
        let path = match descriptor.fourcc {
            FourCc::R8
            | FourCc::GREY
            | FourCc::NV12
            | FourCc::NV21
            | FourCc::I420
            | FourCc::YU12
            | FourCc::YV12 => CvPathKind::Native,
            _ => CvPathKind::DerivedLuma,
        };
        self.metrics.select_path(path);
        // Reduced levels note their backend; level zero is the source luma
        // materialized and does not count (see `crate::backend`).
        let (result, backend) =
            eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
                self.apply_into_impl(args, output)
            });
        if let Ok(executor) = result {
            self.metrics.select_backend(backend);
            executor.record_into(&mut self.metrics);
            let (input_pixels, output_pixels) = pyramid_io_pixels(output);
            self.metrics.record_pixels(input_pixels, output_pixels);
            self.metrics.record_io_bytes(input_pixels, output_pixels);
            self.metrics.record_output_items(output.levels.len() as u64);
            self.metrics
                .record_retained_buffer_high_water(output.retained_capacity_bytes());
        }
        self.metrics.finish(timer);
        result.map(|_| ())
    }

    /// Builds the levels and returns the executor that built them.
    fn apply_into_impl(
        &mut self,
        args: FrameToOwnedPyramidArgs<'_>,
        output: &mut ImagePyramidOutput,
    ) -> EidosResult<ExecutionSummary> {
        if self.config.levels == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "image pyramid must request at least one level",
            });
        }
        let src = luma_source_ref(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        ensure_luma_level(
            output,
            0,
            src_rows.width() as u32,
            src_rows.len() as u32,
            args.src.timestamp_ns(),
        )?;
        let mut first_unbuilt_level = 1;
        let mut executor = ExecutionSummary::serial();
        let (width, height) = (src_rows.width(), src_rows.len());
        // The fused first two levels copy and halve each row pair once: a
        // light kernel, so Rayon bands of pairs take frames past the light
        // kernel size (at 640x480 and 1280x720 four workers ran the levels
        // 1.3-1.9x slower than one).
        let visible_bytes = width.saturating_mul(height);
        let parallel = row_execution::light_kernel_policy(visible_bytes)
            == row_execution::RowExecutionPolicy::Auto
            && row_execution::auto_prefers_rayon_with_hint(
                height,
                visible_bytes,
                PYRAMID_WORK_HINT,
            );
        if self.config.levels > 1 && src_rows.width() >= 2 && src_rows.len() >= 2 {
            let width = src_rows.width() / 2;
            let height = src_rows.len() / 2;
            ensure_luma_level(
                output,
                1,
                width as u32,
                height as u32,
                args.src.timestamp_ns(),
            )?;
            let fused = {
                let (level_zero, level_one_and_after) = output.levels.split_at_mut(1);
                fusion::try_build_first_two_levels(
                    &src_rows,
                    &mut level_zero[0],
                    &mut level_one_and_after[0],
                    parallel,
                )?
            };
            if fused {
                if parallel {
                    executor.merge(ExecutionSummary::from_parallelism(
                        eidos_core::CvParallelismKind::Rayon,
                        rayon_workers(),
                    ));
                }
                first_unbuilt_level = 2;
                if width == 1 && height == 1 {
                    output.levels.truncate(2);
                    return Ok(executor);
                }
            } else {
                copy_luma_to_frame(&src_rows, &mut output.levels[0])?;
            }
        } else {
            copy_luma_to_frame(&src_rows, &mut output.levels[0])?;
        }

        for level in first_unbuilt_level..self.config.levels {
            let (width, height) = {
                let prev_rows = output.levels[level - 1].as_frame().visible_rows(0)?;
                (
                    (prev_rows.row_bytes() / 2).max(1),
                    (prev_rows.len() / 2).max(1),
                )
            };
            ensure_luma_level(
                output,
                level,
                width as u32,
                height as u32,
                args.src.timestamp_ns(),
            )?;
            let (previous_levels, current_and_after) = output.levels.split_at_mut(level);
            let prev = &previous_levels[level - 1];
            let next = &mut current_and_after[0];
            executor.merge(downsample_luma_level(
                prev.as_frame(),
                next,
                self.config.border,
            )?);
            if width == 1 && height == 1 {
                output.levels.truncate(level + 1);
                break;
            }
        }
        if output.levels.len() > self.config.levels {
            output.levels.truncate(self.config.levels);
        }
        Ok(executor)
    }
}

eidos_core::impl_cv_instrumented_op!(ImagePyramid, CvOperationId::FilterImagePyramid);

impl ImagePyramidOutput {
    pub fn retained_capacity_bytes(&self) -> usize {
        self.levels
            .iter()
            .filter_map(|level| {
                level
                    .as_frame()
                    .planes()
                    .first()
                    .map(|plane| plane.data().len())
            })
            .sum()
    }
}

fn pyramid_io_pixels(output: &ImagePyramidOutput) -> (u64, u64) {
    let mut output_pixels = 0u64;
    let mut input_pixels = 0u64;
    for (level, frame) in output.levels.iter().enumerate() {
        let descriptor = frame.as_frame().descriptor();
        let pixels = u64::from(descriptor.width).saturating_mul(u64::from(descriptor.height));
        output_pixels = output_pixels.saturating_add(pixels);
        if level == 0 {
            input_pixels = input_pixels.saturating_add(pixels);
        } else if let Some(prev) = output.levels.get(level - 1) {
            let prev_descriptor = prev.as_frame().descriptor();
            input_pixels = input_pixels.saturating_add(
                u64::from(prev_descriptor.width).saturating_mul(u64::from(prev_descriptor.height)),
            );
        }
    }
    (input_pixels, output_pixels)
}

pub fn downsample_luma_2x_nearest(src: &FrameLease, dst: &mut LumaFrame) -> EidosResult<()> {
    let src = luma_source(src, LumaPolicy::PreferNative)?;
    let src_rows = src.rows()?;
    validate_downsample_2x_destination(src_rows.width(), src_rows.len(), dst)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    let dst_width = dst_rows.row_bytes();
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut row| {
        if result.is_err() {
            return;
        }
        let src_y = (y * 2).min(src_rows.len().saturating_sub(1));
        let src_row = match src_rows.row(src_y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let dst = &mut row.data()[..dst_width];
        match src_row.kind() {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                if src_row.data().len() < src_rows.width() {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "native luma row is shorter than 2x nearest downsample width",
                    });
                    return;
                }
                for (x, out) in dst.iter_mut().enumerate() {
                    *out = src_row.data()[(x * 2).min(src_rows.width().saturating_sub(1))];
                }
            }
            _ => {
                for (x, out) in dst.iter_mut().enumerate() {
                    match src_row.value((x * 2).min(src_rows.width().saturating_sub(1))) {
                        Ok(value) => *out = value,
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    }
                }
            }
        }
    });
    result
}

pub fn downsample_luma_2x_area(src: &FrameLease, dst: &mut LumaFrame) -> EidosResult<()> {
    validate_downsample_2x_destination(
        src.descriptor().width as usize,
        src.descriptor().height as usize,
        dst,
    )?;
    downsample_luma_level(src, dst, crate::BorderMode::Clamp).map(|_| ())
}

fn validate_downsample_2x_destination(
    src_width: usize,
    src_height: usize,
    dst: &LumaFrame,
) -> EidosResult<()> {
    let descriptor = dst.as_frame().descriptor();
    let expected_width = (src_width / 2).max(1);
    let expected_height = (src_height / 2).max(1);
    if descriptor.width as usize != expected_width || descriptor.height as usize != expected_height
    {
        return Err(EidosError::IncompatibleFrames {
            reason: "2x luma downsample destination dimensions must be floor(src / 2), clamped to one pixel",
        });
    }
    Ok(())
}

fn ensure_luma_level(
    output: &mut ImagePyramidOutput,
    level: usize,
    width: u32,
    height: u32,
    timestamp: u64,
) -> EidosResult<()> {
    if output.levels.len() <= level {
        output
            .levels
            .push(allocate_luma_frame(width, height, timestamp)?);
        return Ok(());
    }
    let descriptor = output.levels[level].as_frame().descriptor();
    if descriptor.width != width || descriptor.height != height || descriptor.fourcc != FourCc::R8 {
        output.levels[level] = allocate_luma_frame(width, height, timestamp)?;
    } else {
        let mut entry = *output.levels[level].as_frame().entry();
        entry.timestamp_ns = timestamp;
        output.levels[level]
            .as_frame_mut()
            .set_entry(entry)
            .map_err(|_| EidosError::FrameNotWritable {
                mutability: eidos_core::FrameMutability::ReadOnly,
            })?;
    }
    Ok(())
}

fn allocate_luma_frame(width: u32, height: u32, timestamp: u64) -> EidosResult<LumaFrame> {
    let mut frame = eidos_frame::allocate(FourCc::R8, width, height)?;
    let mut entry = *frame.entry();
    entry.timestamp_ns = timestamp;
    frame
        .set_entry(entry)
        .map_err(|_| EidosError::FrameNotWritable {
            mutability: eidos_core::FrameMutability::ReadOnly,
        })?;
    Ok(LumaFrame::from_frame_unchecked(frame))
}

fn copy_luma_to_frame(
    src: &eidos_frame::LumaRows<'_>,
    dst: &mut LumaFrame,
) -> EidosResult<row_execution::RowExecutionReport> {
    let width = src.width();
    row_execution::for_each_visible_row_mut(dst.as_frame_mut(), 0, |y, row| {
        let src_row = src.row(y)?;
        let dst = &mut row[..width];
        match src_row.kind() {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                let src =
                    src_row
                        .data()
                        .get(..width)
                        .ok_or(EidosError::InvalidFrameDescriptor {
                            reason: "native luma row is shorter than pyramid level width",
                        })?;
                dst.copy_from_slice(src);
            }
            LumaSourceKind::Yuyv => {
                if src_row.data().len() < width.saturating_mul(2) {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "YUYV row is shorter than pyramid level width",
                    });
                }
                copy_yuyv_luma_row(src_row.data(), dst);
            }
            LumaSourceKind::Uyvy | LumaSourceKind::PackedColor(_) => {
                src_row.copy_luma_to(dst)?;
            }
        }
        Ok(())
    })
}

fn downsample_luma_level(
    src: &FrameLease,
    dst: &mut LumaFrame,
    border: crate::BorderMode,
) -> EidosResult<row_execution::RowExecutionReport> {
    let source = luma_source(src, LumaPolicy::PreferNative)?;
    let src_rows = source.rows()?;
    let src_width = src_rows.width();
    let src_height = src_rows.len();
    let dst_width = dst.as_frame().plane_shape(0)?.row_bytes;
    let clamp_native = border == crate::BorderMode::Clamp
        && matches!(
            src_rows.kind(),
            LumaSourceKind::Native | LumaSourceKind::Nv12
        );
    row_execution::for_each_visible_row_mut(dst.as_frame_mut(), 0, |y, row| {
        let row = &mut row[..dst_width];
        if clamp_native {
            let sy = y * 2;
            let top = src_rows.row(sy)?.data();
            let bottom = src_rows
                .row((sy + 1).min(src_height.saturating_sub(1)))?
                .data();
            if top.len() < src_width || bottom.len() < src_width {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "native luma row is shorter than pyramid level width",
                });
            }
            downsample_2x2_row(top, bottom, src_width, row);
            return Ok(());
        }
        for (x, out) in row.iter_mut().enumerate() {
            let sx = (x * 2) as i32;
            let sy = (y * 2) as i32;
            let mut sum = 0u32;
            for dy in 0..2 {
                for dx in 0..2 {
                    sum += sample_luma(border, &src_rows, src_width, src_height, sx + dx, sy + dy)?
                        as u32;
                }
            }
            *out = ((sum + 2) / 4).min(255) as u8;
        }
        eidos_frame::backend_tally::note(CvBackendKind::ScalarSpecialized, dst_width);
        Ok(())
    })
}

/// Extracts the Y bytes from one packed YUYV row.
///
/// Four pixels are compacted from each eight-byte word. This stays in the
/// feature-independent scalar backend while giving LLVM a short, branch-free
/// inner loop on both 64-bit targets. The scalar tail preserves odd widths.
#[inline]
fn copy_yuyv_luma_row(src: &[u8], dst: &mut [u8]) {
    const EVEN_BYTES: u64 = 0x00ff_00ff_00ff_00ff;

    let pixels = dst.len().min(src.len() / 2);
    let word_end = pixels / 4 * 4;
    let mut x = 0usize;
    while x < word_end {
        let offset = x * 2;
        let word = u64::from_le_bytes(
            src[offset..offset + 8]
                .try_into()
                .expect("eight-byte YUYV block"),
        );
        let luma_lanes = word & EVEN_BYTES;
        let packed = pack_u8_from_u16_lanes(luma_lanes);
        dst[x..x + 4].copy_from_slice(&packed.to_le_bytes());
        x += 4;
    }
    while x < pixels {
        dst[x] = src[x * 2];
        x += 1;
    }
}

/// One exact 2x2 area-reduction row of contiguous luma, on the vector layer
/// where [`vector::vector_reduction`] holds; notes the backend of its pixels.
fn downsample_2x2_row(top: &[u8], bottom: &[u8], src_width: usize, dst: &mut [u8]) {
    let width = dst.len();
    if vector::vector_reduction() && 2 * width <= src_width {
        let (columns, backend) = vector::downsample_pairs_row(top, bottom, dst);
        crate::backend::note_vector_row(backend, width, columns);
    } else {
        downsample_2x2_native_row(top, bottom, src_width, dst);
        eidos_frame::backend_tally::note(CvBackendKind::ScalarSpecialized, width);
    }
}

/// Computes one exact 2x2 area-reduction row for contiguous luma.
///
/// The common loop widens four adjacent two-pixel pairs into independent
/// 16-bit lanes, so lane sums cannot carry into one another. Each output is
/// therefore exactly `(a + b + c + d + 2) / 4`, matching the scalar tail and
/// preserving the pyramid's existing tie rule.
#[inline]
fn downsample_2x2_native_row(top: &[u8], bottom: &[u8], src_width: usize, dst: &mut [u8]) {
    const EVEN_BYTES: u64 = 0x00ff_00ff_00ff_00ff;
    const ROUNDING_BIAS: u64 = 0x0002_0002_0002_0002;

    debug_assert!(src_width > 0);
    debug_assert!(top.len() >= src_width);
    debug_assert!(bottom.len() >= src_width);

    let word_end = dst.len().min(src_width / 2) / 4 * 4;
    let mut x = 0usize;
    while x < word_end {
        let offset = x * 2;
        let top_word = u64::from_le_bytes(
            top[offset..offset + 8]
                .try_into()
                .expect("eight-byte top luma block"),
        );
        let bottom_word = u64::from_le_bytes(
            bottom[offset..offset + 8]
                .try_into()
                .expect("eight-byte bottom luma block"),
        );
        let sums = (top_word & EVEN_BYTES)
            + ((top_word >> 8) & EVEN_BYTES)
            + (bottom_word & EVEN_BYTES)
            + ((bottom_word >> 8) & EVEN_BYTES)
            + ROUNDING_BIAS;
        let averages = (sums >> 2) & EVEN_BYTES;
        let packed = pack_u8_from_u16_lanes(averages);
        dst[x..x + 4].copy_from_slice(&packed.to_le_bytes());
        x += 4;
    }

    let last = src_width.saturating_sub(1);
    while x < dst.len() {
        let sx = x * 2;
        let sx1 = (sx + 1).min(last);
        let sum = u32::from(top[sx])
            + u32::from(top[sx1])
            + u32::from(bottom[sx])
            + u32::from(bottom[sx1]);
        dst[x] = ((sum + 2) / 4) as u8;
        x += 1;
    }
}

#[inline(always)]
fn pack_u8_from_u16_lanes(lanes: u64) -> u32 {
    ((lanes & 0x0000_0000_0000_00ff)
        | ((lanes >> 8) & 0x0000_0000_0000_ff00)
        | ((lanes >> 16) & 0x0000_0000_00ff_0000)
        | ((lanes >> 24) & 0x0000_0000_ff00_0000)) as u32
}

#[cfg(test)]
mod tests;

/// Workers of the active Rayon pool (one without Rayon).
fn rayon_workers() -> usize {
    #[cfg(feature = "rayon")]
    {
        rayon::current_num_threads()
    }
    #[cfg(not(feature = "rayon"))]
    {
        1
    }
}

/// Work hint of the parallel pyramid levels. On the CM5 at 1080p the old
/// per-level Rayon rows ran at 0.54-0.69x of the fused serial levels.
pub(crate) const PYRAMID_WORK_HINT: eidos_frame::row_execution::RowExecutionWorkHint =
    eidos_frame::row_execution::RowExecutionWorkHint::LightNative;
