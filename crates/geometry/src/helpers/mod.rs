use crate::EidosResult;
use eidos_core::{EidosError, FrameLease, FrameLeaseCompat as _, FrameRef};
use eidos_frame::{FrameFormatClass, visible_row_bytes};

pub(crate) fn validate_compatible_format(src: FrameRef<'_>, dst: &FrameLease) -> EidosResult<()> {
    if src.descriptor().fourcc != dst.descriptor().fourcc {
        return Err(EidosError::IncompatibleFrames {
            reason: "source and destination formats differ",
        });
    }
    Ok(())
}

pub(crate) fn first_plane_bytes_per_pixel(format: FrameFormatClass) -> EidosResult<usize> {
    let row_bytes = visible_row_bytes(1, format).ok_or(EidosError::UnsupportedFormat {
        fourcc: eidos_core::FourCc::R8,
    })?;
    if matches!(format, FrameFormatClass::Nv12) {
        return Ok(1);
    }
    Ok(row_bytes)
}

pub(crate) fn copy_pixel(
    src: &[u8],
    dst: &mut [u8],
    sx: usize,
    dx: usize,
    bpp: usize,
    op: &'static str,
) -> EidosResult<()> {
    let src_start = sx
        .checked_mul(bpp)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "source pixel byte offset overflowed",
        })?;
    let dst_start = dx
        .checked_mul(bpp)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "destination pixel byte offset overflowed",
        })?;
    let src_pixel =
        src.get(src_start..src_start + bpp)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: match op {
                    "resize" => "resize source pixel is outside row data",
                    "rotate" => "rotate source pixel is outside row data",
                    _ => "crop source pixel is outside row data",
                },
            })?;
    let dst_pixel =
        dst.get_mut(dst_start..dst_start + bpp)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: match op {
                    "resize" => "resize destination pixel is outside row data",
                    "rotate" => "rotate destination pixel is outside row data",
                    _ => "crop destination pixel is outside row data",
                },
            })?;
    dst_pixel.copy_from_slice(src_pixel);
    Ok(())
}

/// The vector backend [`eidos_frame::vector::dispatch`] selects, grouped as
/// row routes choose between lanes and scalar rows, once per frame.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Lanes {
    /// Native channel moves and byte shuffles (AVX2, NEON).
    Native,
    /// The portable `wide` backend.
    Wide,
    /// SSE2 and the portable arrays.
    Other,
}

impl Lanes {
    pub(crate) fn selected() -> Self {
        match (
            eidos_frame::vector::fast_channel_split(),
            dispatched_backend(),
        ) {
            (true, _) => Self::Native,
            (false, eidos_core::CvBackendKind::PortableSimd) => Self::Wide,
            (false, _) => Self::Other,
        }
    }

    /// Whether a route that wins with native moves runs on the lanes, given
    /// the operation's measured `wide` verdict.
    pub(crate) fn take(self, wide: bool) -> bool {
        match self {
            Self::Native => true,
            Self::Wide => wide,
            Self::Other => false,
        }
    }
}

/// What a geometry row traversal mostly does, which sets where Rayon pays.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum RowWork {
    /// Row copies and pixel moves, bound by memory bandwidth.
    Copy,
    /// Light arithmetic over every source byte (area means), close to
    /// bandwidth-bound.
    Light,
    /// Per-pixel arithmetic, coordinate math and gathers.
    Kernel,
}

/// Whether a traversal of `rows` rows over `bytes` bytes of `work` runs on
/// Rayon, by the shared automatic gate for the work's hint. Copies are
/// bandwidth-bound, which the gate keeps serial below a total of about
/// 1 MB. Light rows pay sooner on x86-64 (640x480 luma area halves and
/// clamped translations: 1.1-1.7x on four workers) and keep the
/// bandwidth gate on AArch64, whose memory system one core saturates.
pub(crate) fn rayon_pays(rows: usize, bytes: usize, work: RowWork) -> bool {
    use eidos_frame::row_execution::{RowExecutionWorkHint, auto_prefers_rayon_with_hint};
    let hint = match work {
        RowWork::Copy => RowExecutionWorkHint::BandwidthBound,
        RowWork::Light if cfg!(target_arch = "aarch64") => RowExecutionWorkHint::BandwidthBound,
        RowWork::Light => RowExecutionWorkHint::Balanced,
        RowWork::Kernel => RowExecutionWorkHint::ComputeHeavy,
    };
    auto_prefers_rayon_with_hint(rows, bytes, hint)
}

/// The rows of one band of [`for_each_band`]: row `i` starts at byte `i *
/// stride` of `data` and holds `row_bytes` visible bytes.
pub(crate) struct Band<'a> {
    pub(crate) data: &'a mut [u8],
    pub(crate) rows: usize,
    pub(crate) stride: usize,
    pub(crate) row_bytes: usize,
}

impl Band<'_> {
    /// The visible bytes of row `index`.
    pub(crate) fn row(&mut self, index: usize) -> &mut [u8] {
        let start = index * self.stride;
        &mut self.data[start..start + self.row_bytes]
    }
}

/// Applies `band_fn` to consecutive bands of `band_rows` visible rows of
/// `frame`'s first plane (the last band may be shorter), passing each
/// band's first row: on Rayon where `parallel`, otherwise as one band on
/// the calling thread. Unlike the shared row executor, whose automatic gate
/// weighs the destination, the caller decides, so downscales can weigh the
/// source they read, and bands are few and whole.
pub(crate) fn for_each_band<F>(
    frame: &mut eidos_core::FrameLease,
    parallel: bool,
    band_rows: usize,
    band_fn: F,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary>
where
    F: Fn(usize, Band<'_>) -> EidosResult<()> + Sync,
{
    use eidos_frame::row_execution::ExecutionSummary;
    let band_rows = band_rows.max(1);
    let shape = frame.plane_shape(0)?;
    // Validates the writable layout and materializes owned storage before
    // the plane span is borrowed.
    let _ = frame.visible_rows_mut(0)?;
    let span = if shape.height == 0 || shape.row_bytes == 0 {
        0
    } else {
        (shape.height - 1)
            .checked_mul(shape.stride)
            .and_then(|prefix| prefix.checked_add(shape.row_bytes))
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "banded row traversal plane span overflowed",
            })?
    };
    let mutability = frame.mutability();
    let mut write = frame
        .write()
        .ok_or(EidosError::FrameNotWritable { mutability })?;
    let plane = write.plane(0).ok_or(EidosError::InvalidFrameDescriptor {
        reason: "banded row traversal plane is missing",
    })?;
    let data = plane
        .data
        .get_mut(..span)
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "banded row traversal plane is shorter than its visible span",
        })?;
    if span == 0 {
        return Ok(ExecutionSummary::serial());
    }
    #[cfg(feature = "rayon")]
    if parallel {
        use rayon::prelude::*;
        let band = |start: usize, data| Band {
            data,
            rows: band_rows.min(shape.height - start),
            stride: shape.stride,
            row_bytes: shape.row_bytes,
        };
        // Output notes made on workers count toward the caller's tally,
        // once per task.
        let tally = eidos_frame::backend_tally::capture();
        data.par_chunks_mut(band_rows * shape.stride)
            .enumerate()
            .try_for_each_init(
                || tally.enter(),
                |_, (index, data)| {
                    let start = index * band_rows;
                    band_fn(start, band(start, data))
                },
            )?;
        return Ok(ExecutionSummary::from_parallelism(
            eidos_core::CvParallelismKind::Rayon,
            rayon::current_num_threads(),
        ));
    }
    let _ = (parallel, band_rows);
    band_fn(
        0,
        Band {
            data,
            rows: shape.height,
            stride: shape.stride,
            row_bytes: shape.row_bytes,
        },
    )?;
    Ok(ExecutionSummary::serial())
}

/// Applies `row_fn` to every visible row of `frame`'s first plane, on
/// Rayon bands of [`rayon_band_rows`] where `parallel`, see
/// [`for_each_band`].
pub(crate) fn for_each_row<F>(
    frame: &mut eidos_core::FrameLease,
    parallel: bool,
    row_fn: F,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary>
where
    F: Fn(usize, &mut [u8]) -> EidosResult<()> + Sync,
{
    let band_rows = rayon_band_rows(frame.descriptor().height as usize, 1);
    for_each_band(frame, parallel, band_rows, |start, mut band| {
        for local in 0..band.rows {
            row_fn(start + local, band.row(local))?;
        }
        Ok(())
    })
}

/// [`for_each_row`] on Rayon where [`rayon_pays`] takes `work` over the
/// frame's visible first plane.
pub(crate) fn for_each_work_row<F>(
    frame: &mut eidos_core::FrameLease,
    work: RowWork,
    row_fn: F,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary>
where
    F: Fn(usize, &mut [u8]) -> EidosResult<()> + Sync,
{
    let shape = frame.plane_shape(0)?;
    let parallel = rayon_pays(
        shape.height,
        shape.row_bytes.saturating_mul(shape.height),
        work,
    );
    for_each_row(frame, parallel, row_fn)
}

/// Bands per Rayon worker. Geometry rows cost the same, so few bands
/// balance; two per worker measured up to 1.2x faster than four on small
/// frames (640x480 flips, area halves, nearest warps), while one per worker
/// lost up to 0.8x on loaded cores.
const BANDS_PER_WORKER: usize = 2;

/// Rows per band of a Rayon traversal: [`BANDS_PER_WORKER`] bands per
/// worker, rounded up to a multiple of `multiple`.
pub(crate) fn rayon_band_rows(rows: usize, multiple: usize) -> usize {
    #[cfg(feature = "rayon")]
    let workers = rayon::current_num_threads().max(1);
    #[cfg(not(feature = "rayon"))]
    let workers = 1;
    rows.div_ceil(workers * BANDS_PER_WORKER)
        .max(1)
        .next_multiple_of(multiple)
}

/// The backend [`eidos_frame::vector::dispatch`] selects, for routes chosen
/// once per frame.
pub(crate) fn dispatched_backend() -> eidos_core::CvBackendKind {
    struct Probe;
    impl eidos_frame::vector::U8Kernel for Probe {
        type Output = ();
        fn run<V: eidos_frame::vector::U8x>(self) {}
    }
    eidos_frame::vector::dispatch(Probe).1
}

/// Runs one operation call in a backend tally. Row kernels note the pixels
/// they write; when none did, the whole output came from the route the call
/// reports, so `written` gives that backend and the output pixels to note.
pub(crate) fn tally_output<T>(
    work: impl FnOnce() -> EidosResult<T>,
    written: impl FnOnce(&T) -> (eidos_core::CvBackendKind, usize),
) -> EidosResult<T> {
    let (result, noted) =
        eidos_frame::backend_tally::tally_summary(eidos_core::CvBackendKind::Unknown, work);
    if let Ok(value) = &result {
        let (backend, pixels) = written(value);
        note_unless_noted(noted, backend, pixels);
    }
    result
}

/// Notes `backend` for `pixels` when a call's tally `noted` no pixels.
pub(crate) fn note_unless_noted(
    noted: eidos_frame::backend_tally::TallySummary,
    backend: eidos_core::CvBackendKind,
    pixels: usize,
) {
    if noted.pixels == 0 {
        eidos_frame::backend_tally::note(backend, pixels);
    }
}
