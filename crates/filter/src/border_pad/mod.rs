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

use crate::{BorderMode, EidosResult, FrameToFrameArgs, LumaFrame};
use eidos_core::{EidosError, FourCc, FrameLease};
use eidos_frame::{LumaPolicy, luma_source};
use eidos_sampling::border_coord;

/// Whether a filter with `border` runs its Clamp kernels on a padded copy.
pub(crate) fn uses_padded_source(border: BorderMode) -> bool {
    !matches!(border, BorderMode::Clamp | BorderMode::Skip)
}

/// Runs `clamp_apply` (the filter's Clamp route, given the source and the
/// destination it must write) over `args` with `border` applied through a
/// padded luma copy that reaches `pad` pixels outside the frame.
///
/// `clamp_apply` receives a padded source and a padded destination of the
/// same size; only the frame-sized interior of the destination is copied
/// back. Errors from `clamp_apply` are returned unchanged.
pub(crate) fn apply_padded(
    border: BorderMode,
    pad: usize,
    args: FrameToFrameArgs<'_>,
    clamp_apply: impl FnOnce(FrameToFrameArgs<'_>) -> EidosResult<()>,
) -> EidosResult<()> {
    let src = luma_source(args.src, LumaPolicy::PreferNative)?;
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
    // The column and row each padded coordinate maps to, or `None` where
    // the border gives the constant fill. The modes map each axis on its
    // own; Constant and Transparent give the fill on any axis out of range.
    // Rows the border maps to nothing keep the fill the buffer starts with.
    let columns: Vec<Option<usize>> = (0..padded_width)
        .map(|px| border_coord(border, width, height, px as i32 - pad as i32, 0).map(|(x, _)| x))
        .collect();
    let mut bytes = vec![fill; padded_width * padded_height];
    let mut line = vec![0u8; width];
    for py in 0..padded_height {
        let Some((_, source_y)) = border_coord(border, width, height, 0, py as i32 - pad as i32)
        else {
            continue;
        };
        let out = &mut bytes[py * padded_width..(py + 1) * padded_width];
        let row = src_rows.row(source_y)?;
        row.copy_luma_to(&mut line)?;
        // Frame columns map to themselves; only the pad columns need the map.
        out[pad..pad + width].copy_from_slice(&line);
        for px in (0..pad).chain(pad + width..padded_width) {
            if let Some(x) = columns[px] {
                out[px] = line[x];
            }
        }
    }
    let padded_src = eidos_frame::from_bytes(
        FourCc::R8,
        padded_width as u32,
        padded_height as u32,
        &bytes,
    )?;
    let mut padded_dst = LumaFrame::from_frame_unchecked(eidos_frame::allocate(
        FourCc::R8,
        padded_width as u32,
        padded_height as u32,
    )?);
    clamp_apply(FrameToFrameArgs {
        src: &padded_src,
        dst: &mut padded_dst,
    })?;
    copy_interior(
        padded_dst.as_frame(),
        pad,
        args.dst.as_frame_mut(),
        width,
        height,
    )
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
