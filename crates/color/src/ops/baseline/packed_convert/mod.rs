pub(crate) use super::*;
use eidos_core::FrameLeaseCompat as _;
use eidos_core::FrameRef;

pub(crate) struct PackedColorRowExecution {
    pub(crate) rows: eidos_frame::row_execution::ExecutionSummary,
    pub(crate) src_channels: PackedChannels,
    pub(crate) dst_channels: PackedChannels,
}

pub(crate) fn channel_swap_frame(
    args: ColorConvertArgs<'_>,
) -> EidosResult<PackedColorRowExecution> {
    validate_same_dimensions_ref(args.src, &*args.dst)?;
    let src_class = validate_readable_ref(args.src)?;
    let dst = validate_writable(args.dst)?;
    let src_channels = match src_class {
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
        let rows = eidos_frame::row_execution::copy_visible_plane(args.src, dst_frame, 0)?;
        let height = args.src.plane_shape(0)?.height;
        eidos_frame::backend_tally::note(
            eidos_core::CvBackendKind::ScalarSpecialized,
            width.saturating_mul(height),
        );
        rows.into()
    } else {
        validate_no_alias_if_required_ref(args.src, dst_frame)?;
        let height = args.src.plane_shape(0)?.height;
        // Tight frames convert as whole-row bands, sparing the per-row setup.
        if let Some(src_plane) = args.src.try_as_contiguous_visible_plane(0)?
            && let Some(mut dst_plane) = dst_frame.try_as_contiguous_visible_plane_mut(0)?
        {
            let dst_slice = dst_plane.data();
            let src_row_bytes = width * src_channels.bytes_per_pixel();
            // Byte shuffles are light rows: Rayon's per-call cost ties with
            // them at 640x480 and wins 1.5x from 720p.
            let policy = eidos_frame::row_execution::auto_policy_with_min_bytes(
                dst_slice.len(),
                crate::ops::ROW_PARALLEL_MIN_BYTES,
            );
            let rows = eidos_frame::row_execution::for_each_tight_band_mut(
                dst_slice,
                height,
                width * dst_channels.bytes_per_pixel(),
                policy,
                eidos_frame::row_execution::RowExecutionWorkHint::Balanced,
                |band, dst| {
                    let pixels = width * band.len();
                    let src = &src_plane[band.start * src_row_bytes..band.end * src_row_bytes];
                    let backend = crate::rows::channel_swap_row(plan, pixels, src, dst);
                    eidos_frame::backend_tally::note(backend, pixels);
                    Ok(())
                },
            )?;
            return Ok(PackedColorRowExecution {
                rows,
                src_channels,
                dst_channels,
            });
        }
        let src_rows = args.src.visible_rows(0)?;
        eidos_frame::row_execution::for_each_visible_row_mut(dst_frame, 0, |y, dst_row| {
            let src_row = src_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "packed color conversion source row is outside frame data",
            })?;
            let backend = crate::rows::channel_swap_row(plan, width, src_row.data(), dst_row);
            eidos_frame::backend_tally::note(backend, width);
            Ok(())
        })?
        .into()
    };
    Ok(PackedColorRowExecution {
        rows,
        src_channels,
        dst_channels,
    })
}

/// A packed color-space transform over whole frames that returns the
/// backend it ran.
pub(crate) type PackedColorRows = fn(
    eidos_frame::PackedChannels,
    eidos_frame::PackedChannels,
    usize,
    &eidos_core::VisibleRows<'_>,
    &mut eidos_core::VisibleRowsMut<'_>,
) -> EidosResult<CvBackendKind>;

/// A packed color-space transform of one row of `width` pixels that returns
/// the backend it ran. Row transforms run on the shared row executor, so
/// large frames go to Rayon.
pub(crate) type PackedColorRow = fn(
    eidos_frame::PackedChannels,
    eidos_frame::PackedChannels,
    usize,
    &[u8],
    &mut [u8],
) -> EidosResult<CvBackendKind>;

#[derive(Clone, Copy)]
pub(crate) enum PackedColorTransform {
    Row(PackedColorRow),
    /// Serial frame rows, and the row function the Rayon executor runs when
    /// the automatic scheduler picks it. The frame loops stay the serial
    /// route: through the row executor they measured slower on mixed layouts.
    Split(PackedColorRows, PackedColorRow),
}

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

/// The packed layouts of a conversion's source and destination.
fn packed_channels(
    src: FrameRef<'_>,
    dst: &mut eidos_core::FrameLease,
) -> EidosResult<(PackedChannels, PackedChannels)> {
    let src_class = validate_readable_ref(src)?;
    let dst_class = validate_writable(dst)?.format_class();
    let src_channels = match src_class {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: src.descriptor().fourcc,
            });
        }
    };
    let dst_channels = match dst_class {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: dst.descriptor().fourcc,
            });
        }
    };
    Ok((src_channels, dst_channels))
}

/// Runs `transform` over validated frames and returns the call record.
fn run_packed_transform(
    transform: PackedColorTransform,
    args: ColorConvertArgs<'_>,
    src_channels: PackedChannels,
    dst_channels: PackedChannels,
    width: usize,
) -> EidosResult<CvRun> {
    let input = args.src.descriptor();
    let output_format = args.dst.descriptor().fourcc;
    let src_rows = args.src.visible_rows(0)?;
    let run = |backend| {
        packed_color_run(
            input.fourcc,
            output_format,
            src_channels,
            dst_channels,
            frame_pixels(&input),
            backend,
        )
    };
    let rows = src_rows.len();
    let dst_bytes = width
        .saturating_mul(dst_channels.bytes_per_pixel())
        .saturating_mul(rows);
    // Only native channel splits make the rows bandwidth-bound; the `wide`
    // lanes keep the balanced gate.
    let hint = match transform {
        PackedColorTransform::Split(..) => {
            crate::rows::packed_row_hint(crate::rows::packed_lanes(false))
        }
        PackedColorTransform::Row(_) => eidos_frame::row_execution::RowExecutionWorkHint::Balanced,
    };
    let convert = match transform {
        PackedColorTransform::Split(convert, _)
            if !eidos_frame::row_execution::auto_prefers_rayon_with_hint(rows, dst_bytes, hint) =>
        {
            let mut dst_rows = args.dst.visible_rows_mut(0)?;
            let backend = convert(src_channels, dst_channels, width, &src_rows, &mut dst_rows)?;
            eidos_frame::backend_tally::note(backend, width.saturating_mul(rows));
            return Ok(run(backend));
        }
        PackedColorTransform::Split(_, convert) | PackedColorTransform::Row(convert) => convert,
    };
    // Tight frames convert as whole-row bands, sparing the per-row setup.
    if let Some(src_plane) = args.src.try_as_contiguous_visible_plane(0)?
        && let Some(mut dst_plane) = args.dst.try_as_contiguous_visible_plane_mut(0)?
    {
        let src_row_bytes = width * src_channels.bytes_per_pixel();
        let (execution, backend) =
            eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
                eidos_frame::row_execution::for_each_tight_band_mut(
                    dst_plane.data(),
                    rows,
                    width * dst_channels.bytes_per_pixel(),
                    eidos_frame::row_execution::RowExecutionPolicy::Auto,
                    hint,
                    |band, dst| {
                        let pixels = width * band.len();
                        let src = &src_plane[band.start * src_row_bytes..band.end * src_row_bytes];
                        let backend = convert(src_channels, dst_channels, pixels, src, dst)?;
                        eidos_frame::backend_tally::note(backend, pixels);
                        Ok(())
                    },
                )
            });
        return Ok(execution?.on(run(backend)));
    }
    let (rows, backend) =
        eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
            eidos_frame::row_execution::for_each_visible_row_mut_with_hint(
                args.dst,
                0,
                hint,
                |y, dst_row| {
                    let src_row = src_rows.row(y).ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "packed color conversion source row is outside frame data",
                    })?;
                    let backend =
                        convert(src_channels, dst_channels, width, src_row.data(), dst_row)?;
                    eidos_frame::backend_tally::note(backend, width);
                    Ok(())
                },
            )
        });
    Ok(eidos_frame::row_execution::ExecutionSummary::from(rows?).on(run(backend)))
}

pub(crate) fn convert_packed_color(
    args: ColorConvertArgs<'_>,
    transform: PackedColorTransform,
) -> EidosResult<CvRun> {
    validate_same_dimensions_ref(args.src, &*args.dst)?;
    validate_no_alias_if_required_ref(args.src, args.dst)?;
    let (src_channels, dst_channels) = packed_channels(args.src, args.dst)?;
    let width = args.src.plane_shape(0)?.width;
    run_packed_transform(transform, args, src_channels, dst_channels, width)
}

pub(crate) fn convert_packed_color_prepared(
    plan: PreparedColorConvertPlan,
    args: ColorConvertArgs<'_>,
) -> EidosResult<CvRun> {
    plan.validate_frames(args.src, args.dst)?;
    validate_no_alias_if_required_ref(args.src, args.dst)?;
    let (src_channels, dst_channels) = packed_channels(args.src, args.dst)?;
    if src_channels != plan.src_channels || dst_channels != plan.dst_channels {
        return Err(EidosError::IncompatibleFrames {
            reason: "prepared color conversion plan channel layout does not match frames",
        });
    }
    let transform = match plan.algorithm {
        ColorConversionAlgorithm::RgbToHsv => PackedColorTransform::Row(rgb_to_hsv_row),
        ColorConversionAlgorithm::HsvToRgb => PackedColorTransform::Row(hsv_to_rgb_row),
        ColorConversionAlgorithm::RgbToYcbcr => crate::ops::colorspace::RGB_TO_YCBCR,
        ColorConversionAlgorithm::YcbcrToRgb => crate::ops::colorspace::YCBCR_TO_RGB,
        ColorConversionAlgorithm::RgbToLab => PackedColorTransform::Row(rgb_to_lab_row),
        ColorConversionAlgorithm::LabToRgb => PackedColorTransform::Row(lab_to_rgb_row),
        ColorConversionAlgorithm::RgbToHls => {
            PackedColorTransform::Row(crate::rows::rgb_to_hls_row)
        }
        ColorConversionAlgorithm::HlsToRgb => {
            PackedColorTransform::Row(crate::rows::hls_to_rgb_row)
        }
        ColorConversionAlgorithm::RgbToXyz => {
            PackedColorTransform::Row(crate::rows::rgb_to_xyz_row)
        }
        ColorConversionAlgorithm::XyzToRgb => {
            PackedColorTransform::Row(crate::rows::xyz_to_rgb_row)
        }
        ColorConversionAlgorithm::RgbToLuv => {
            PackedColorTransform::Row(crate::rows::rgb_to_luv_row)
        }
        ColorConversionAlgorithm::LuvToRgb => {
            PackedColorTransform::Row(crate::rows::luv_to_rgb_row)
        }
    };
    run_packed_transform(
        transform,
        args,
        src_channels,
        dst_channels,
        plan.width as usize,
    )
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
    validate_same_dimensions_ref(args.src, &*args.dst)?;
    validate_no_alias_if_required_ref(args.src, args.dst)?;
    validate_roi(args.src, args.roi)?;
    let src_class = validate_readable_ref(args.src)?;
    let dst = validate_writable(args.dst)?;
    let src_channels = match src_class {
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
