pub(crate) use crate::pixels::{draw_run, write_pixel};
pub(crate) use crate::{
    BlendMode, DrawConfig, EidosResult, FrameOverlay, FrameOverlayArgs, HeatMapColorMap,
    HeatMapDrawArgs, HeatMapDrawer, HeatMapStyle, LabelMapDrawArgs, LabelMapDrawer, LabelMapStyle,
    MaskOverlay, MaskOverlayArgs, PreparedFrameOverlayArgs, PreparedMaskOverlayArgs,
    PreparedOverlayWindow, Rgba8,
};
pub(crate) use eidos_core::{
    CvBackendKind, CvDimensions, CvMetricsState, CvOperationId, CvPathDeclaration, CvPathKind,
    CvRun, EidosError, FourCc,
};
pub(crate) use eidos_frame::{
    FrameFormatClass, PackedOverlayBlendMode, mask_apply_rgba_additive_packed_row,
    mask_apply_rgba_replace_packed_row_with_backend, mask_apply_rgba_source_over_packed_row,
    overlay_packed_row_with_backend, packed_color_source, validate_writable,
};

impl MaskOverlay {
    pub fn new(color: Rgba8, config: DrawConfig) -> Self {
        Self {
            color,
            config,
            metrics: CvMetricsState::new(blend_operation_id(MASK_OVERLAY_IDS, config.blend)),
        }
    }

    pub fn apply(&mut self, args: MaskOverlayArgs<'_>) -> EidosResult<()> {
        let window = PreparedOverlayWindow::from_mask(args.mask);
        self.apply_window(args.frame, args.mask, window)
    }

    pub fn apply_prepared(&mut self, args: PreparedMaskOverlayArgs<'_>) -> EidosResult<()> {
        self.apply_window(args.frame, args.mask, args.window)
    }

    fn apply_window(
        &mut self,
        frame: &mut eidos_core::FrameLease,
        mask: &eidos_core::MaskFrame,
        window: PreparedOverlayWindow,
    ) -> EidosResult<()> {
        let descriptor = frame.descriptor();
        let (color, blend) = (self.color, self.config.blend);
        self.metrics.measure(
            descriptor.fourcc,
            descriptor.fourcc,
            CvDimensions::from(&descriptor),
            || {
                let run = overlay_mask(frame, mask, window, color, blend)?;
                Ok(((), run))
            },
        )
    }
}

fn overlay_mask(
    frame: &mut eidos_core::FrameLease,
    mask: &eidos_core::MaskFrame,
    window: PreparedOverlayWindow,
    color: Rgba8,
    blend: BlendMode,
) -> EidosResult<CvRun> {
    validate_window(
        "mask overlay",
        window,
        mask.as_frame().descriptor().width,
        mask.as_frame().descriptor().height,
    )?;
    validate_window(
        "mask overlay",
        window,
        frame.descriptor().width,
        frame.descriptor().height,
    )?;
    eidos_frame::validate_same_dimensions(mask.as_frame(), frame)?;
    eidos_frame::validate_mask_dst(mask)?;
    let writable = validate_writable(frame)?;
    let channels = match writable.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: frame.descriptor().fourcc,
            });
        }
    };
    let width = window.width as usize;
    let mask_rows = mask.as_frame().visible_rows(0)?;
    let mut frame_rows = frame.visible_rows_mut(0)?;
    let mut result = Ok(());
    let ((), summary) =
        eidos_frame::backend_tally::tally_summary(CvBackendKind::ScalarSpecialized, || {
            frame_rows.for_each_row_mut(|y, mut row| {
                if result.is_err() {
                    return;
                }
                let Some(mask_row) = mask_rows.row(y) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "mask overlay row is outside mask data",
                    });
                    return;
                };
                let backend = match blend {
                    BlendMode::Replace => mask_apply_rgba_replace_packed_row_with_backend(
                        channels,
                        width,
                        mask_row.data(),
                        row.data(),
                        color,
                    ),
                    // eidos-frame has only scalar kernels for masked source-over and
                    // additive blends.
                    BlendMode::SourceOver => {
                        mask_apply_rgba_source_over_packed_row(
                            channels,
                            width,
                            mask_row.data(),
                            row.data(),
                            color,
                        );
                        CvBackendKind::ScalarSpecialized
                    }
                    BlendMode::Additive => {
                        mask_apply_rgba_additive_packed_row(
                            channels,
                            width,
                            mask_row.data(),
                            row.data(),
                            color,
                        );
                        CvBackendKind::ScalarSpecialized
                    }
                };
                eidos_frame::backend_tally::note(backend, width);
            });
        });
    result?;
    // Every covered pixel reads one mask byte and may write the frame pixel.
    let pixels = summary.pixels;
    let bpp = channels.bytes_per_pixel() as u64;
    Ok(draw_run(summary, channels.bytes_per_pixel())
        .with_io_bytes(pixels, pixels.saturating_mul(bpp)))
}

impl FrameOverlay {
    pub fn new(config: DrawConfig) -> Self {
        Self {
            config,
            metrics: CvMetricsState::new(blend_operation_id(FRAME_OVERLAY_IDS, config.blend)),
        }
    }

    pub fn apply(&mut self, args: FrameOverlayArgs<'_>) -> EidosResult<()> {
        let window = PreparedOverlayWindow::from_overlay_frame(args.src);
        self.apply_window(args.src, args.dst, window)
    }

    pub fn apply_prepared(&mut self, args: PreparedFrameOverlayArgs<'_>) -> EidosResult<()> {
        self.apply_window(args.src, args.dst, args.window)
    }

    fn apply_window(
        &mut self,
        src_overlay: &crate::OverlayFrame,
        dst: &mut eidos_core::FrameLease,
        window: PreparedOverlayWindow,
    ) -> EidosResult<()> {
        let src_descriptor = src_overlay.as_frame().descriptor();
        let dst_fourcc = dst.descriptor().fourcc;
        let blend = self.config.blend;
        self.metrics.measure(
            src_descriptor.fourcc,
            dst_fourcc,
            CvDimensions::from(&src_descriptor),
            || {
                let run = overlay_frame(src_overlay, dst, window, blend)?;
                Ok(((), run))
            },
        )
    }
}

fn overlay_frame(
    src_overlay: &crate::OverlayFrame,
    dst: &mut eidos_core::FrameLease,
    window: PreparedOverlayWindow,
    blend: BlendMode,
) -> EidosResult<CvRun> {
    validate_window(
        "frame overlay",
        window,
        src_overlay.as_frame().descriptor().width,
        src_overlay.as_frame().descriptor().height,
    )?;
    validate_window(
        "frame overlay",
        window,
        dst.descriptor().width,
        dst.descriptor().height,
    )?;
    let src = src_overlay.as_frame();
    eidos_frame::validate_same_dimensions(src, dst)?;
    eidos_frame::validate_no_alias_if_required(src, dst)?;

    let src_source = packed_color_source(src)?;
    let src_channels = src_source.channels();
    let dst_channels = match validate_writable(dst)?.format_class() {
        FrameFormatClass::PackedColor(channels) => channels,
        _ => {
            return Err(EidosError::UnsupportedFormat {
                fourcc: dst.descriptor().fourcc,
            });
        }
    };
    let width = window.width as usize;
    let src_visible_rows = src.visible_rows(0)?;
    let mut dst_rows = dst.visible_rows_mut(0)?;
    let mut result = Ok(());
    let ((), summary) =
        eidos_frame::backend_tally::tally_summary(CvBackendKind::ScalarSpecialized, || {
            dst_rows.for_each_row_mut(|y, mut dst_row| {
                if result.is_err() {
                    return;
                }
                let Some(src_visible_row) = src_visible_rows.row(y) else {
                    result = Err(EidosError::InvalidFrameDescriptor {
                        reason: "frame overlay source row is outside row data",
                    });
                    return;
                };
                match write_frame_overlay_row(
                    src_channels,
                    dst_channels,
                    width,
                    src_visible_row.data(),
                    dst_row.data(),
                    blend,
                ) {
                    Ok(backend) => eidos_frame::backend_tally::note(backend, width),
                    Err(error) => result = Err(error),
                }
            });
        });
    result?;
    let pixels = summary.pixels;
    Ok(
        draw_run(summary, dst_channels.bytes_per_pixel()).with_io_bytes(
            pixels.saturating_mul(src_channels.bytes_per_pixel() as u64),
            pixels.saturating_mul(dst_channels.bytes_per_pixel() as u64),
        ),
    )
}

fn validate_window(
    operation: &'static str,
    window: PreparedOverlayWindow,
    width: u32,
    height: u32,
) -> EidosResult<()> {
    if window.width != width || window.height != height {
        return Err(EidosError::InvalidFrameDescriptor {
            reason: match operation {
                "mask overlay" => "prepared mask overlay window does not match frame dimensions",
                _ => "prepared frame overlay window does not match frame dimensions",
            },
        });
    }
    Ok(())
}

fn write_frame_overlay_row(
    src_channels: eidos_frame::PackedChannels,
    dst_channels: eidos_frame::PackedChannels,
    width: usize,
    src: &[u8],
    dst: &mut [u8],
    blend: BlendMode,
) -> EidosResult<CvBackendKind> {
    let blend = match blend {
        BlendMode::Replace => PackedOverlayBlendMode::Replace,
        BlendMode::SourceOver => PackedOverlayBlendMode::SourceOver,
        BlendMode::Additive => PackedOverlayBlendMode::Additive,
    };
    overlay_packed_row_with_backend(src_channels, dst_channels, width, src, dst, blend)
}

/// Operation ids of one overlay, in `[Replace, SourceOver, Additive]` order.
type BlendOperationIds = [CvOperationId; 3];

const MASK_OVERLAY_IDS: BlendOperationIds = [
    CvOperationId::DrawMaskOverlayReplace,
    CvOperationId::DrawMaskOverlaySourceOver,
    CvOperationId::DrawMaskOverlayAdditive,
];

const FRAME_OVERLAY_IDS: BlendOperationIds = [
    CvOperationId::DrawFrameOverlayReplace,
    CvOperationId::DrawFrameOverlaySourceOver,
    CvOperationId::DrawFrameOverlayAdditive,
];

const fn blend_operation_id(ids: BlendOperationIds, blend: BlendMode) -> CvOperationId {
    match blend {
        BlendMode::Replace => ids[0],
        BlendMode::SourceOver => ids[1],
        BlendMode::Additive => ids[2],
    }
}

const BLEND_PATH_COUNT: usize = 3 * crate::PACKED_FORMATS.len();

/// One native path per packed format for each blend's operation id.
const fn blend_paths(
    ids: BlendOperationIds,
    input_reads_per_pixel: u8,
    output_writes_per_pixel: u8,
) -> [CvPathDeclaration; BLEND_PATH_COUNT] {
    let formats = crate::PACKED_FORMATS;
    let mut paths = [CvPathDeclaration::new(
        ids[0],
        CvPathKind::Native,
        FourCc::RGBA,
        FourCc::RGBA,
        input_reads_per_pixel,
        output_writes_per_pixel,
    ); BLEND_PATH_COUNT];
    let mut blend = 0;
    while blend < ids.len() {
        let declared = CvPathDeclaration::native_for(
            ids[blend],
            formats,
            input_reads_per_pixel,
            output_writes_per_pixel,
        );
        let mut format = 0;
        while format < formats.len() {
            paths[blend * formats.len() + format] = declared[format];
            format += 1;
        }
        blend += 1;
    }
    paths
}

const MASK_OVERLAY_PATHS: [CvPathDeclaration; BLEND_PATH_COUNT] =
    blend_paths(MASK_OVERLAY_IDS, 2, 1);
const FRAME_OVERLAY_PATHS: [CvPathDeclaration; BLEND_PATH_COUNT] =
    blend_paths(FRAME_OVERLAY_IDS, 2, 1);

eidos_core::impl_cv_instrumented_op!(MaskOverlay, per_instance, paths = &MASK_OVERLAY_PATHS);
eidos_core::impl_cv_instrumented_op!(FrameOverlay, per_instance, paths = &FRAME_OVERLAY_PATHS);
