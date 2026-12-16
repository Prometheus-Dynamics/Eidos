use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_core::{ColorRange, ColorSpace, FourCc, LumaFrame, MediaFormat, Resolution};

pub fn allocate_luma_area_pyramid(
    width: usize,
    height: usize,
    min_side_length_canonical_img: usize,
) -> EidosResult<Vec<LumaFrame>> {
    let img_area = width.saturating_mul(height).max(1) as f32;
    let min_area = min_side_length_canonical_img
        .max(1)
        .saturating_mul(min_side_length_canonical_img.max(1)) as f32;
    let levels = ((img_area / min_area).log2() / 2.0).max(0.0) as usize;
    let mut pyramid = Vec::with_capacity(levels.saturating_add(1));
    for level in 0..=levels {
        let divisor = 1usize << level;
        pyramid.push(allocate_luma_frame(
            (width / divisor).max(1),
            (height / divisor).max(1),
        )?);
    }
    Ok(pyramid)
}

pub fn build_luma_area_pyramid(
    resizer: &mut NearestResizer,
    src: &LumaFrame,
    pyramid: &mut [LumaFrame],
) -> EidosResult<()> {
    if pyramid.is_empty() {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "luma pyramid must contain at least one level",
        });
    }
    copy_luma_frame(src, &mut pyramid[0])?;
    for level in 1..pyramid.len() {
        let (prev, rest) = pyramid.split_at_mut(level);
        let src_level = &prev[level - 1];
        let dst_level = &mut rest[0];
        resizer.apply(ResizeArgs {
            src: src_level.as_frame().into(),
            dst: dst_level.as_frame_mut(),
            interpolation: Interpolation::Area,
        })?;
    }
    Ok(())
}

fn allocate_luma_frame(width: usize, height: usize) -> EidosResult<LumaFrame> {
    let resolution =
        Resolution::new(width as u32, height as u32).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "luma pyramid dimensions must be non-zero",
        })?;
    let format = MediaFormat::new(
        FourCc::R8,
        resolution,
        ColorSpace::Unknown,
        ColorRange::Unknown,
    );
    Ok(LumaFrame::from_frame_unchecked(
        eidos_core::allocate_host_frame(format, 0, None, None)?,
    ))
}

fn copy_luma_frame(src: &LumaFrame, dst: &mut LumaFrame) -> EidosResult<()> {
    let descriptor = src.as_frame().descriptor();
    if dst.as_frame().descriptor().width != descriptor.width
        || dst.as_frame().descriptor().height != descriptor.height
    {
        return Err(EidosError::IncompatibleFrames {
            reason: "pyramid level 0 dimensions must match source",
        });
    }
    let width = descriptor.width as usize;
    let src_rows = src.as_frame().visible_rows(0)?;
    let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err() {
            return;
        }
        let Some(src_row) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "source row missing while copying luma pyramid level",
            });
            return;
        };
        dst_row.data()[..width].copy_from_slice(&src_row.data()[..width]);
    });
    result
}
