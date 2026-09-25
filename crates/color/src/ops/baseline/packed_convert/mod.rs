pub(crate) use super::*;

pub(crate) struct PackedColorRowExecution {
    pub(crate) rows: eidos_frame::row_execution::RowExecutionReport,
    pub(crate) src_channels: PackedChannels,
    pub(crate) dst_channels: PackedChannels,
}

pub(crate) fn channel_swap_frame(
    args: ColorConvertArgs<'_>,
) -> EidosResult<PackedColorRowExecution> {
    validate_same_dimensions(args.src, args.dst)?;
    let src = validate_readable(args.src)?;
    let dst = validate_writable(args.dst)?;
    let src_channels = match src.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: args.src.descriptor().fourcc,
            });
        }
    };
    let dst_channels = match dst.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: dst.frame().descriptor().fourcc,
            });
        }
    };
    let width = args.src.plane_shape(0)?.width;
    let plan = crate::rows::PackedChannelOrderPlan::new(src_channels, dst_channels);
    let dst_frame = dst.frame();
    let rows = if plan.is_copy() {
        eidos_frame::row_execution::copy_visible_plane(src.frame(), dst_frame, 0)?
    } else {
        validate_no_alias_if_required(src.frame(), dst_frame)?;
        let src_rows = src.frame().visible_rows(0)?;
        eidos_frame::row_execution::for_each_visible_row_mut(dst_frame, 0, |y, dst_row| {
            let src_row = src_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            })?;
            crate::rows::channel_swap_row(plan, width, src_row.data(), dst_row);
            Ok(())
        })?
    };
    Ok(PackedColorRowExecution {
        rows,
        src_channels,
        dst_channels,
    })
}

pub(crate) fn convert_packed_color(
    args: ColorConvertArgs<'_>,
    convert: fn(
        eidos_frame::PackedChannels,
        eidos_frame::PackedChannels,
        usize,
        eidos_core::VisibleRows<'_>,
        &mut eidos_core::VisibleRowsMut<'_>,
    ) -> EidosResult<()>,
) -> EidosResult<()> {
    validate_same_dimensions(args.src, args.dst)?;
    validate_no_alias_if_required(args.src, args.dst)?;
    let src = validate_readable(args.src)?;
    let dst = validate_writable(args.dst)?;
    let src_channels = match src.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: args.src.descriptor().fourcc,
            });
        }
    };
    let dst_channels = match dst.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: dst.frame().descriptor().fourcc,
            });
        }
    };
    let width = args.src.plane_shape(0)?.width;
    let src_rows = args.src.visible_rows(0)?;
    let mut dst_rows = dst.frame().visible_rows_mut(0)?;
    convert(src_channels, dst_channels, width, src_rows, &mut dst_rows)
}

pub(crate) fn convert_packed_color_prepared(
    plan: PreparedColorConvertPlan,
    args: ColorConvertArgs<'_>,
) -> EidosResult<()> {
    plan.validate_frames(args.src, args.dst)?;
    validate_no_alias_if_required(args.src, args.dst)?;
    let src = validate_readable(args.src)?;
    let dst = validate_writable(args.dst)?;
    let src_channels = match src.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: args.src.descriptor().fourcc,
            });
        }
    };
    let dst_channels = match dst.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: dst.frame().descriptor().fourcc,
            });
        }
    };
    if src_channels != plan.src_channels || dst_channels != plan.dst_channels {
        return Err(EidosError::IncompatibleFrames {
            reason: "prepared color conversion plan channel layout does not match frames",
        });
    }
    let width = plan.width as usize;
    let src_rows = args.src.visible_rows(0)?;
    let mut dst_rows = dst.frame().visible_rows_mut(0)?;
    match plan.algorithm {
        ColorConversionAlgorithm::RgbToHsv => {
            rgb_to_hsv_rows(src_channels, dst_channels, width, src_rows, &mut dst_rows)
        }
        ColorConversionAlgorithm::HsvToRgb => {
            hsv_to_rgb_rows(src_channels, dst_channels, width, src_rows, &mut dst_rows)
        }
        ColorConversionAlgorithm::RgbToYcbcr => {
            rgb_to_ycbcr_rows(src_channels, dst_channels, width, src_rows, &mut dst_rows)
        }
        ColorConversionAlgorithm::YcbcrToRgb => {
            ycbcr_to_rgb_rows(src_channels, dst_channels, width, src_rows, &mut dst_rows)
        }
        ColorConversionAlgorithm::RgbToLab => {
            rgb_to_lab_rows(src_channels, dst_channels, width, src_rows, &mut dst_rows)
        }
        ColorConversionAlgorithm::LabToRgb => {
            lab_to_rgb_rows(src_channels, dst_channels, width, src_rows, &mut dst_rows)
        }
    }
}

pub(crate) fn convert_packed_color_roi<F>(
    args: ColorConvertRoiArgs<'_>,
    mut convert: F,
) -> EidosResult<()>
where
    F: FnMut(Rgba8) -> Rgba8,
{
    validate_same_dimensions(args.src, args.dst)?;
    validate_no_alias_if_required(args.src, args.dst)?;
    validate_roi(args.src, args.roi)?;
    let src = validate_readable(args.src)?;
    let dst = validate_writable(args.dst)?;
    let src_channels = match src.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: args.src.descriptor().fourcc,
            });
        }
    };
    let dst_channels = match dst.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: dst.frame().descriptor().fourcc,
            });
        }
    };
    let src_bpp = src_channels.bytes_per_pixel();
    let dst_bpp = dst_channels.bytes_per_pixel();
    let src_rows = args.src.visible_rows(0)?;
    let mut dst_rows = args.dst.visible_rows_mut(0)?;
    let mut result = Ok(());
    dst_rows.for_each_row_mut(|y, mut dst_row| {
        if result.is_err()
            || y < args.roi.y as usize
            || y >= (args.roi.y + args.roi.height) as usize
        {
            return;
        }
        let Some(src_row) = src_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "color ROI conversion source row is outside frame data",
            });
            return;
        };
        for x in args.roi.x as usize..(args.roi.x + args.roi.width) as usize {
            let src_start = x * src_bpp;
            let dst_start = x * dst_bpp;
            let Some(src_pixel) = src_row.data().get(src_start..src_start + src_bpp) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "color ROI conversion source pixel is outside row data",
                });
                return;
            };
            let Some(dst_pixel) = dst_row.data().get_mut(dst_start..dst_start + dst_bpp) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "color ROI conversion destination pixel is outside row data",
                });
                return;
            };
            write_rgba8(
                dst_pixel,
                dst_channels,
                convert(read_rgba8(src_pixel, src_channels)),
            );
        }
    });
    result
}
