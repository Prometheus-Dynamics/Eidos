//! Telemetry facts shared by mask operations: the paths luma-input
//! operations declare (native luma vs luma derived from YUYV / packed color)
//! and the [`CvRun`](eidos_core::CvRun) volumes one call records.

use eidos_core::{CvOperationId, CvPathDeclaration, CvPathKind, FourCc};
use eidos_frame::{FrameFormatClass, PackedChannels, visible_frame_bytes};

/// One accepted luma input format.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LumaInput {
    pub(crate) format: FourCc,
    /// `Native` when the luma plane is read directly (R8/GREY/NV12),
    /// `DerivedLuma` when YUYV or packed color is converted to luma.
    pub(crate) path_kind: CvPathKind,
    pub(crate) reads_per_pixel: u8,
}

pub(crate) const LUMA_INPUTS: [LumaInput; 10] = [
    luma_input(FourCc::R8, CvPathKind::Native, 1),
    luma_input(FourCc::GREY, CvPathKind::Native, 1),
    luma_input(FourCc::NV12, CvPathKind::Native, 1),
    luma_input(FourCc::YUYV, CvPathKind::DerivedLuma, 2),
    luma_input(FourCc::RG24, CvPathKind::DerivedLuma, 3),
    luma_input(FourCc::RGB3, CvPathKind::DerivedLuma, 3),
    luma_input(FourCc::BGR3, CvPathKind::DerivedLuma, 3),
    luma_input(FourCc::BG24, CvPathKind::DerivedLuma, 3),
    luma_input(FourCc::RGBA, CvPathKind::DerivedLuma, 4),
    luma_input(FourCc::BGRA, CvPathKind::DerivedLuma, 4),
];

/// Number of paths [`luma_to_mask_paths`] declares: every luma input to each
/// mask output format.
pub(crate) const LUMA_TO_MASK_PATH_COUNT: usize = LUMA_INPUTS.len() * crate::MASK_FORMATS.len();

const fn luma_input(format: FourCc, path_kind: CvPathKind, reads_per_pixel: u8) -> LumaInput {
    LumaInput {
        format,
        path_kind,
        reads_per_pixel,
    }
}

/// Declares one path per accepted luma input and mask output format for a
/// luma-in, mask-out operation.
pub(crate) const fn luma_to_mask_paths(
    operation_id: CvOperationId,
) -> [CvPathDeclaration; LUMA_TO_MASK_PATH_COUNT] {
    let outputs = crate::MASK_FORMATS;
    let mut paths = [CvPathDeclaration::new(
        operation_id,
        CvPathKind::Native,
        FourCc::R8,
        FourCc::R8,
        1,
        1,
    ); LUMA_TO_MASK_PATH_COUNT];
    let mut index = 0;
    while index < LUMA_TO_MASK_PATH_COUNT {
        let input = LUMA_INPUTS[index / outputs.len()];
        paths[index] = CvPathDeclaration::new(
            operation_id,
            input.path_kind,
            input.format,
            outputs[index % outputs.len()],
            input.reads_per_pixel,
            1,
        );
        index += 1;
    }
    paths
}

/// The accepted luma input for `format`, if any.
pub(crate) fn find_luma_input(format: FourCc) -> Option<&'static LumaInput> {
    let format = eidos_frame::luma_layout_twin(format);
    LUMA_INPUTS.iter().find(|input| input.format == format)
}

/// The path a call on `format` takes: native luma, or luma derived from
/// YUYV / packed color. Formats outside [`LUMA_INPUTS`] report `Unsupported`.
pub(crate) fn luma_path_kind(format: FourCc) -> CvPathKind {
    find_luma_input(format).map_or(CvPathKind::Unsupported, |input| input.path_kind)
}

/// Bytes one call reads from a `width` x `height` region of `format`.
pub(crate) fn luma_input_bytes(format: FourCc, width: u32, height: u32) -> u64 {
    let class = match format {
        FourCc::R8
        | FourCc::GREY
        | FourCc::NV12
        | FourCc::NV21
        | FourCc::I420
        | FourCc::YU12
        | FourCc::YV12 => FrameFormatClass::Luma8,
        FourCc::YUYV => FrameFormatClass::Yuyv,
        FourCc::UYVY => FrameFormatClass::Uyvy,
        FourCc::RG24 | FourCc::RGB3 | FourCc::BG24 | FourCc::BGR3 => {
            FrameFormatClass::PackedColor(PackedChannels::Rgb)
        }
        FourCc::RGBA | FourCc::BGRA => FrameFormatClass::PackedColor(PackedChannels::Rgba),
        _ => return 0,
    };
    visible_frame_bytes(width, height, class).unwrap_or(0) as u64
}

/// Bytes one call writes to a `width` x `height` mask region.
pub(crate) fn mask_bytes(width: u32, height: u32) -> u64 {
    visible_frame_bytes(width, height, FrameFormatClass::Luma8).unwrap_or(0) as u64
}

/// Pixels in a `width` x `height` region.
pub(crate) fn pixel_count(width: u32, height: u32) -> u64 {
    u64::from(width) * u64::from(height)
}

/// A call that read `format` luma over `width` x `height` and wrote the same
/// region of a mask, on the path that format takes.
pub(crate) fn luma_to_mask_run(
    format: FourCc,
    width: u32,
    height: u32,
    backend: eidos_core::CvBackendKind,
) -> eidos_core::CvRun {
    let pixels = pixel_count(width, height);
    eidos_core::CvRun::new(luma_path_kind(format), backend)
        .with_pixels(pixels, pixels)
        .with_io_bytes(
            luma_input_bytes(format, width, height),
            mask_bytes(width, height),
        )
}

/// A native mask call that read `input_pixels` and wrote `output_pixels`
/// one-byte samples.
pub(crate) fn mask_run(
    backend: eidos_core::CvBackendKind,
    input_pixels: u64,
    output_pixels: u64,
) -> eidos_core::CvRun {
    eidos_core::CvRun::new(CvPathKind::Native, backend)
        .with_pixels(input_pixels, output_pixels)
        .with_io_bytes(input_pixels, output_pixels)
}

/// [`eidos_frame::backend_tally::tally`] for a whole operation call: the
/// backend that wrote most output pixels, where the rows noted theirs. A
/// route whose rows note nothing wrote its `pixels` output pixels itself
/// with the `route` backend, and that is noted, so every route reports.
pub(crate) fn tally_route<T>(
    route: eidos_core::CvBackendKind,
    pixels: u64,
    work: impl FnOnce() -> T,
) -> (T, eidos_core::CvBackendKind) {
    let (value, summary) = eidos_frame::backend_tally::tally_summary(route, work);
    if summary.pixels == 0 {
        eidos_frame::backend_tally::note(route, usize::try_from(pixels).unwrap_or(usize::MAX));
    }
    (value, summary.backend)
}

/// Runs one measured call and labels its [`CvRun`](eidos_core::CvRun) with
/// the backend that wrote most output pixels ([`tally_route`], with the
/// run's own backend and output pixels for routes that note nothing).
pub(crate) fn noted_run<T>(
    work: impl FnOnce() -> crate::EidosResult<(T, eidos_core::CvRun)>,
) -> crate::EidosResult<(T, eidos_core::CvRun)> {
    let (result, summary) =
        eidos_frame::backend_tally::tally_summary(eidos_core::CvBackendKind::Unknown, work);
    let (value, mut run) = result?;
    if summary.pixels == 0 {
        eidos_frame::backend_tally::note(
            run.backend,
            usize::try_from(run.output_pixels).unwrap_or(usize::MAX),
        );
    } else {
        run.backend = summary.backend;
    }
    Ok((value, run))
}

/// [`eidos_core::CvMetricsState::measure`] whose run is labelled by
/// [`noted_run`].
pub(crate) trait MeasureNoted {
    fn measure_noted<T>(
        &mut self,
        input_format: FourCc,
        output_format: FourCc,
        dimensions: eidos_core::CvDimensions,
        work: impl FnOnce() -> crate::EidosResult<(T, eidos_core::CvRun)>,
    ) -> crate::EidosResult<T>;
}

impl MeasureNoted for eidos_core::CvMetricsState {
    fn measure_noted<T>(
        &mut self,
        input_format: FourCc,
        output_format: FourCc,
        dimensions: eidos_core::CvDimensions,
        work: impl FnOnce() -> crate::EidosResult<(T, eidos_core::CvRun)>,
    ) -> crate::EidosResult<T> {
        self.measure(input_format, output_format, dimensions, || noted_run(work))
    }
}
