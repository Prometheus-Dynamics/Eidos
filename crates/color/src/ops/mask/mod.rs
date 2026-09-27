use super::*;
use crate::ops::baseline::{mask_packed_roi, validate_roi};
use eidos_core::{FrameLease, MaskFrame};

/// Packed YUV sources the color mask reads, with bytes read per pixel for the
/// luma plane or the interleaved pair.
const YUV_COLOR_FORMATS: [(FourCc, u8); 2] = [(FourCc::NV12, 1), (FourCc::YUYV, 2)];

static COLOR_MASK_PATHS: [CvPathDeclaration; 20] = color_mask_paths();

/// Packed RGB layouts are tested directly. YUV sources are tested on their
/// luma plane for a luma range, and converted to RGB for every other range.
const fn color_mask_paths() -> [CvPathDeclaration; 20] {
    let id = CvOperationId::ColorMask;
    let mut paths =
        [CvPathDeclaration::new(id, CvPathKind::Native, FourCc::R8, FourCc::R8, 1, 1); 20];
    let mut end = write_format_pair_paths(
        &mut paths,
        0,
        id,
        CvPathKind::Native,
        &PACKED_COLOR_FORMATS,
        &SINGLE_BYTE_FORMATS,
    );
    end = write_format_pair_paths(
        &mut paths,
        end,
        id,
        CvPathKind::DerivedLuma,
        &YUV_COLOR_FORMATS,
        &SINGLE_BYTE_FORMATS,
    );
    end = write_format_pair_paths(
        &mut paths,
        end,
        id,
        CvPathKind::Converted,
        &YUV_COLOR_FORMATS,
        &SINGLE_BYTE_FORMATS,
    );
    assert!(
        end == 20,
        "color mask path count does not match format pairs"
    );
    paths
}

impl ColorMask {
    pub fn new(config: ColorMaskConfig) -> Self {
        Self {
            config,
            metrics: CvMetricsState::new(CvOperationId::ColorMask),
        }
    }

    pub fn config(&self) -> &ColorMaskConfig {
        &self.config
    }

    pub fn apply(&mut self, args: ColorMaskArgs<'_>) -> EidosResult<()> {
        let input = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let config = &self.config;
        measure_color(&mut self.metrics, &input, output_format, None, || {
            mask_frame(config, args.src, args.dst)
        })
    }

    pub fn apply_roi(&mut self, args: ColorMaskRoiArgs<'_>) -> EidosResult<()> {
        let input = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let config = &self.config;
        measure_color(
            &mut self.metrics,
            &input,
            output_format,
            Some(args.roi),
            || {
                validate_same_dimensions(args.src, args.dst.as_frame())?;
                validate_mask_dst(args.dst)?;
                validate_no_alias_if_required(args.src, args.dst.as_frame())?;
                validate_writable(args.dst.as_frame_mut())?;
                let src = validate_readable(args.src)?;
                let channels = match src.format_class() {
                    FrameFormatClass::PackedColor(channels) => channels,
                    _ => {
                        return Err(EidosError::UnsupportedFormat {
                            fourcc: input.fourcc,
                        });
                    }
                };
                validate_roi(args.src, args.roi)?;
                mask_packed_roi(config, channels, args.src, args.dst, args.roi)?;
                // Generic per-pixel RGBA reads and range tests.
                Ok(color_run(
                    CvPathKind::Native,
                    CvBackendKind::ScalarSpecialized,
                    roi_pixels(args.roi),
                    channels.bytes_per_pixel(),
                    1,
                ))
            },
        )
    }

    pub fn apply_masked(&mut self, args: ColorMaskMaskedArgs<'_>) -> EidosResult<()> {
        let input = args.src.descriptor();
        let output_format = args.dst.as_frame().descriptor().fourcc;
        let config = &self.config;
        measure_color(&mut self.metrics, &input, output_format, None, || {
            let run = mask_frame(config, args.src, args.dst)?;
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
            // The gate pass is an auxiliary scalar step; the backend stays the
            // mask kernel's. It reads one gate byte per pixel.
            Ok(run.with_io_bytes(
                run.input_bytes.saturating_add(run.input_pixels),
                run.output_bytes,
            ))
        })
    }
}

eidos_core::impl_cv_instrumented_op!(
    ColorMask,
    CvOperationId::ColorMask,
    paths = &COLOR_MASK_PATHS
);

/// Writes the full-frame color mask and returns what ran.
fn mask_frame(
    config: &ColorMaskConfig,
    src_frame: &FrameLease,
    dst: &mut MaskFrame,
) -> EidosResult<CvRun> {
    validate_same_dimensions(src_frame, dst.as_frame())?;
    validate_mask_dst(dst)?;
    validate_no_alias_if_required(src_frame, dst.as_frame())?;
    validate_writable(dst.as_frame_mut())?;

    let descriptor = src_frame.descriptor();
    let pixels = frame_pixels(&descriptor);
    let yuv_path = if matches!(config, ColorMaskConfig::LumaRange { .. }) {
        CvPathKind::DerivedLuma
    } else {
        CvPathKind::Converted
    };
    let src = validate_readable(src_frame)?;
    match src.format_class() {
        FrameFormatClass::PackedColor(channels) => {
            let src_rows = src_frame.visible_rows(0)?;
            let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
            let src_width = src_frame.plane_shape(0)?.width;
            if src_rows.len() != dst_rows.len() || src_width != dst_rows.row_bytes() {
                return Err(EidosError::IncompatibleFrames {
                    reason: "color mask source pixels and destination mask shape differ",
                });
            }
            // Every packed route is a scalar range test; the luma route only
            // vectorizes its luma conversion.
            mask_rows(config, channels, src_width, src_rows, &mut dst_rows)?;
            Ok(color_run(
                CvPathKind::Native,
                CvBackendKind::ScalarSpecialized,
                pixels,
                channels.bytes_per_pixel(),
                1,
            ))
        }
        FrameFormatClass::Yuyv => {
            let src_rows = src_frame.visible_rows(0)?;
            let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
            let src_width = descriptor.width as usize;
            if src_rows.len() != dst_rows.len() || src_width != dst_rows.row_bytes() {
                return Err(EidosError::IncompatibleFrames {
                    reason: "YUYV color mask source pixels and destination mask shape differ",
                });
            }
            // Both routes are scalar and read the whole Y/U/Y/V pair region.
            mask_yuyv_rows(config, src_width, src_rows, &mut dst_rows)?;
            Ok(color_run(
                yuv_path,
                CvBackendKind::ScalarSpecialized,
                pixels,
                2,
                1,
            ))
        }
        FrameFormatClass::Nv12 => {
            let y_rows = src_frame.visible_rows(0)?;
            let uv_rows = src_frame.visible_rows(1)?;
            let mut dst_rows = dst.as_frame_mut().visible_rows_mut(0)?;
            let src_width = descriptor.width as usize;
            if y_rows.len() != dst_rows.len() || src_width != dst_rows.row_bytes() {
                return Err(EidosError::IncompatibleFrames {
                    reason: "NV12 color mask source pixels and destination mask shape differ",
                });
            }
            let backend = mask_nv12_rows(config, src_width, y_rows, uv_rows, &mut dst_rows)?;
            // The luma route reads only the Y plane; conversion also reads
            // the half-resolution interleaved chroma plane.
            let input_bytes = if yuv_path == CvPathKind::DerivedLuma {
                pixels
            } else {
                pixels.saturating_add(pixels / 2)
            };
            Ok(CvRun::new(yuv_path, backend)
                .with_pixels(pixels, pixels)
                .with_io_bytes(input_bytes, pixels))
        }
        _ => Err(EidosError::UnsupportedFormat {
            fourcc: descriptor.fourcc,
        }),
    }
}
