use crate::{
    EidosResult, FrameToOwnedPyramidArgs, ImagePyramid, ImagePyramidConfig, ImagePyramidOutput,
    LumaFrame,
};
use eidos_core::{
    ColorSpace, EidosError, FourCc, FrameAllocation, FrameLease, FrameMutability, FrameResidency,
    MediaFormat, Resolution,
};
use eidos_frame::{LumaPolicy, luma_source};
use eidos_sampling::sample_luma;

impl ImagePyramid {
    pub fn new(config: ImagePyramidConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> ImagePyramidConfig {
        self.config
    }

    pub fn apply(&mut self, args: FrameToOwnedPyramidArgs<'_>) -> EidosResult<ImagePyramidOutput> {
        if self.config.levels == 0 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "image pyramid must request at least one level",
            });
        }
        let src = luma_source(args.src, LumaPolicy::PreferNative)?;
        let src_rows = src.rows()?;
        let mut output = ImagePyramidOutput {
            levels: Vec::with_capacity(self.config.levels),
        };
        let mut current = allocate_luma_frame(
            src_rows.width() as u32,
            src_rows.len() as u32,
            args.src.meta().timestamp,
        )?;
        copy_luma_to_frame(src_rows, &mut current)?;
        output.levels.push(current);

        for level in 1..self.config.levels {
            let prev = output
                .levels
                .get(level - 1)
                .ok_or(EidosError::InvalidFrameDescriptor {
                    reason: "image pyramid previous level is missing",
                })?;
            let prev_rows = prev.as_frame().visible_rows(0)?;
            let width = (prev_rows.row_bytes() / 2).max(1);
            let height = (prev_rows.len() / 2).max(1);
            let mut next =
                allocate_luma_frame(width as u32, height as u32, args.src.meta().timestamp)?;
            downsample_luma_level(prev.as_frame(), &mut next, self.config.border)?;
            output.levels.push(next);
            if width == 1 && height == 1 {
                break;
            }
        }
        Ok(output)
    }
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
        for x in 0..width {
            match src_row.value(x) {
                Ok(value) => row.data()[x] = value,
                Err(err) => {
                    result = Err(err);
                    return;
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
