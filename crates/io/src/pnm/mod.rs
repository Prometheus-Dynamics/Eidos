use super::*;
pub(super) fn write_debug_preview(
    frame: &FrameLease,
    directory: &Path,
) -> EidosResult<Option<String>> {
    match frame.descriptor().fourcc {
        FourCc::R8 | FourCc::GREY => {
            let filename = "preview.pgm";
            write_pgm(WriteDebugImage {
                frame,
                path: directory.join(filename),
            })?;
            Ok(Some(filename.to_owned()))
        }
        FourCc::RG24 | FourCc::RGB3 | FourCc::BGR3 | FourCc::BG24 | FourCc::RGBA | FourCc::BGRA => {
            let filename = "preview.ppm";
            write_ppm(WriteDebugImage {
                frame,
                path: directory.join(filename),
            })?;
            Ok(Some(filename.to_owned()))
        }
        _ => Ok(None),
    }
}

pub fn write_pgm<P: AsRef<Path>>(args: WriteDebugImage<'_, P>) -> EidosResult<()> {
    write_pgm_with_report(args).map(|_| ())
}

pub fn write_pgm_with_report<P: AsRef<Path>>(
    args: WriteDebugImage<'_, P>,
) -> EidosResult<DebugImageWriteReport> {
    let fourcc = args.frame.descriptor().fourcc;
    if !matches!(fourcc, eidos_core::FourCc::R8 | eidos_core::FourCc::GREY) {
        return Err(EidosError::UnsupportedFormat { fourcc });
    }
    args.frame.validate_plane_layouts()?;
    let descriptor = args.frame.descriptor();
    let mut file = File::create(args.path)?;
    write!(
        file,
        "P5\n{} {}\n255\n",
        descriptor.width, descriptor.height
    )?;
    let shape = args.frame.plane_shape(0)?;
    for row in args.frame.visible_rows(0)?.iter().take(shape.height) {
        file.write_all(row.data())?;
    }
    Ok(DebugImageWriteReport {
        schema_version: 1,
        source_fourcc: trim_fourcc(fourcc),
        output_format: "PGM".to_owned(),
        output_channels: "Y".to_owned(),
        converted_channels: false,
        dropped_alpha: false,
        operations: Vec::new(),
    })
}

pub fn write_pgm_roi<P: AsRef<Path>>(args: WriteDebugImageRoi<'_, P>) -> EidosResult<()> {
    write_pgm_roi_with_report(args).map(|_| ())
}

pub fn write_pgm_roi_with_report<P: AsRef<Path>>(
    args: WriteDebugImageRoi<'_, P>,
) -> EidosResult<DebugImageWriteReport> {
    let fourcc = args.frame.descriptor().fourcc;
    if !matches!(fourcc, eidos_core::FourCc::R8 | eidos_core::FourCc::GREY) {
        return Err(EidosError::UnsupportedFormat { fourcc });
    }
    args.frame.validate_plane_layouts()?;
    let roi = roi_view(args.frame, args.roi)?;
    let rows = roi.luma_rows(LumaPolicy::PreferNative)?;
    let mut file = File::create(args.path)?;
    write!(file, "P5\n{} {}\n255\n", args.roi.width, args.roi.height)?;
    for y in 0..rows.len() {
        let row = rows.row(y)?;
        for x in 0..row.width() {
            file.write_all(&[row.value(x)?])?;
        }
    }
    Ok(DebugImageWriteReport {
        schema_version: 1,
        source_fourcc: trim_fourcc(fourcc),
        output_format: "PGM".to_owned(),
        output_channels: "Y".to_owned(),
        converted_channels: false,
        dropped_alpha: false,
        operations: vec!["crop ROI".to_owned()],
    })
}

pub fn write_ppm<P: AsRef<Path>>(args: WriteDebugImage<'_, P>) -> EidosResult<()> {
    write_ppm_with_report(args).map(|_| ())
}

pub fn write_ppm_with_report<P: AsRef<Path>>(
    args: WriteDebugImage<'_, P>,
) -> EidosResult<DebugImageWriteReport> {
    let fourcc = args.frame.descriptor().fourcc;
    args.frame.validate_plane_layouts()?;
    let descriptor = args.frame.descriptor();
    let channels = match fourcc {
        eidos_core::FourCc::RG24 | eidos_core::FourCc::RGB3 => PackedDebugChannels::Rgb,
        eidos_core::FourCc::BGR3 | eidos_core::FourCc::BG24 => PackedDebugChannels::Bgr,
        eidos_core::FourCc::RGBA => PackedDebugChannels::Rgba,
        eidos_core::FourCc::BGRA => PackedDebugChannels::Bgra,
        _ => return Err(EidosError::UnsupportedFormat { fourcc }),
    };
    let mut file = File::create(args.path)?;
    write!(
        file,
        "P6\n{} {}\n255\n",
        descriptor.width, descriptor.height
    )?;
    let width = descriptor.width as usize;
    let bpp = channels.bytes_per_pixel();
    for row in args
        .frame
        .visible_rows(0)?
        .iter()
        .take(descriptor.height as usize)
    {
        for pixel in row.data().chunks_exact(bpp).take(width) {
            match channels {
                PackedDebugChannels::Rgb | PackedDebugChannels::Rgba => {
                    file.write_all(&pixel[0..3])?;
                }
                PackedDebugChannels::Bgr | PackedDebugChannels::Bgra => {
                    file.write_all(&[pixel[2], pixel[1], pixel[0]])?;
                }
            }
        }
    }
    Ok(ppm_debug_write_report(fourcc, channels))
}

pub fn write_ppm_roi<P: AsRef<Path>>(args: WriteDebugImageRoi<'_, P>) -> EidosResult<()> {
    write_ppm_roi_with_report(args).map(|_| ())
}

pub fn write_ppm_roi_with_report<P: AsRef<Path>>(
    args: WriteDebugImageRoi<'_, P>,
) -> EidosResult<DebugImageWriteReport> {
    let fourcc = args.frame.descriptor().fourcc;
    args.frame.validate_plane_layouts()?;
    let expected_channels = match fourcc {
        eidos_core::FourCc::RG24 | eidos_core::FourCc::RGB3 => PackedDebugChannels::Rgb,
        eidos_core::FourCc::BGR3 | eidos_core::FourCc::BG24 => PackedDebugChannels::Bgr,
        eidos_core::FourCc::RGBA => PackedDebugChannels::Rgba,
        eidos_core::FourCc::BGRA => PackedDebugChannels::Bgra,
        _ => return Err(EidosError::UnsupportedFormat { fourcc }),
    };
    let roi = roi_view(args.frame, args.roi)?;
    let rows = roi.packed_color_rows()?;
    debug_assert_eq!(
        rows.channels().bytes_per_pixel(),
        expected_channels.bytes_per_pixel()
    );
    let mut file = File::create(args.path)?;
    write!(file, "P6\n{} {}\n255\n", args.roi.width, args.roi.height)?;
    for y in 0..rows.len() {
        let row = rows.row(y)?;
        for x in 0..row.width() {
            let pixel = row.pixel(x)?;
            match expected_channels {
                PackedDebugChannels::Rgb | PackedDebugChannels::Rgba => {
                    file.write_all(&pixel[0..3])?;
                }
                PackedDebugChannels::Bgr | PackedDebugChannels::Bgra => {
                    file.write_all(&[pixel[2], pixel[1], pixel[0]])?;
                }
            }
        }
    }
    let mut report = ppm_debug_write_report(fourcc, expected_channels);
    report.operations.push("crop ROI".to_owned());
    Ok(report)
}

pub fn write_debug_image_report(
    path: impl AsRef<Path>,
    report: &DebugImageWriteReport,
) -> EidosResult<()> {
    let file = File::create(path)?;
    serde_json::to_writer_pretty(file, report).map_err(std::io::Error::other)?;
    Ok(())
}

pub fn load_pgm<P: AsRef<Path>>(args: LoadDebugImage<P>) -> EidosResult<FrameLease> {
    load_pgm_with_report(args).map(|(frame, _)| frame)
}

pub fn load_pgm_with_report<P: AsRef<Path>>(
    args: LoadDebugImage<P>,
) -> EidosResult<(FrameLease, DebugImageLoadReport)> {
    let bytes = fs::read(args.path)?;
    let (header, pixels) = parse_pnm(&bytes, b"P5", 1)?;
    let resolution =
        Resolution::new(header.width, header.height).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "PGM width and height must be non-zero",
        })?;
    let frame = build_single_plane_frame(
        FourCc::R8,
        resolution,
        ColorSpace::Unknown,
        args.timestamp,
        header.width as usize,
        pixels,
    )?;
    let metrics = decode_metrics(
        CvOperationId::IoPgmDecode,
        FourCc::R8,
        header,
        bytes.len(),
        pixels.len(),
    );
    Ok((
        frame,
        DebugImageLoadReport {
            schema_version: 1,
            source_format: "PGM".to_owned(),
            output_fourcc: trim_fourcc(FourCc::R8),
            output_channels: "Y".to_owned(),
            width: header.width,
            height: header.height,
            encoded_bytes_read: bytes.len(),
            decoded_bytes_written: pixels.len(),
            converted_channels: false,
            materialized_intermediate: false,
            metrics,
        },
    ))
}

pub fn load_ppm<P: AsRef<Path>>(args: LoadDebugImage<P>) -> EidosResult<FrameLease> {
    load_ppm_with_report(args).map(|(frame, _)| frame)
}

pub fn load_ppm_with_report<P: AsRef<Path>>(
    args: LoadDebugImage<P>,
) -> EidosResult<(FrameLease, DebugImageLoadReport)> {
    let bytes = fs::read(args.path)?;
    let (header, pixels) = parse_pnm(&bytes, b"P6", 3)?;
    let resolution =
        Resolution::new(header.width, header.height).ok_or(EidosError::InvalidFrameDescriptor {
            reason: "PPM width and height must be non-zero",
        })?;
    let frame = build_single_plane_frame(
        FourCc::RGB3,
        resolution,
        ColorSpace::Srgb,
        args.timestamp,
        header.width as usize * 3,
        pixels,
    )?;
    let metrics = decode_metrics(
        CvOperationId::IoPpmDecode,
        FourCc::RGB3,
        header,
        bytes.len(),
        pixels.len(),
    );
    Ok((
        frame,
        DebugImageLoadReport {
            schema_version: 1,
            source_format: "PPM".to_owned(),
            output_fourcc: trim_fourcc(FourCc::RGB3),
            output_channels: "RGB".to_owned(),
            width: header.width,
            height: header.height,
            encoded_bytes_read: bytes.len(),
            decoded_bytes_written: pixels.len(),
            converted_channels: false,
            materialized_intermediate: false,
            metrics,
        },
    ))
}

fn decode_metrics(
    operation_id: CvOperationId,
    output_format: FourCc,
    header: PnmHeader,
    encoded_bytes: usize,
    decoded_bytes: usize,
) -> CvOperationMetrics {
    let mut state = eidos_core::CvMetricsState::new(operation_id);
    state.set_level(eidos_core::CvMetricsLevel::Summary);
    let timer = state.begin_output_only(
        output_format,
        CvDimensions {
            width: header.width,
            height: header.height,
        },
        None,
    );
    state.select_path(CvPathKind::Native);
    state.select_backend(CvBackendKind::Scalar);
    state.record_pixels(0, u64::from(header.width) * u64::from(header.height));
    state.record_io_bytes(encoded_bytes as u64, decoded_bytes as u64);
    state.record_allocated_output(decoded_bytes);
    state.finish(timer);
    state.metrics().clone()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PackedDebugChannels {
    Rgb,
    Bgr,
    Rgba,
    Bgra,
}

impl PackedDebugChannels {
    fn bytes_per_pixel(self) -> usize {
        match self {
            Self::Rgb | Self::Bgr => 3,
            Self::Rgba | Self::Bgra => 4,
        }
    }
}

pub(super) fn ppm_debug_write_report(
    fourcc: FourCc,
    channels: PackedDebugChannels,
) -> DebugImageWriteReport {
    let mut operations = Vec::new();
    if matches!(
        channels,
        PackedDebugChannels::Bgr | PackedDebugChannels::Bgra
    ) {
        operations.push("reorder BGR to RGB".to_owned());
    }
    if matches!(
        channels,
        PackedDebugChannels::Rgba | PackedDebugChannels::Bgra
    ) {
        operations.push("drop alpha channel".to_owned());
    }
    DebugImageWriteReport {
        schema_version: 1,
        source_fourcc: trim_fourcc(fourcc),
        output_format: "PPM".to_owned(),
        output_channels: "RGB".to_owned(),
        converted_channels: !operations.is_empty(),
        dropped_alpha: matches!(
            channels,
            PackedDebugChannels::Rgba | PackedDebugChannels::Bgra
        ),
        operations,
    }
}

pub(super) fn trim_fourcc(fourcc: FourCc) -> String {
    fourcc.to_string().trim_end().to_owned()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PnmHeader {
    width: u32,
    height: u32,
}

pub(super) fn parse_pnm<'a>(
    bytes: &'a [u8],
    expected_magic: &[u8],
    channels: usize,
) -> EidosResult<(PnmHeader, &'a [u8])> {
    let mut cursor = 0usize;
    let magic = next_pnm_token(bytes, &mut cursor).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "PNM header is missing magic",
    })?;
    if magic != expected_magic {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "PNM magic does not match requested loader",
        });
    }
    let width = parse_pnm_u32(bytes, &mut cursor, "PNM header is missing width")?;
    let height = parse_pnm_u32(bytes, &mut cursor, "PNM header is missing height")?;
    let max_value = parse_pnm_u32(bytes, &mut cursor, "PNM header is missing max value")?;
    if max_value != 255 {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "PNM loader only supports 8-bit max value 255",
        });
    }
    consume_pnm_raster_delimiter(bytes, &mut cursor)?;
    let expected_len = (width as usize)
        .saturating_mul(height as usize)
        .saturating_mul(channels);
    let pixels = bytes
        .get(cursor..)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "PNM raster offset is invalid",
        })?;
    if pixels.len() != expected_len {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "PNM raster byte length does not match header",
        });
    }
    Ok((PnmHeader { width, height }, pixels))
}

pub(super) fn parse_pnm_u32(
    bytes: &[u8],
    cursor: &mut usize,
    missing: &'static str,
) -> EidosResult<u32> {
    let token = next_pnm_token(bytes, cursor)
        .ok_or(EidosError::InvalidFrameDescriptor { reason: missing })?;
    let value = std::str::from_utf8(token)
        .ok()
        .and_then(|text| text.parse::<u32>().ok())
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "PNM numeric header value is invalid",
        })?;
    Ok(value)
}

pub(super) fn next_pnm_token<'a>(bytes: &'a [u8], cursor: &mut usize) -> Option<&'a [u8]> {
    loop {
        while bytes
            .get(*cursor)
            .is_some_and(|value| value.is_ascii_whitespace())
        {
            *cursor += 1;
        }
        if bytes.get(*cursor) != Some(&b'#') {
            break;
        }
        while bytes.get(*cursor).is_some_and(|value| *value != b'\n') {
            *cursor += 1;
        }
    }
    let start = *cursor;
    while bytes
        .get(*cursor)
        .is_some_and(|value| !value.is_ascii_whitespace() && *value != b'#')
    {
        *cursor += 1;
    }
    (start != *cursor).then_some(&bytes[start..*cursor])
}

pub(super) fn consume_pnm_raster_delimiter(bytes: &[u8], cursor: &mut usize) -> EidosResult<()> {
    match bytes.get(*cursor) {
        Some(value) if value.is_ascii_whitespace() => {
            *cursor += 1;
            Ok(())
        }
        _ => Err(EidosError::InvalidFrameDescriptor {
            reason: "PNM header is missing raster delimiter",
        }),
    }
}

pub(super) fn build_single_plane_frame(
    fourcc: FourCc,
    resolution: Resolution,
    color: ColorSpace,
    timestamp: u64,
    stride: usize,
    pixels: &[u8],
) -> EidosResult<FrameLease> {
    let format = MediaFormat::new(fourcc, resolution, color);
    let pool = BufferPool::with_limits(1, pixels.len().max(1), 1);
    let meta = FrameMeta::new(format, timestamp).with_mutability(FrameMutability::Mutable);
    let mut frame = FrameLease::single_plane(meta, pool.lease(), pixels.len(), stride);
    {
        let mut planes = frame.planes_mut();
        let Some(mut plane) = planes.pop() else {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "loaded debug image frame has no writable plane",
            });
        };
        plane.data().copy_from_slice(pixels);
    }
    frame.validate_plane_layouts()?;
    Ok(frame)
}
