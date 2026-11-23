pub(crate) use super::*;
use eidos_core::FrameLeaseCompat as _;
impl HeatMapDrawer {
    pub fn new(style: HeatMapStyle, config: DrawConfig) -> Self {
        Self {
            style,
            config,
            metrics: CvMetricsState::new(CvOperationId::DrawHeatMap),
        }
    }

    pub fn style(&self) -> HeatMapStyle {
        self.style
    }

    pub fn color_for_value(&self, value: u8) -> Rgba8 {
        heatmap_color(value, self.style)
    }

    pub fn apply(&mut self, args: HeatMapDrawArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.descriptor();
        let (style, config) = (self.style, self.config);
        self.metrics.measure(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            || {
                let run = draw_heat_map(args, style, config)?;
                Ok(((), run))
            },
        )
    }
}

impl LabelMapDrawer {
    pub fn new(style: LabelMapStyle, config: DrawConfig) -> Self {
        Self {
            style,
            config,
            metrics: CvMetricsState::new(CvOperationId::DrawLabelMap),
        }
    }

    pub fn style(&self) -> LabelMapStyle {
        self.style
    }

    pub fn color_for_label(&self, label: u32) -> Option<Rgba8> {
        label_color(label, self.style)
    }

    pub fn apply(&mut self, args: LabelMapDrawArgs<'_>) -> EidosResult<()> {
        let descriptor = args.frame.descriptor();
        let (style, config) = (self.style, self.config);
        self.metrics.measure(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            || {
                let run = draw_label_map(args, style, config)?;
                Ok(((), run))
            },
        )
    }
}

/// The vector-layer colorization for a frame, or `None` where the per-pixel
/// scalar writes run: rows narrower than one span, and backends without
/// native channel splits, where storing the split channels costs more than
/// the scalar pixel writes.
fn vector_colorize(
    channels: eidos_frame::PackedChannels,
    blend: BlendMode,
    alpha: u8,
    width: usize,
) -> Option<Colorize> {
    let blend = match blend {
        BlendMode::Replace => ColorBlend::Replace,
        BlendMode::SourceOver => ColorBlend::SourceOver,
        BlendMode::Additive => ColorBlend::Additive,
    };
    // On `wide` heat maps measured 0.07-0.11x and label maps 0.33-0.36x of
    // the scalar writes on the CM5 (heat maps 0.04x on an x86-64 host).
    (width >= MIN_VECTOR_SPAN && crate::pixels::packed_vector_route(true))
        .then(|| Colorize::new(channels, blend, alpha))
}

/// Colorizes a heat map. A style that normalizes values to themselves runs
/// on the vector layer; any other range needs a per-value table lookup,
/// which the layer lacks, so it stays with per-pixel scalar writes.
// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
fn draw_heat_map(
    args: HeatMapDrawArgs<'_>,
    style: HeatMapStyle,
    config: DrawConfig,
) -> EidosResult<CvRun> {
    eidos_frame::validate_same_dimensions(args.heatmap.as_frame(), args.frame)?;
    let heatmap = args.heatmap.as_frame();
    if !matches!(heatmap.descriptor().fourcc, FourCc::R8 | FourCc::GREY) {
        return Err(EidosError::UnsupportedFormat {
            fourcc: heatmap.descriptor().fourcc,
        });
    }
    let channels = match validate_writable(args.frame)?.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: args.frame.descriptor().fourcc,
            });
        }
    };
    let width = args.frame.descriptor().width as usize;
    let bpp = channels.bytes_per_pixel();
    let vector = if style.min_value == 0 && style.max_value == u8::MAX {
        vector_colorize(channels, config.blend, style.alpha, width)
    } else {
        None
    };
    let heat_rows = heatmap.visible_rows(0)?;
    let heat_row = |y: usize| {
        heat_rows
            .row(y)
            .map(|row| row.data())
            .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                reason: "heatmap visualization row is outside heatmap data",
            })
    };
    // The vector rows run in a loop of their own, which leaves the scalar
    // rows' code as it was.
    let (rows, summary) = if let Some(colorize) = vector {
        eidos_frame::backend_tally::tally_summary(CvBackendKind::ScalarSpecialized, || {
            eidos_frame::row_execution::for_each_visible_row_mut_rayon_or_loop(
                args.frame,
                0,
                eidos_frame::row_execution::RowExecutionPolicy::Auto,
                OVERLAY_ROWS,
                |y, row| {
                    let heat = heat_row(y)?;
                    if heat.len() < width {
                        return Err(EidosError::InvalidFrameDescriptor {
                            reason: "heatmap visualization pixel is outside heatmap data",
                        });
                    }
                    if row.len() < width * bpp {
                        return Err(EidosError::InvalidFrameDescriptor {
                            reason: "heatmap visualization pixel is outside frame data",
                        });
                    }
                    let backend = heat_map_row(style.color_map, colorize, width, heat, row);
                    eidos_frame::backend_tally::note(backend, width);
                    Ok(())
                },
            )
        })
    } else {
        eidos_frame::backend_tally::tally_summary(CvBackendKind::ScalarSpecialized, || {
            eidos_frame::row_execution::for_each_visible_row_mut_rayon_or_loop(
                args.frame,
                0,
                eidos_frame::row_execution::RowExecutionPolicy::Auto,
                OVERLAY_ROWS,
                |y, row| {
                    let heat = heat_row(y)?;
                    for x in 0..width {
                        let Some(value) = heat.get(x).copied() else {
                            return Err(EidosError::InvalidFrameDescriptor {
                                reason: "heatmap visualization pixel is outside heatmap data",
                            });
                        };
                        let start = x * bpp;
                        let Some(pixel) = row.get_mut(start..start + bpp) else {
                            return Err(EidosError::InvalidFrameDescriptor {
                                reason: "heatmap visualization pixel is outside frame data",
                            });
                        };
                        write_pixel(pixel, channels, heatmap_color(value, style), config.blend);
                    }
                    eidos_frame::backend_tally::note(CvBackendKind::ScalarSpecialized, width);
                    Ok(())
                },
            )
        })
    };
    // Every heat-map pixel is colorized.
    Ok(rows?.on(colorize_run(summary, 1, bpp)))
}

/// Labels converted to little-endian bytes at a time for the vector rows,
/// in a stack buffer.
const LABEL_CHUNK: usize = 512;

/// Colorizes a label map. Without a background color, label 0 is skipped
/// and every other label hashes to its color on the vector layer; a
/// background color keeps the per-pixel scalar writes.
fn draw_label_map(
    args: LabelMapDrawArgs<'_>,
    style: LabelMapStyle,
    config: DrawConfig,
) -> EidosResult<CvRun> {
    if args.labels.width != args.frame.descriptor().width
        || args.labels.height != args.frame.descriptor().height
    {
        return Err(EidosError::IncompatibleFrames {
            reason: "label map dimensions differ from destination frame",
        });
    }
    let expected_len = (args.labels.width as usize).saturating_mul(args.labels.height as usize);
    if args.labels.labels.len() < expected_len {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: "label map data is shorter than dimensions",
        });
    }
    let channels = match validate_writable(args.frame)?.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: args.frame.descriptor().fourcc,
            });
        }
    };
    let width = args.labels.width as usize;
    let bpp = channels.bytes_per_pixel();
    let vector = if style.background.is_none() {
        vector_colorize(channels, config.blend, style.alpha, width)
    } else {
        None
    };
    let labels = args.labels.labels;
    // Each row notes the labels it colored, so the tally counts written
    // pixels. The vector rows run in a loop of their own, which leaves the
    // scalar rows' code as it was.
    let (rows, summary) = if let Some(colorize) = vector {
        eidos_frame::backend_tally::tally_summary(CvBackendKind::ScalarSpecialized, || {
            eidos_frame::row_execution::for_each_visible_row_mut_rayon_or_loop(
                args.frame,
                0,
                eidos_frame::row_execution::RowExecutionPolicy::Auto,
                eidos_frame::row_execution::RowExecutionWorkHint::Balanced,
                |y, row| {
                    if row.len() < width * bpp {
                        return Err(EidosError::InvalidFrameDescriptor {
                            reason: "label map visualization pixel is outside frame data",
                        });
                    }
                    let mut label_bytes = [0u8; LABEL_CHUNK * 4];
                    let row_labels = &labels[y * width..(y + 1) * width];
                    for (chunk, pixels) in row_labels
                        .chunks(LABEL_CHUNK)
                        .zip(row.chunks_mut(LABEL_CHUNK * bpp))
                    {
                        let bytes = &mut label_bytes[..chunk.len() * 4];
                        for (bytes, label) in bytes.chunks_exact_mut(4).zip(chunk) {
                            bytes.copy_from_slice(&label.to_le_bytes());
                        }
                        let backend = label_map_row(colorize, chunk.len(), bytes, pixels);
                        let written = chunk.iter().filter(|&&label| label != 0).count();
                        eidos_frame::backend_tally::note(backend, written);
                    }
                    Ok(())
                },
            )
        })
    } else {
        eidos_frame::backend_tally::tally_summary(CvBackendKind::ScalarSpecialized, || {
            eidos_frame::row_execution::for_each_visible_row_mut_rayon_or_loop(
                args.frame,
                0,
                eidos_frame::row_execution::RowExecutionPolicy::Auto,
                eidos_frame::row_execution::RowExecutionWorkHint::Balanced,
                |y, row| {
                    let label_row_start = y * width;
                    let mut written = 0;
                    for x in 0..width {
                        let label = labels[label_row_start + x];
                        let Some(color) = label_color(label, style) else {
                            continue;
                        };
                        let start = x * bpp;
                        let Some(pixel) = row.get_mut(start..start + bpp) else {
                            return Err(EidosError::InvalidFrameDescriptor {
                                reason: "label map visualization pixel is outside frame data",
                            });
                        };
                        write_pixel(pixel, channels, color, config.blend);
                        written += 1;
                    }
                    eidos_frame::backend_tally::note(CvBackendKind::ScalarSpecialized, written);
                    Ok(())
                },
            )
        })
    };
    Ok(rows?.on(colorize_run(
        summary,
        core::mem::size_of::<u32>() as u64,
        bpp,
    )))
}

/// The record of a colorization, whose tally counted the pixels it wrote,
/// reading `source_bytes_per_pixel` of source data for each.
fn colorize_run(
    summary: eidos_frame::backend_tally::TallySummary,
    source_bytes_per_pixel: u64,
    bpp: usize,
) -> CvRun {
    let written = summary.pixels;
    CvRun::new(CvPathKind::Native, summary.backend)
        .with_pixels(written, written)
        .with_io_bytes(
            written.saturating_mul(source_bytes_per_pixel),
            written.saturating_mul(bpp as u64),
        )
}

eidos_core::impl_cv_instrumented_op!(
    HeatMapDrawer,
    CvOperationId::DrawHeatMap,
    paths = &HEAT_MAP_PATHS
);
eidos_core::impl_cv_instrumented_op!(
    LabelMapDrawer,
    CvOperationId::DrawLabelMap,
    paths = &LABEL_MAP_PATHS
);

const HEAT_MAP_PATHS: [CvPathDeclaration; 6] =
    CvPathDeclaration::native_for(CvOperationId::DrawHeatMap, crate::PACKED_FORMATS, 2, 1);
const LABEL_MAP_PATHS: [CvPathDeclaration; 6] =
    CvPathDeclaration::native_for(CvOperationId::DrawLabelMap, crate::PACKED_FORMATS, 2, 1);

pub(crate) fn heatmap_color(value: u8, style: HeatMapStyle) -> Rgba8 {
    // The range holds at least one step (so `min_value` 255 maps every value
    // to 0), and values past its end saturate.
    let min = u16::from(style.min_value);
    let max = u16::from(style.max_value).max(min + 1);
    let v = (u16::from(value).saturating_sub(min) * 255 / (max - min)).min(255) as u8;
    match style.color_map {
        HeatMapColorMap::Grayscale => Rgba8 {
            r: v,
            g: v,
            b: v,
            a: style.alpha,
        },
        HeatMapColorMap::BlueRed => Rgba8 {
            r: v,
            g: 0,
            b: 255_u8.saturating_sub(v),
            a: style.alpha,
        },
    }
}

pub(crate) fn label_color(label: u32, style: LabelMapStyle) -> Option<Rgba8> {
    if label == 0 {
        return style.background;
    }
    let mut value = label.wrapping_mul(0x9E37_79B9);
    value ^= value >> 16;
    let r = ((value >> 16) & 0xFF) as u8;
    let g = ((value >> 8) & 0xFF) as u8;
    let b = (value & 0xFF) as u8;
    Some(Rgba8 {
        r: r.max(32),
        g: g.max(32),
        b: b.max(32),
        a: style.alpha,
    })
}
