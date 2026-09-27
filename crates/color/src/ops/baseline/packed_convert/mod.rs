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
        let rows = eidos_frame::row_execution::copy_visible_plane(src.frame(), dst_frame, 0)?;
        let height = args.src.plane_shape(0)?.height;
        eidos_frame::backend_tally::note(
            eidos_core::CvBackendKind::ScalarSpecialized,
            width.saturating_mul(height),
        );
        rows
    } else {
        validate_no_alias_if_required(src.frame(), dst_frame)?;
        let src_rows = src.frame().visible_rows(0)?;
        eidos_frame::row_execution::for_each_visible_row_mut(dst_frame, 0, |y, dst_row| {
            let src_row = src_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            })?;
            let backend = crate::rows::channel_swap_row(plan, width, src_row.data(), dst_row);
            eidos_frame::backend_tally::note(backend, width);
            Ok(())
        })?
    };
    Ok(PackedColorRowExecution {
        rows,
        src_channels,
        dst_channels,
    })
}

/// A packed color-space row transform that returns the backend it ran.
pub(crate) type PackedColorRows = fn(
    eidos_frame::PackedChannels,
    eidos_frame::PackedChannels,
    usize,
    eidos_core::VisibleRows<'_>,
    &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<CvBackendKind>;

/// The call record for a packed conversion of `pixels` pixels.
fn packed_color_run(
    input_format: FourCc,
    output_format: FourCc,
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    pixels: u64,
    backend: CvBackendKind,
) -> CvRun {
    color_run(
        packed_conversion_path(input_format, output_format),
        backend,
        pixels,
        src_channels.bytes_per_pixel(),
        dst_channels.bytes_per_pixel(),
    )
}

pub(crate) fn convert_packed_color(
    args: ColorConvertArgs<'_>,
    convert: PackedColorRows,
) -> EidosResult<CvRun> {
    let input = args.src.descriptor();
    let output_format = args.dst.descriptor().fourcc;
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
    let backend = convert(src_channels, dst_channels, width, src_rows, &mut dst_rows)?;
    Ok(packed_color_run(
        input.fourcc,
        output_format,
        src_channels,
        dst_channels,
        frame_pixels(&input),
        backend,
    ))
}

pub(crate) fn convert_packed_color_prepared(
    plan: PreparedColorConvertPlan,
    args: ColorConvertArgs<'_>,
) -> EidosResult<CvRun> {
    let input = args.src.descriptor();
    let output_format = args.dst.descriptor().fourcc;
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
    let convert: PackedColorRows = match plan.algorithm {
        ColorConversionAlgorithm::RgbToHsv => rgb_to_hsv_rows,
        ColorConversionAlgorithm::HsvToRgb => hsv_to_rgb_rows,
        ColorConversionAlgorithm::RgbToYcbcr => rgb_to_ycbcr_rows,
        ColorConversionAlgorithm::YcbcrToRgb => ycbcr_to_rgb_rows,
        ColorConversionAlgorithm::RgbToLab => rgb_to_lab_rows,
        ColorConversionAlgorithm::LabToRgb => lab_to_rgb_rows,
    };
    let backend = convert(src_channels, dst_channels, width, src_rows, &mut dst_rows)?;
    Ok(packed_color_run(
        input.fourcc,
        output_format,
        src_channels,
        dst_channels,
        frame_pixels(&input),
        backend,
    ))
}

/// Converts `args.roi` pixel by pixel through generic RGBA reads and writes,
/// a plain scalar loop.
pub(crate) fn convert_packed_color_roi<F>(
    args: ColorConvertRoiArgs<'_>,
    mut convert: F,
) -> EidosResult<CvRun>
where
    F: FnMut(Rgba8) -> Rgba8,
{
    let input_format = args.src.descriptor().fourcc;
    let output_format = args.dst.descriptor().fourcc;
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
    result.map(|()| {
        packed_color_run(
            input_format,
            output_format,
            src_channels,
            dst_channels,
            roi_pixels(args.roi),
            CvBackendKind::ScalarSpecialized,
        )
    })
}
