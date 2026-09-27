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
        FourCc::R8 | FourCc::GREY | FourCc::NV12 => FrameFormatClass::Luma8,
        FourCc::YUYV => FrameFormatClass::Yuyv,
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

std::thread_local! {
    static WIDEST_NOTED_BACKEND: std::cell::Cell<eidos_core::CvBackendKind> =
        const { std::cell::Cell::new(eidos_core::CvBackendKind::Unknown) };
}

/// Records that a main-kernel dispatcher just ran `backend` on this thread,
/// for the innermost enclosing [`tally_backend`].
///
/// Dispatchers whose SIMD choice sits several helper layers below the
/// operation (the local-statistics thresholds) note it here, at the exact
/// branch that runs the kernel, instead of threading it through every layer.
#[inline]
pub(crate) fn note_backend(backend: eidos_core::CvBackendKind) {
    WIDEST_NOTED_BACKEND.with(|widest| {
        if backend_width(backend) > backend_width(widest.get()) {
            widest.set(backend);
        }
    });
}

/// Runs `work` on this thread and returns the widest backend any dispatcher
/// noted while it ran, or `fallback` when every kernel stayed scalar.
pub(crate) fn tally_backend<T>(
    fallback: eidos_core::CvBackendKind,
    work: impl FnOnce() -> T,
) -> (T, eidos_core::CvBackendKind) {
    let outer = WIDEST_NOTED_BACKEND.replace(eidos_core::CvBackendKind::Unknown);
    let value = work();
    let noted = WIDEST_NOTED_BACKEND.replace(outer);
    // An enclosing tally also saw this work run.
    note_backend(noted);
    let backend = if noted == eidos_core::CvBackendKind::Unknown {
        fallback
    } else {
        noted
    };
    (value, backend)
}

/// Orders backends by vector width so a call that mixes kernels reports the
/// widest one it ran.
const fn backend_width(backend: eidos_core::CvBackendKind) -> u8 {
    use eidos_core::CvBackendKind as Backend;
    match backend {
        Backend::Unknown => 0,
        Backend::Scalar => 1,
        Backend::ScalarSpecialized => 2,
        Backend::PortableSimd | Backend::Neon | Backend::X86Sse2 => 3,
        Backend::X86Ssse3 => 4,
        Backend::X86Sse41 => 5,
        Backend::X86Avx2 => 6,
    }
}
