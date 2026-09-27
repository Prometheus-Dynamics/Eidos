pub(crate) use super::*;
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
    (width >= MIN_VECTOR_SPAN && eidos_frame::vector::fast_channel_split())
        .then(|| Colorize::new(channels, blend, alpha))
}

/// Colorizes a heat map. A style that normalizes values to themselves runs
/// on the vector layer; any other range needs a per-value table lookup,
/// which the layer lacks, so it stays with per-pixel scalar writes.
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
    let height = u64::from(args.frame.descriptor().height);
    let bpp = channels.bytes_per_pixel();
    let vector = if style.min_value == 0 && style.max_value == u8::MAX {
        vector_colorize(channels, config.blend, style.alpha, width)
    } else {
        None
    };
    let mut backend = CvBackendKind::ScalarSpecialized;
    let heat_rows = heatmap.visible_rows(0)?;
    let mut frame_rows = args.frame.visible_rows_mut(0)?;
    let mut result = Ok(());
    // The vector rows run in a loop of their own, which leaves the scalar
    // rows' code as it was.
    if let Some(colorize) = vector {
        frame_rows.for_each_row_mut(|y, mut row| {
            if result.is_err() {
                return;
            }
            let Some(heat_row) = heat_rows.row(y) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "heatmap visualization row is outside heatmap data",
                });
                return;
            };
            if heat_row.data().len() < width {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "heatmap visualization pixel is outside heatmap data",
                });
                return;
            }
            if row.data().len() < width * bpp {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "heatmap visualization pixel is outside frame data",
                });
                return;
            }
            backend = heat_map_row(
                style.color_map,
                colorize,
                width,
                heat_row.data(),
                row.data(),
            );
        });
        result?;
        let written = (width as u64).saturating_mul(height);
        return Ok(colorize_run(backend, written, 1, bpp));
    }
    frame_rows.for_each_row_mut(|y, mut row| {
        if result.is_err() {
            return;
        }
        let Some(heat_row) = heat_rows.row(y) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "heatmap visualization row is outside heatmap data",
            });
            return;
        };
        for x in 0..width {
            let Some(value) = heat_row.data().get(x).copied() else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "heatmap visualization pixel is outside heatmap data",
                });
                return;
            };
            let start = x * bpp;
            let Some(pixel) = row.data().get_mut(start..start + bpp) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "heatmap visualization pixel is outside frame data",
                });
                return;
            };
            write_pixel(pixel, channels, heatmap_color(value, style), config.blend);
        }
    });
    result?;
    // Every heat-map pixel is colorized.
    let written = (width as u64).saturating_mul(height);
    Ok(colorize_run(
        CvBackendKind::ScalarSpecialized,
        written,
        1,
        bpp,
    ))
}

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
    let mut frame_rows = args.frame.visible_rows_mut(0)?;
    let mut result = Ok(());
    let mut written = 0u64;
    // The vector rows run in a loop of their own, which leaves the scalar
    // rows' code as it was.
    if let Some(colorize) = vector {
        let mut backend = CvBackendKind::ScalarSpecialized;
        let mut label_bytes = vec![0u8; width * 4];
        frame_rows.for_each_row_mut(|y, mut row| {
            if result.is_err() {
                return;
            }
            if row.data().len() < width * bpp {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "label map visualization pixel is outside frame data",
                });
                return;
            }
            let labels = &args.labels.labels[y * width..(y + 1) * width];
            for (bytes, label) in label_bytes.chunks_exact_mut(4).zip(labels) {
                bytes.copy_from_slice(&label.to_le_bytes());
            }
            backend = label_map_row(colorize, width, &label_bytes, row.data());
            written += labels.iter().filter(|&&label| label != 0).count() as u64;
        });
        result?;
        return Ok(colorize_run(
            backend,
            written,
            std::mem::size_of::<u32>() as u64,
            bpp,
        ));
    }
    frame_rows.for_each_row_mut(|y, mut row| {
        if result.is_err() {
            return;
        }
        let label_row_start = y * width;
        for x in 0..width {
            let label = args.labels.labels[label_row_start + x];
            let Some(color) = label_color(label, style) else {
                continue;
            };
            let start = x * bpp;
            let Some(pixel) = row.data().get_mut(start..start + bpp) else {
                result = Err(EidosError::InvalidFrameDescriptor {
                    reason: "label map visualization pixel is outside frame data",
                });
                return;
            };
            write_pixel(pixel, channels, color, config.blend);
            written += 1;
        }
    });
    result?;
    Ok(colorize_run(
        CvBackendKind::ScalarSpecialized,
        written,
        std::mem::size_of::<u32>() as u64,
        bpp,
    ))
}

/// The record of a colorization that wrote `written` pixels on `backend`,
/// reading `source_bytes_per_pixel` of source data for each. Every row of a
/// frame takes the same route.
fn colorize_run(
    backend: CvBackendKind,
    written: u64,
    source_bytes_per_pixel: u64,
    bpp: usize,
) -> CvRun {
    CvRun::new(CvPathKind::Native, backend)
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
    let min = style.min_value;
    let max = style.max_value.max(min.saturating_add(1));
    let normalized = value.saturating_sub(min) as u16 * 255 / max.saturating_sub(min) as u16;
    let v = normalized as u8;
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
