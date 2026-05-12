use super::*;
use crate::threshold::baseline::{otsu_level, threshold_luma_rows, triangle_level};
use crate::threshold::output::allocate_mask_from_spec;
pub struct OtsuThreshold {
    histogram: [u32; 256],
}

impl OtsuThreshold {
    pub fn new() -> Self {
        Self {
            histogram: [0; 256],
        }
    }

    pub fn histogram(&self) -> &[u32; 256] {
        &self.histogram
    }

    pub fn apply(&mut self, args: OtsuThresholdArgs<'_>) -> EidosResult<u8> {
        let source = luma_source(args.src, LumaPolicy::PreferNative)?;
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_mask_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let source_rows = source.rows()?;
        self.build_histogram(source_rows)?;
        let level = otsu_level(&self.histogram);

        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        if source_rows.len() != dst_rows.len() || source_rows.width() != dst_rows.row_bytes() {
            return Err(EidosError::IncompatibleFrames {
                reason: "Otsu source luma shape and destination mask shape differ",
            });
        }
        threshold_luma_rows(level, source_rows, &mut dst_rows)?;
        Ok(level)
    }

    pub fn apply_to_new(
        &mut self,
        src: &FrameLease,
        timestamp: u64,
    ) -> EidosResult<(MaskFrame, u8)> {
        let mut dst = allocate_mask_from_spec(
            src,
            MaskSpec {
                timestamp,
                ..MaskSpec::default()
            },
        )?;
        let level = self.apply(OtsuThresholdArgs { src, dst: &mut dst })?;
        Ok((dst, level))
    }

    fn build_histogram(&mut self, rows: eidos_frame::LumaRows<'_>) -> EidosResult<()> {
        build_histogram_rows(rows, &mut self.histogram)
    }
}

fn build_histogram_rows(
    rows: eidos_frame::LumaRows<'_>,
    histogram: &mut [u32; 256],
) -> EidosResult<()> {
    histogram.fill(0);
    let width = rows.width();
    match rows.kind() {
        LumaSourceKind::Native | LumaSourceKind::Nv12 => {
            for y in 0..rows.len() {
                let row = rows.row(y)?;
                for value in &row.data()[..width] {
                    histogram[*value as usize] = histogram[*value as usize].saturating_add(1);
                }
            }
        }
        LumaSourceKind::Yuyv => {
            for y in 0..rows.len() {
                let row = rows.row(y)?;
                for x in 0..width {
                    let value = row.data()[x * 2];
                    histogram[value as usize] = histogram[value as usize].saturating_add(1);
                }
            }
        }
        LumaSourceKind::PackedColor(channels) => {
            for y in 0..rows.len() {
                let row = rows.row(y)?;
                build_packed_histogram_row(row.data(), width, channels, histogram);
            }
        }
    }
    Ok(())
}

fn build_packed_histogram_row(
    row: &[u8],
    width: usize,
    channels: PackedChannels,
    histogram: &mut [u32; 256],
) {
    match channels {
        PackedChannels::Rgb => {
            for pixel in row.chunks_exact(3).take(width) {
                let value = packed_rgb_luma(pixel[0], pixel[1], pixel[2]);
                histogram[value as usize] = histogram[value as usize].saturating_add(1);
            }
        }
        PackedChannels::Bgr => {
            for pixel in row.chunks_exact(3).take(width) {
                let value = packed_rgb_luma(pixel[2], pixel[1], pixel[0]);
                histogram[value as usize] = histogram[value as usize].saturating_add(1);
            }
        }
        PackedChannels::Rgba => {
            for pixel in row.chunks_exact(4).take(width) {
                let value = packed_rgb_luma(pixel[0], pixel[1], pixel[2]);
                histogram[value as usize] = histogram[value as usize].saturating_add(1);
            }
        }
        PackedChannels::Bgra => {
            for pixel in row.chunks_exact(4).take(width) {
                let value = packed_rgb_luma(pixel[2], pixel[1], pixel[0]);
                histogram[value as usize] = histogram[value as usize].saturating_add(1);
            }
        }
    }
}

#[inline]
fn packed_rgb_luma(r: u8, g: u8, b: u8) -> u8 {
    ((LUMA_R[r as usize] + LUMA_G[g as usize] + LUMA_B[b as usize]) >> 8) as u8
}

const LUMA_R: [u16; 256] = weighted_luma_table(77);
const LUMA_G: [u16; 256] = weighted_luma_table(150);
const LUMA_B: [u16; 256] = weighted_luma_table(29);

const fn weighted_luma_table(weight: u16) -> [u16; 256] {
    let mut table = [0u16; 256];
    let mut index = 0usize;
    while index < 256 {
        table[index] = weight * index as u16;
        index += 1;
    }
    table
}

impl Default for OtsuThreshold {
    fn default() -> Self {
        Self::new()
    }
}

impl TriangleThreshold {
    pub fn new() -> Self {
        Self {
            histogram: [0; 256],
        }
    }

    pub fn histogram(&self) -> &[u32; 256] {
        &self.histogram
    }

    pub fn apply(&mut self, args: OtsuThresholdArgs<'_>) -> EidosResult<u8> {
        let source = luma_source(args.src, LumaPolicy::PreferNative)?;
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_mask_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let source_rows = source.rows()?;
        build_histogram_rows(source_rows, &mut self.histogram)?;
        let level = triangle_level(&self.histogram);
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        threshold_luma_rows(level, source_rows, &mut dst_rows)?;
        Ok(level)
    }
}

impl Default for TriangleThreshold {
    fn default() -> Self {
        Self::new()
    }
}
