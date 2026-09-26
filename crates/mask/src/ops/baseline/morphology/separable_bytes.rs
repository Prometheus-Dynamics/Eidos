//! Separable byte-domain rectangular erode/dilate.
//!
//! Binary erosion is "every sample in the window is nonzero", which equals
//! `min(window) != 0`; dilation is `max(window) != 0`. A rectangle separates
//! into a vertical min/max over `2r + 1` rows followed by a horizontal one,
//! both plain byte loops over row slices that the compiler vectorizes on the
//! baseline target. Samples outside the frame are background (zero), matching
//! the packed route and OpenCV's `BORDER_CONSTANT` 0.

use super::*;

/// Worker-local vertical reduction row.
pub(crate) struct SeparableMorphologyRow {
    vertical: Vec<u8>,
}

pub(crate) fn morphology_rect_separable_bytes(
    src: &MaskFrame,
    dst: &mut MaskFrame,
    radius: usize,
    dilate: bool,
) -> EidosResult<eidos_frame::row_execution::ExecutionSummary> {
    let src_rows = src.as_frame().visible_rows(0)?;
    let width = src_rows.row_bytes();
    let height = src_rows.len();
    {
        let dst_rows = dst.as_frame().visible_rows(0)?;
        if dst_rows.len() != height || dst_rows.row_bytes() != width {
            return Err(EidosError::IncompatibleFrames {
                reason: "morphology source and destination shapes differ",
            });
        }
    }
    let row_report = eidos_frame::row_execution::for_each_visible_row_mut_with_state(
        dst.as_frame_mut(),
        0,
        || SeparableMorphologyRow {
            vertical: vec![0; width],
        },
        |state, y, dst_row| {
            let vertical = &mut state.vertical[..width];
            vertical_reduce(src_rows, y, height, radius, dilate, vertical)?;
            horizontal_reduce(vertical, radius, dilate, &mut dst_row[..width]);
            Ok(())
        },
    )?;
    let mut report = eidos_frame::row_execution::ExecutionSummary::default();
    report.merge(row_report);
    Ok(report)
}

#[inline(always)]
fn pick(dilate: bool, a: u8, b: u8) -> u8 {
    if dilate { a.max(b) } else { a.min(b) }
}

fn vertical_reduce(
    src_rows: eidos_core::VisibleRows<'_>,
    y: usize,
    height: usize,
    radius: usize,
    dilate: bool,
    vertical: &mut [u8],
) -> EidosResult<()> {
    let width = vertical.len();
    let first = y.saturating_sub(radius);
    let last = (y + radius).min(height - 1);
    // An erosion window that reaches outside the frame includes background.
    if !dilate && (y < radius || y + radius >= height) {
        vertical.fill(0);
        return Ok(());
    }
    let row = |index: usize| {
        src_rows.row(index).map(|row| &row.data()[..width]).ok_or(
            EidosError::InvalidFrameDescriptor {
                reason: "morphology source row is outside frame data",
            },
        )
    };
    vertical.copy_from_slice(row(first)?);
    for index in first + 1..=last {
        for (value, &sample) in vertical.iter_mut().zip(row(index)?) {
            *value = pick(dilate, *value, sample);
        }
    }
    Ok(())
}

fn horizontal_reduce(vertical: &[u8], radius: usize, dilate: bool, dst: &mut [u8]) {
    let width = vertical.len();
    let on = |value: u8| 0u8.wrapping_sub(u8::from(value != 0));
    // Columns whose window leaves the frame: erosion sees background there;
    // dilation reduces over the in-frame part only.
    let edge = |x: usize| {
        if !dilate {
            return 0;
        }
        let window = &vertical[x.saturating_sub(radius)..(x + radius + 1).min(width)];
        on(window.iter().copied().fold(0, u8::max))
    };
    if width <= 2 * radius {
        for (x, out) in dst.iter_mut().enumerate() {
            *out = edge(x);
        }
        return;
    }
    let interior = width - 2 * radius;
    let out = &mut dst[radius..radius + interior];
    match radius {
        1 => {
            for (((out, &left), &center), &right) in out
                .iter_mut()
                .zip(&vertical[..interior])
                .zip(&vertical[1..interior + 1])
                .zip(&vertical[2..])
            {
                *out = on(pick(dilate, pick(dilate, left, center), right));
            }
        }
        2 => {
            for (((((out, &a), &b), &c), &d), &e) in out
                .iter_mut()
                .zip(&vertical[..interior])
                .zip(&vertical[1..interior + 1])
                .zip(&vertical[2..interior + 2])
                .zip(&vertical[3..interior + 3])
                .zip(&vertical[4..])
            {
                let ab = pick(dilate, a, b);
                let cd = pick(dilate, c, d);
                *out = on(pick(dilate, pick(dilate, ab, cd), e));
            }
        }
        _ => {
            for (x, out) in out.iter_mut().enumerate() {
                let window = &vertical[x..x + 2 * radius + 1];
                let init = if dilate { 0 } else { u8::MAX };
                *out = on(window
                    .iter()
                    .fold(init, |acc, &value| pick(dilate, acc, value)));
            }
        }
    }
    for x in (0..radius).chain(width - radius..width) {
        dst[x] = edge(x);
    }
}
