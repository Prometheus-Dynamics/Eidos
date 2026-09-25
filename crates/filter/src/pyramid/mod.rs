use crate::{
    EidosResult, FrameToOwnedPyramidArgs, ImagePyramid, ImagePyramidConfig, ImagePyramidOutput,
    LumaFrame,
};
use eidos_core::{
    ColorSpace, CvDimensions, CvInstrumentedOp, CvMetricsLevel, CvMetricsState, CvOperationId,
    CvOperationMetrics, CvPathDeclaration, CvPathKind, CvPathPolicy, EidosError, FourCc,
    FrameAllocation, FrameLease, FrameMutability, FrameResidency, MediaFormat, Resolution,
};
use eidos_frame::{LumaPolicy, LumaSourceKind, luma_source};
use eidos_sampling::sample_luma;

mod fusion;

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

    pub fn with_metrics_level(mut self, level: CvMetricsLevel) -> Self {
        self.set_metrics_level(level);
        self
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
        let dimensions = CvDimensions {
            width: descriptor.width,
            height: descriptor.height,
        };
        let timer = self
            .metrics
            .begin(descriptor.fourcc, FourCc::R8, dimensions, None);
        let path = match descriptor.fourcc {
            FourCc::R8 | FourCc::GREY | FourCc::NV12 => CvPathKind::Native,
            _ => CvPathKind::DerivedLuma,
        };
        self.metrics.select_path(path);
        let result = self.apply_into_impl(args, output);
        if result.is_ok() {
            let (input_pixels, output_pixels) = pyramid_io_pixels(output);
            self.metrics.record_pixels(input_pixels, output_pixels);
            self.metrics.record_io_bytes(input_pixels, output_pixels);
            self.metrics.record_output_items(output.levels.len() as u64);
            self.metrics
                .record_retained_buffer_high_water(output.retained_capacity_bytes());
        }
        self.metrics.finish(timer);
        result
    }

    fn apply_into_impl(
        &mut self,
        args: FrameToOwnedPyramidArgs<'_>,
        output: &mut ImagePyramidOutput,
    ) -> EidosResult<()> {
        if self.config.levels == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "image pyramid must request at least one level",
            });
        }
        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        ensure_luma_level(
            output,
            0,
            src_rows.width() as u32,
            src_rows.len() as u32,
            args.src.meta().timestamp,
        )?;
        let mut first_unbuilt_level = 1;
        if self.config.levels > 1 && src_rows.width() >= 2 && src_rows.len() >= 2 {
            let width = src_rows.width() / 2;
            let height = src_rows.len() / 2;
            ensure_luma_level(
                output,
                1,
                width as u32,
                height as u32,
                args.src.meta().timestamp,
            )?;
            let fused = {
                let (level_zero, level_one_and_after) = output.levels.split_at_mut(1);
                fusion::try_build_first_two_levels(
                    &src_rows,
                    &mut level_zero[0],
                    &mut level_one_and_after[0],
                )?
            };
            if fused {
                first_unbuilt_level = 2;
                if width == 1 && height == 1 {
                    output.levels.truncate(2);
                    return Ok(());
                }
            } else {
                copy_luma_to_frame(src_rows, &mut output.levels[0])?;
            }
        } else {
            copy_luma_to_frame(src_rows, &mut output.levels[0])?;
        }

        for level in first_unbuilt_level..self.config.levels {
            let prev_rows = output.levels[level - 1].as_frame().visible_rows(0)?;
            let width = (prev_rows.row_bytes() / 2).max(1);
            let height = (prev_rows.len() / 2).max(1);
            ensure_luma_level(
                output,
                level,
                width as u32,
                height as u32,
                args.src.meta().timestamp,
            )?;
            let (previous_levels, current_and_after) = output.levels.split_at_mut(level);
            let prev = &previous_levels[level - 1];
            let next = &mut current_and_after[0];
            downsample_luma_level(prev.as_frame(), next, self.config.border)?;
            if width == 1 && height == 1 {
                output.levels.truncate(level + 1);
                break;
            }
        }
        if output.levels.len() > self.config.levels {
            output.levels.truncate(self.config.levels);
        }
        Ok(())
    }
}

impl CvInstrumentedOp for ImagePyramid {
    fn operation_id(&self) -> CvOperationId {
        CvOperationId::FilterImagePyramid
    }

    fn supported_paths(&self) -> &'static [CvPathDeclaration] {
        Self::supported_paths()
    }

    fn metrics_level(&self) -> CvMetricsLevel {
        self.metrics.level()
    }

    fn set_metrics_level(&mut self, level: CvMetricsLevel) {
        self.metrics.set_level(level);
    }

    fn path_policy(&self) -> CvPathPolicy {
        self.metrics.path_policy()
    }

    fn set_path_policy(&mut self, policy: CvPathPolicy) {
        self.metrics.set_path_policy(policy);
    }

    fn metrics(&self) -> &CvOperationMetrics {
        self.metrics.metrics()
    }

    fn reset_metrics(&mut self) {
        self.metrics.reset();
    }
}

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
    downsample_luma_level(src, dst, crate::BorderMode::Clamp)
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
        output.levels[level].as_frame_mut().meta_mut().timestamp = timestamp;
    }
    Ok(())
}

fn allocate_luma_frame(width: u32, height: u32, timestamp: u64) -> EidosResult<LumaFrame> {
    let resolution = Resolution::new(width, height).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "image pyramid level dimensions must be non-zero",
    })?;
    let format = MediaFormat::new(FourCc::R8, resolution, ColorSpace::Unknown);
    let frame = FrameLease::allocate(FrameAllocation {
        format,
        timestamp,
        mutability: FrameMutability::Mutable,
        residency: FrameResidency::HostOwned,
        stride_alignment: None,
        plane_alignment: None,
    })?;
    Ok(LumaFrame::from_frame_unchecked(frame))
}

fn copy_luma_to_frame(src: eidos_frame::LumaRows<'_>, dst: &mut LumaFrame) -> EidosResult<()> {
    let width = src.width();
    let mut rows = dst.as_frame_mut().visible_rows_mut(0)?;
    let mut result = Ok(());
    rows.for_each_row_mut(|y, mut row| {
        if result.is_err() {
            return;
        }
        let src_row = match src.row(y) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let dst = &mut row.data()[..width];
        match src_row.kind() {
            LumaSourceKind::Native | LumaSourceKind::Nv12 => {
                if src_row.data().len() < width {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "native luma row is shorter than pyramid level width",
                    });
                    return;
                }
                dst.copy_from_slice(&src_row.data()[..width]);
            }
            LumaSourceKind::Yuyv => {
                if src_row.data().len() < width.saturating_mul(2) {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "YUYV row is shorter than pyramid level width",
                    });
                    return;
                }
                copy_yuyv_luma_row(src_row.data(), dst);
            }
            LumaSourceKind::PackedColor(_) => {
                if let Err(err) = src_row.copy_luma_to(dst) {
                    result = Err(err);
                }
            }
        }
    });
    result
}

fn downsample_luma_level(
    src: &FrameLease,
    dst: &mut LumaFrame,
    border: crate::BorderMode,
) -> EidosResult<()> {
    let source = luma_source(src, LumaPolicy::PreferNative)?;
    let src_rows = source.rows()?;
    let src_width = src_rows.width();
    let src_height = src_rows.len();
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    let dst_width = dst_rows.row_bytes();
    if border == crate::BorderMode::Clamp
        && matches!(
            src_rows.kind(),
            LumaSourceKind::Native | LumaSourceKind::Nv12
        )
    {
        return downsample_luma_level_clamp_native(src_rows, &mut dst_rows, dst_width);
    }
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut row| {
        if result.is_err() {
            return;
        }
        for x in 0..dst_width {
            let sx = (x * 2) as i32;
            let sy = (y * 2) as i32;
            let mut sum = 0u32;
            for dy in 0..2 {
                for dx in 0..2 {
                    match sample_luma(border, src_rows, src_width, src_height, sx + dx, sy + dy) {
                        Ok(value) => sum += value as u32,
                        Err(err) => {
                            result = Err(err);
                            return;
                        }
                    }
                }
            }
            row.data()[x] = ((sum + 2) / 4).min(255) as u8;
        }
    });
    result
}

fn downsample_luma_level_clamp_native(
    src_rows: eidos_frame::LumaRows<'_>,
    dst_rows: &mut eidos_core::VisibleRowsMut<'_>,
    dst_width: usize,
) -> EidosResult<()> {
    let src_width = src_rows.width();
    let src_height = src_rows.len();
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut row| {
        if result.is_err() {
            return;
        }
        let sy = y * 2;
        let sy1 = (sy + 1).min(src_height.saturating_sub(1));
        let top = match src_rows.row(sy) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let bottom = match src_rows.row(sy1) {
            Ok(row) => row,
            Err(err) => {
                result = Err(err);
                return;
            }
        };
        let top_data = top.data();
        let bottom_data = bottom.data();
        if top_data.len() < src_width || bottom_data.len() < src_width {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "native luma row is shorter than pyramid level width",
            });
            return;
        }
        let dst = &mut row.data()[..dst_width];
        downsample_2x2_native_row(top_data, bottom_data, src_width, dst);
    });
    result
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
