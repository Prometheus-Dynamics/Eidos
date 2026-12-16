use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

static MERGE_MASKS_PATHS: [CvPathDeclaration; 2] = CvPathDeclaration::native_for(
    CvOperationId::ColorMergeMasks,
    [FourCc::R8, FourCc::GREY],
    2,
    1,
);

impl MergeMasks {
    pub fn new() -> Self {
        Self {
            metrics: CvMetricsState::new(CvOperationId::ColorMergeMasks),
        }
    }

    pub fn apply(&mut self, args: MergeMasksArgs<'_>) -> EidosResult<()> {
        let output = args.dst.as_frame().descriptor();
        // The inputs are validated to share the destination's layout; report
        // the first one's format when there is one.
        let input = args
            .masks
            .first()
            .map_or_else(|| output.clone(), |mask| mask.as_frame().descriptor());
        measure_color(&mut self.metrics, &input, output.fourcc, None, || {
            validate_mask_dst(args.dst)?;
            validate_writable(args.dst.as_frame_mut())?;
            for mask in args.masks {
                validate_mask_dst(mask)?;
                validate_same_dimensions(mask.as_frame(), args.dst.as_frame())?;
            }
            // The portable arrays lose to the auto-vectorized scalar loops;
            // every other backend runs the vector rows.
            let vector = crate::rows::lane_backend() != CvBackendKind::ScalarSpecialized;
            let pixels = frame_pixels(&output);
            let run = |backend| {
                CvRun::new(CvPathKind::Native, backend)
                    .with_pixels(pixels, pixels)
                    .with_io_bytes(pixels.saturating_mul(args.masks.len() as u64), pixels)
            };
            // Tight planes merge as whole-row bands, sparing the per-row setup.
            let (tight, backend) =
                eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
                    merge_tight_planes(args.masks, args.dst, vector)
                });
            if let Some(execution) = tight? {
                return Ok(execution.on(run(backend)));
            }
            // Strided planes stay serial in a frame loop of their own.
            let dst_width = args.dst.as_frame().plane_shape(0)?.width;
            // Up to `INLINE_MASKS` sources keep their row views on the stack.
            let mut inline_rows: [Option<eidos_core::VisibleRows<'_>>; INLINE_MASKS] =
                core::array::from_fn(|_| None);
            let (inline_refs, heap_rows, heap_refs);
            let mask_rows: &[&eidos_core::VisibleRows<'_>] = if args.masks.is_empty() {
                &[]
            } else if args.masks.len() <= INLINE_MASKS {
                for (slot, mask) in inline_rows.iter_mut().zip(args.masks) {
                    *slot = Some(mask.as_frame().visible_rows(0)?);
                }
                let first = inline_rows[0].as_ref().expect("non-empty masks");
                inline_refs = core::array::from_fn::<_, INLINE_MASKS, _>(|i| {
                    inline_rows[i].as_ref().unwrap_or(first)
                });
                &inline_refs[..args.masks.len()]
            } else {
                heap_rows = args
                    .masks
                    .iter()
                    .map(|mask| mask.as_frame().visible_rows(0))
                    .collect::<Result<Vec<_>, _>>()?;
                heap_refs = heap_rows.iter().collect::<Vec<_>>();
                &heap_refs
            };
            let mut dst_rows = args.dst.as_frame_mut().visible_rows_mut(0)?;
            let (result, backend) =
                eidos_frame::backend_tally::tally(CvBackendKind::ScalarSpecialized, || {
                    let mut result = Ok(());
                    dst_rows.for_each_row_mut(|y, mut dst_row| {
                        if result.is_err() {
                            return;
                        }
                        let dst = &mut dst_row.data()[..dst_width];
                        match merge_mask_row(mask_rows, y, vector, dst) {
                            Ok(backend) => eidos_frame::backend_tally::note(backend, dst_width),
                            Err(err) => result = Err(err),
                        }
                    });
                    result
                });
            result?;
            Ok(run(backend))
        })
    }
}

/// Source masks whose row views stay on the stack.
const INLINE_MASKS: usize = 8;

/// Merges whole planes when every source and the destination are tight,
/// as whole-row bands on the executor the scheduler picks, returning the
/// executor, or `None` to merge row by row.
fn merge_tight_planes(
    masks: &[&eidos_core::MaskFrame],
    dst: &mut eidos_core::MaskFrame,
    vector: bool,
) -> EidosResult<Option<eidos_frame::row_execution::ExecutionSummary>> {
    if masks.len() > INLINE_MASKS {
        return Ok(None);
    }
    let mut plane_views: [Option<eidos_core::PlaneView<'_>>; INLINE_MASKS] =
        core::array::from_fn(|_| None);
    for (plane, mask) in plane_views.iter_mut().zip(masks) {
        match mask.as_frame().try_as_contiguous_visible_plane(0)? {
            Some(data) => *plane = Some(data),
            None => return Ok(None),
        }
    }
    let planes: [&[u8]; INLINE_MASKS] =
        core::array::from_fn(|i| plane_views[i].as_deref().unwrap_or(&[]));
    let shape = dst.as_frame().plane_shape(0)?;
    let Some(mut dst) = dst.as_frame_mut().try_as_contiguous_visible_plane_mut(0)? else {
        return Ok(None);
    };
    let dst = dst.data();
    let planes = &planes[..masks.len()];
    // Rayon's per-call cost loses to the two-mask OR at 640x480 (0.6x
    // serial) and ties at 720p; from 1080p it is 1.5-3x faster.
    let policy = eidos_frame::row_execution::auto_policy_with_min_bytes(dst.len(), 1024 * 1024);
    eidos_frame::row_execution::for_each_tight_band_mut(
        dst,
        shape.height,
        shape.row_bytes,
        policy,
        // Bandwidth-bound: on AArch64 this keeps the serial merge, which
        // beat per-row Rayon 1.04-1.10x on the CM5.
        eidos_frame::row_execution::RowExecutionWorkHint::BandwidthBound,
        |band, dst| {
            let bytes = band.start * shape.row_bytes..band.end * shape.row_bytes;
            let mut sources: [&[u8]; INLINE_MASKS] = [&[]; INLINE_MASKS];
            for (source, plane) in sources.iter_mut().zip(planes) {
                *source = &plane[bytes.clone()];
            }
            let backend = merge_slices(&sources[..planes.len()], vector, dst);
            eidos_frame::backend_tally::note(backend, dst.len());
            Ok(())
        },
    )
    .map(Some)
}

/// ORs row `y` of every source into `dst` and returns the backend that
/// wrote it.
fn merge_mask_row(
    mask_rows: &[&eidos_core::VisibleRows<'_>],
    y: usize,
    vector: bool,
    dst: &mut [u8],
) -> EidosResult<CvBackendKind> {
    let width = dst.len();
    let mut sources: [&[u8]; INLINE_MASKS] = [&[]; INLINE_MASKS];
    if mask_rows.len() <= INLINE_MASKS {
        for (source, rows) in sources.iter_mut().zip(mask_rows) {
            *source = source_row(rows, y, width)?;
        }
        return Ok(merge_slices(&sources[..mask_rows.len()], vector, dst));
    }
    // More sources than fit on the stack: the first pair, then the rest in
    // place.
    let backend = merge_slices(
        &[
            source_row(mask_rows[0], y, width)?,
            source_row(mask_rows[1], y, width)?,
        ],
        vector,
        dst,
    );
    for rows in &mask_rows[2..] {
        merge_into(source_row(rows, y, width)?, vector, dst);
    }
    Ok(backend)
}

fn source_row<'a>(
    rows: &'a eidos_core::VisibleRows<'_>,
    y: usize,
    width: usize,
) -> EidosResult<&'a [u8]> {
    rows.row(y)
        .map(|row| &row.data()[..width])
        .ok_or(EidosError::InvalidFrameDescriptor {
            reason: "merge-mask row is outside mask data",
        })
}

/// ORs every source into `dst`, all as long as `dst`, and returns the
/// backend that wrote it. One pass writes the first pair; any further
/// masks are ORed in place.
fn merge_slices(sources: &[&[u8]], vector: bool, dst: &mut [u8]) -> CvBackendKind {
    match sources {
        [] => dst.fill(0),
        [only] => dst.copy_from_slice(only),
        [first, second, rest @ ..] if vector => {
            let backend = crate::rows::or_masks_row(first, second, dst);
            for source in rest {
                crate::rows::or_mask_into_row(source, dst);
            }
            return backend;
        }
        [first, second, rest @ ..] => {
            for ((value, &a), &b) in dst.iter_mut().zip(*first).zip(*second) {
                *value = a | b;
            }
            for source in rest {
                merge_into(source, false, dst);
            }
        }
    }
    CvBackendKind::ScalarSpecialized
}

/// ORs `source` into `dst`.
fn merge_into(source: &[u8], vector: bool, dst: &mut [u8]) {
    if vector {
        crate::rows::or_mask_into_row(source, dst);
    } else {
        for (value, &mask) in dst.iter_mut().zip(source) {
            *value |= mask;
        }
    }
}

impl Default for MergeMasks {
    fn default() -> Self {
        Self::new()
    }
}

eidos_core::impl_cv_instrumented_op!(
    MergeMasks,
    CvOperationId::ColorMergeMasks,
    paths = &MERGE_MASKS_PATHS
);
