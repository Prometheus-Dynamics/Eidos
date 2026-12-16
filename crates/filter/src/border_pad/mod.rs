//! Non-Clamp borders on the Clamp row kernels.
//!
//! A window filter reads at most `pad` pixels outside the frame. Building a
//! luma copy of the frame that is `pad` pixels wider and taller on every
//! side, with each pad pixel already holding the value its border mode
//! gives, lets the Clamp kernels run unchanged: every output pixel reads
//! only pixels inside that copy, and those carry the border values the
//! per-tap sampler would have returned. The Clamp result is then copied
//! back over the frame's own pixels.
//!
//! `Skip` is not padded: it fails on the first sample outside the frame, so
//! it keeps the per-tap route, which reports that error.

use alloc::vec::Vec;
use eidos_core::FrameLeaseCompat as _;

use crate::{BorderMode, EidosResult, FrameToFrameArgs, LumaFrame};
use eidos_core::{EidosError, FourCc, FrameLease};
use eidos_frame::{LumaPolicy, luma_source_ref};
use eidos_sampling::border_coord;

/// Whether a filter with `border` runs its Clamp kernels on a padded copy.
pub(crate) fn uses_padded_source(border: BorderMode) -> bool {
    !matches!(border, BorderMode::Clamp | BorderMode::Skip)
}

/// The padded copies and maps [`apply_padded`] reuses: a frame of the same
/// size reuses them all, so a steady stream allocates nothing.
#[derive(Default)]
struct PadScratch {
    columns: Vec<Option<usize>>,
    line: Vec<u8>,
    src: Option<FrameLease>,
    dst: Option<LumaFrame>,
}

/// `frame` when it is an R8 frame of `width` x `height`, else a new one.
fn frame_of_size(
    frame: &mut Option<FrameLease>,
    width: usize,
    height: usize,
) -> EidosResult<&mut FrameLease> {
    let fits = frame.as_ref().is_some_and(|frame| {
        let resolution = frame.format().resolution;
        (
            resolution.width.get() as usize,
            resolution.height.get() as usize,
        ) == (width, height)
    });
    if !fits {
        *frame = Some(eidos_frame::allocate(
            FourCc::R8,
            width as u32,
            height as u32,
        )?);
    }
    Ok(frame.as_mut().expect("set above"))
}

#[cfg(feature = "std")]
std::thread_local! {
    static PAD_SCRATCH: core::cell::RefCell<PadScratch> = core::cell::RefCell::new(PadScratch::default());
}

/// Runs `work` with this thread's [`PadScratch`] (a fresh one when it is in
/// use further up the stack, or without `std`).
fn with_scratch<T>(work: impl FnOnce(&mut PadScratch) -> T) -> T {
    #[cfg(feature = "std")]
    {
        let mut work = Some(work);
        let reused = PAD_SCRATCH.with(|cell| {
            cell.try_borrow_mut()
                .ok()
                .map(|mut scratch| (work.take().expect("runs once"))(&mut scratch))
        });
        if let Some(result) = reused {
            return result;
        }
        (work.take().expect("runs once"))(&mut PadScratch::default())
    }
    #[cfg(not(feature = "std"))]
    {
        work(&mut PadScratch::default())
    }
}

/// Runs `clamp_apply` (the filter's Clamp route, given the source and the
/// destination it must write) over `args` with `border` applied through a
/// padded luma copy that reaches `pad` pixels outside the frame.
///
/// `clamp_apply` receives a padded source and a padded destination of the
/// same size; only the frame-sized interior of the destination is copied
/// back. Errors from `clamp_apply` are returned unchanged. The padded copies
/// are kept per thread and reused for frames of the same size.
pub(crate) fn apply_padded(
    border: BorderMode,
    pad: usize,
    args: FrameToFrameArgs<'_>,
    clamp_apply: impl FnOnce(FrameToFrameArgs<'_>) -> EidosResult<()>,
) -> EidosResult<()> {
    let src = luma_source_ref(args.src, LumaPolicy::PreferNative)?;
    let src_rows = src.rows()?;
    let (width, height) = (src_rows.width(), src_rows.len());
    if width == 0 || height == 0 {
        return clamp_apply(args);
    }
    let (padded_width, padded_height) = (width + 2 * pad, height + 2 * pad);
    let fill = match border {
        BorderMode::Constant(value) => value,
        _ => 0,
    };
    with_scratch(|scratch| {
        let PadScratch {
            columns,
            line,
            src: padded_src,
            dst: padded_dst,
        } = scratch;
        // The column each padded coordinate maps to, or `None` where the
        // border gives the constant fill. The modes map each axis on its
        // own; Constant and Transparent give the fill on any axis out of
        // range, and rows the border maps to nothing are all fill.
        columns.clear();
        columns.extend((0..padded_width).map(|px| {
            border_coord(border, width, height, px as i32 - pad as i32, 0).map(|(x, _)| x)
        }));
        line.clear();
        line.resize(width, 0);
        let padded = frame_of_size(padded_src, padded_width, padded_height)?;
        {
            let mutability = padded.mutability();
            let mut write = padded
                .write()
                .ok_or(EidosError::FrameNotWritable { mutability })?;
            let plane = write.plane(0).ok_or(EidosError::InvalidFrameDescriptor {
                reason: "padded source plane is missing",
            })?;
            let stride = plane.stride;
            let bytes = plane.data;
            for py in 0..padded_height {
                let out = &mut bytes[py * stride..py * stride + padded_width];
                let Some((_, source_y)) =
                    border_coord(border, width, height, 0, py as i32 - pad as i32)
                else {
                    out.fill(fill);
                    continue;
                };
                src_rows.row(source_y)?.copy_luma_to(line)?;
                // Frame columns map to themselves; only the pad columns need
                // the map.
                out[pad..pad + width].copy_from_slice(line);
                for px in (0..pad).chain(pad + width..padded_width) {
                    out[px] = columns[px].map_or(fill, |x| line[x]);
                }
            }
        }
        let fits = padded_dst.as_ref().is_some_and(|dst| {
            let resolution = dst.as_frame().format().resolution;
            (
                resolution.width.get() as usize,
                resolution.height.get() as usize,
            ) == (padded_width, padded_height)
        });
        if !fits {
            *padded_dst = Some(LumaFrame::from_frame_unchecked(eidos_frame::allocate(
                FourCc::R8,
                padded_width as u32,
                padded_height as u32,
            )?));
        }
        let padded_dst = padded_dst.as_mut().expect("set above");
        clamp_apply(FrameToFrameArgs {
            src: padded_src.as_ref().expect("set above").into(),
            dst: padded_dst,
        })?;
        copy_interior(
            padded_dst.as_frame(),
            pad,
            args.dst.as_frame_mut(),
            width,
            height,
        )
    })
}

fn copy_interior(
    padded: &FrameLease,
    pad: usize,
    dst: &mut FrameLease,
    width: usize,
    height: usize,
) -> EidosResult<()> {
    let rows = padded.visible_rows(0)?;
    let mut result = Ok(());
    dst.visible_rows_mut(0)?.for_each_row_mut(|y, mut row| {
        if result.is_err() || y >= height {
            return;
        }
        let Some(source) = rows.row(y + pad) else {
            result = Err(EidosError::InvalidFrameDescriptor {
                reason: "padded border copy is shorter than the frame",
            });
            return;
        };
        row.data()[..width].copy_from_slice(&source.data()[pad..pad + width]);
    });
    result
}
