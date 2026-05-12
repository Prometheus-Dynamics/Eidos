use super::*;
use crate::ops::baseline::{mask_packed_roi, validate_roi};
impl ColorMask {
    pub fn new(config: ColorMaskConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> &ColorMaskConfig {
        &self.config
    }

    pub fn apply(&mut self, args: ColorMaskArgs<'_>) -> EidosResult<()> {
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_mask_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;

        let src = validate_readable(args.src)?;
        let format_class = src.format_class();
        match format_class {
            FrameFormatClass::PackedColor(channels) => {
                let src_rows = args.src.visible_rows(0)?;
                let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
                let src_width = args.src.plane_shape(0)?.width;
                if src_rows.len() != dst_rows.len() || src_width != dst_rows.row_bytes() {
                    return Err(EidosError::IncompatibleFrames {
                        reason: "color mask source pixels and destination mask shape differ",
                    });
                }
                mask_rows(&self.config, channels, src_width, src_rows, &mut dst_rows)
            }
            FrameFormatClass::Yuyv => {
                let src_rows = args.src.visible_rows(0)?;
                let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
                let src_width = args.src.descriptor().width as usize;
                if src_rows.len() != dst_rows.len() || src_width != dst_rows.row_bytes() {
                    return Err(EidosError::IncompatibleFrames {
                        reason: "YUYV color mask source pixels and destination mask shape differ",
                    });
                }
                mask_yuyv_rows(&self.config, src_width, src_rows, &mut dst_rows)
            }
            FrameFormatClass::Nv12 => {
                let y_rows = args.src.visible_rows(0)?;
                let uv_rows = args.src.visible_rows(1)?;
                let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
                let src_width = args.src.descriptor().width as usize;
                if y_rows.len() != dst_rows.len() || src_width != dst_rows.row_bytes() {
                    return Err(EidosError::IncompatibleFrames {
                        reason: "NV12 color mask source pixels and destination mask shape differ",
                    });
                }
                mask_nv12_rows(&self.config, src_width, y_rows, uv_rows, &mut dst_rows)
            }
            _ => Err(EidosError::UnsupportedFormat {
                fourcc: args.src.descriptor().fourcc,
            }),
        }
    }

    pub fn apply_roi(&mut self, args: ColorMaskRoiArgs<'_>) -> EidosResult<()> {
        validate_same_dimensions(args.src, args.dst.as_frame())?;
        validate_mask_dst(args.dst)?;
        validate_no_alias_if_required(args.src, args.dst.as_frame())?;
        validate_writable(args.dst.as_frame_mut())?;
        let src = validate_readable(args.src)?;
        let channels = match src.format_class() {
            FrameFormatClass::PackedColor(channels) => channels,
            _ => {
                return Err(EidosError::UnsupportedFormat {
                    fourcc: args.src.descriptor().fourcc,
                });
            }
        };
        validate_roi(args.src, args.roi)?;
        mask_packed_roi(&self.config, channels, args.src, args.dst, args.roi)
    }

    pub fn apply_masked(&mut self, args: ColorMaskMaskedArgs<'_>) -> EidosResult<()> {
        self.apply(ColorMaskArgs {
            src: args.src,
            dst: args.dst,
        })?;
        validate_same_dimensions(args.gate.as_frame(), args.dst.as_frame())?;
        validate_mask_dst(args.gate)?;
        let width = args.dst.as_frame().plane_shape(0)?.width;
        let gate_rows = args.gate.as_frame().visible_rows(0)?;
        let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
        dst_rows.for_each_row_mut(|y, mut row| {
            if let Some(gate_row) = gate_rows.row(y) {
                for x in 0..width {
                    if gate_row.data()[x] == 0 {
                        row.data()[x] = 0;
                    }
                }
            }
        });
        Ok(())
    }
}
