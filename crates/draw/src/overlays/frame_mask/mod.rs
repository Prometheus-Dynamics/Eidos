pub(crate) use crate::pixels::{
    ColorBlend, Colorize, MIN_VECTOR_SPAN, PixelPattern, dispatched_backend, draw_run,
    heat_map_row, label_map_row, masked_pattern_row, saturating_add_row, write_pixel,
};
pub(crate) use crate::{
    BlendMode, DrawConfig, EidosResult, FrameOverlay, FrameOverlayArgs, HeatMapColorMap,
    HeatMapDrawArgs, HeatMapDrawer, HeatMapStyle, LabelMapDrawArgs, LabelMapDrawer, LabelMapStyle,
    MaskOverlay, MaskOverlayArgs, PreparedFrameOverlayArgs, PreparedMaskOverlayArgs,
    PreparedOverlayWindow, Rgba8,
};
use eidos_core::FrameLeaseCompat as _;
pub(crate) use eidos_core::{
    CvBackendKind, CvDimensions, CvMetricsState, CvOperationId, CvPathDeclaration, CvPathKind,
    CvRun, EidosError, FourCc,
};
pub(crate) use eidos_frame::{
    FrameFormatClass, PackedOverlayBlendMode, mask_apply_rgba_additive_packed_row,
    mask_apply_rgba_replace_packed_row_with_backend, mask_apply_rgba_source_over_packed_row,
    overlay_packed_row_with_backend, packed_color_source, validate_writable,
};

/// Below this many bytes of pixel work a row loop stays on the calling thread.
const ROW_PARALLEL_MIN_BYTES: usize = 1_966_080;

/// Overlay and colorization rows are light blends that memory bandwidth
/// bounds: on the 4-core CM5, Rayon measured 1.0-1.3x slower than serial
/// rows at 1080p, so on AArch64 they take the bandwidth-bound gate.
pub(crate) const OVERLAY_ROWS: eidos_frame::row_execution::RowExecutionWorkHint =
    eidos_frame::row_execution::RowExecutionWorkHint::BandwidthBound;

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

// Clippy's lazy-evaluation lint assumes building the error is free, but
// EidosError has drop glue: built eagerly, every call drops it again.
#[allow(clippy::unnecessary_lazy_evaluations)]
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
    let mask_row = |y: usize| {
        mask_rows
            .row(y)
            .map(|row| row.data())
            .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                reason: "mask overlay row is outside mask data",
            })
    };
    // The vector rows run in a loop of their own; sharing the scalar rows'
    // loop cost those 10-20% through their inlined per-pixel kernels.
    let vector = vector_mask_blend(channels, color, blend, width)
        .map(|blend| PixelPattern::new(channels, color, blend));
    let (rows, summary) = if let Some(pattern) = vector {
        eidos_frame::backend_tally::tally_summary(CvBackendKind::ScalarSpecialized, || {
            eidos_frame::row_execution::for_each_visible_row_mut_rayon_or_loop(
                frame,
                0,
                eidos_frame::row_execution::RowExecutionPolicy::Auto,
                OVERLAY_ROWS,
                |y, row| {
                    let backend = masked_pattern_row(pattern, width, mask_row(y)?, row);
                    eidos_frame::backend_tally::note(backend, width);
                    Ok(())
                },
            )
        })
    } else {
        eidos_frame::backend_tally::tally_summary(CvBackendKind::ScalarSpecialized, || {
            eidos_frame::row_execution::for_each_visible_row_mut_rayon_or_loop(
                frame,
                0,
                eidos_frame::row_execution::RowExecutionPolicy::Auto,
                OVERLAY_ROWS,
                |y, row| {
                    let mask = mask_row(y)?;
                    let backend = match blend {
                        BlendMode::Replace => mask_apply_rgba_replace_packed_row_with_backend(
                            channels, width, mask, row, color,
                        ),
                        // eidos-frame has only scalar kernels for masked source-over and
                        // additive blends.
                        BlendMode::SourceOver => {
                            mask_apply_rgba_source_over_packed_row(
                                channels, width, mask, row, color,
                            );
                            CvBackendKind::ScalarSpecialized
                        }
                        BlendMode::Additive => {
                            mask_apply_rgba_additive_packed_row(channels, width, mask, row, color);
                            CvBackendKind::ScalarSpecialized
                        }
                    };
                    eidos_frame::backend_tally::note(backend, width);
                    Ok(())
                },
            )
        })
    };
    let rows = rows?;
    // Every covered pixel reads one mask byte and may write the frame pixel.
    let pixels = summary.pixels;
    let bpp = channels.bytes_per_pixel() as u64;
    Ok(rows.on(draw_run(summary, channels.bytes_per_pixel())
        .with_io_bytes(pixels, pixels.saturating_mul(bpp))))
}

/// The vector-layer blend for a mask overlay, or `None` where the eidos-frame
/// row kernels run.
///
/// Masked pixels need the row split into channel registers, which only pays
/// off where the split is a native shuffle: through per-pixel copies (SSE2,
/// `wide`, arrays) the vector rows measured 1.3-2x slower than the scalar
/// ones. Four-byte replace keeps its SSSE3/NEON kernel, which measured
/// faster, and transparent source-over and additive colors write nothing.
fn vector_mask_blend(
    channels: eidos_frame::PackedChannels,
    color: Rgba8,
    blend: BlendMode,
    width: usize,
) -> Option<ColorBlend> {
    let blend = match blend {
        BlendMode::Replace if channels.bytes_per_pixel() == 4 => return None,
        BlendMode::SourceOver | BlendMode::Additive if color.a == 0 => return None,
        BlendMode::Replace => ColorBlend::Replace,
        BlendMode::SourceOver if color.a == u8::MAX => ColorBlend::Replace,
        BlendMode::SourceOver => ColorBlend::SourceOver,
        BlendMode::Additive => ColorBlend::Additive,
    };
    // On `wide` the masked blends measured 0.38-0.58x of the scalar writes
    // on the CM5 and 0.15-0.47x on an x86-64 host.
    (width >= MIN_VECTOR_SPAN && crate::pixels::packed_vector_route(true)).then_some(blend)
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
    let vector = vector_additive_rows(src_channels, dst_channels, blend, width);
    let height = window.height as usize;
    let (src_bpp, dst_bpp) = (
        src_channels.bytes_per_pixel(),
        dst_channels.bytes_per_pixel(),
    );
    // Overlays `pixels` pixels: a row, or a band of whole rows.
    let overlay = |pixels: usize, src: &[u8], dst: &mut [u8]| {
        let backend =
            write_frame_overlay_row(src_channels, dst_channels, pixels, src, dst, blend, vector)?;
        eidos_frame::backend_tally::note(backend, pixels);
        Ok(())
    };
    let tight_src = src.try_as_contiguous_visible_plane(0)?;
    let (rows, summary) =
        eidos_frame::backend_tally::tally_summary(CvBackendKind::ScalarSpecialized, || {
            // Tight planes overlay as whole-row bands, sparing the per-row
            // setup. A three-byte source has no alpha, so every blend is a
            // row copy or a saturating add: light rows that Rayon's per-call
            // cost outweighs below 2 MiB.
            if let Some(src_plane) = tight_src
                && let Some(mut dst_plane) = dst.try_as_contiguous_visible_plane_mut(0)?
            {
                let dst_slice = dst_plane.data();
                let policy = if src_bpp == 3 {
                    eidos_frame::row_execution::auto_policy_with_min_bytes(
                        dst_slice.len(),
                        ROW_PARALLEL_MIN_BYTES,
                    )
                } else {
                    eidos_frame::row_execution::RowExecutionPolicy::Auto
                };
                return eidos_frame::row_execution::for_each_tight_band_mut(
                    dst_slice,
                    height,
                    width * dst_bpp,
                    policy,
                    OVERLAY_ROWS,
                    |band, dst| {
                        let src =
                            &src_plane[band.start * width * src_bpp..band.end * width * src_bpp];
                        overlay(band.len() * width, src, dst)
                    },
                );
            }
            // Strided three-byte rows stay serial: through the per-row
            // executor they measured 0.7-1.2x of serial rows at 1080p.
            let policy = if src_bpp == 3 {
                eidos_frame::row_execution::RowExecutionPolicy::Serial
            } else {
                eidos_frame::row_execution::RowExecutionPolicy::Auto
            };
            let src_visible_rows = src.visible_rows(0)?;
            eidos_frame::row_execution::for_each_visible_row_mut_rayon_or_loop(
                dst,
                0,
                policy,
                OVERLAY_ROWS,
                |y, dst_row| {
                    let src_row =
                        src_visible_rows
                            .row(y)
                            .ok_or(EidosError::InvalidFrameDescriptor {
                                reason: "frame overlay source row is outside row data",
                            })?;
                    overlay(width, src_row.data(), dst_row)
                },
            )
        });
    let rows = rows?;
    let pixels = summary.pixels;
    Ok(rows.on(
        draw_run(summary, dst_channels.bytes_per_pixel()).with_io_bytes(
            pixels.saturating_mul(src_channels.bytes_per_pixel() as u64),
            pixels.saturating_mul(dst_channels.bytes_per_pixel() as u64),
        ),
    ))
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
    vector: bool,
) -> EidosResult<CvBackendKind> {
    let bytes = width.saturating_mul(src_channels.bytes_per_pixel());
    if vector && src.len() >= bytes && dst.len() >= bytes {
        return Ok(saturating_add_row(&src[..bytes], &mut dst[..bytes]));
    }
    let blend = match blend {
        BlendMode::Replace => PackedOverlayBlendMode::Replace,
        BlendMode::SourceOver => PackedOverlayBlendMode::SourceOver,
        BlendMode::Additive => PackedOverlayBlendMode::Additive,
    };
    overlay_packed_row_with_backend(src_channels, dst_channels, width, src, dst, blend)
}

/// Whether a frame overlay's rows run on the vector layer: only same-layout
/// additive rows of opaque three-byte pixels, which are saturating byte adds.
///
/// Every other overlay either copies or reads a per-pixel alpha. Through
/// `load4` the alpha blends measured no faster than the SSSE3 and NEON
/// kernels in eidos-frame on AVX2, and 15-20% slower than the scalar rows on
/// `wide` and the portable arrays. The arrays also add bytes slower than the
/// auto-vectorized scalar loop, so they keep it.
fn vector_additive_rows(
    src_channels: eidos_frame::PackedChannels,
    dst_channels: eidos_frame::PackedChannels,
    blend: BlendMode,
    width: usize,
) -> bool {
    src_channels == dst_channels
        && src_channels.bytes_per_pixel() == 3
        && blend == BlendMode::Additive
        && width >= MIN_VECTOR_SPAN
        && dispatched_backend() != CvBackendKind::ScalarSpecialized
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
