pub(crate) use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(crate) fn is_boundary_at(
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> bool {
    if x > 0 && y > 0 && x + 1 < width && y + 1 < height {
        is_boundary_interior(mask_rows, x, y)
    } else {
        is_boundary(mask_rows, width, height, x, y)
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn push_scanline_run_boundary_points(
    points: &mut Vec<PointI>,
    roi_offset: PointI,
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
    left: usize,
    right: usize,
    y: usize,
) {
    if y == 0 || y + 1 == height {
        for x in left..=right {
            points.push(PointI {
                x: (x as i32).saturating_add(roi_offset.x),
                y: (y as i32).saturating_add(roi_offset.y),
            });
        }
        return;
    }

    if is_boundary(mask_rows, width, height, left, y) {
        points.push(PointI {
            x: (left as i32).saturating_add(roi_offset.x),
            y: (y as i32).saturating_add(roi_offset.y),
        });
    }
    if left == right {
        return;
    }

    // The run's interior in the rows above and below, sliced once.
    let interior = left + 1..right;
    let (top, bottom) = (
        &mask_rows[y - 1][interior.clone()],
        &mask_rows[y + 1][interior.clone()],
    );
    for (x, (&top, &bottom)) in interior.zip(top.iter().zip(bottom)) {
        if top == 0 || bottom == 0 {
            points.push(PointI {
                x: (x as i32).saturating_add(roi_offset.x),
                y: (y as i32).saturating_add(roi_offset.y),
            });
        }
    }

    if is_boundary(mask_rows, width, height, right, y) {
        points.push(PointI {
            x: (right as i32).saturating_add(roi_offset.x),
            y: (y as i32).saturating_add(roi_offset.y),
        });
    }
}

pub(crate) fn push_frame_boundary_points(
    points: &mut Vec<PointI>,
    roi_offset: PointI,
    width: usize,
    height: usize,
) {
    if width == 1 && height == 1 {
        points.push(PointI {
            x: roi_offset.x,
            y: roi_offset.y,
        });
        return;
    }
    if height == 1 {
        for x in 0..width {
            points.push(PointI {
                x: (x as i32).saturating_add(roi_offset.x),
                y: roi_offset.y,
            });
        }
        return;
    }
    if width == 1 {
        for y in 0..height {
            points.push(PointI {
                x: roi_offset.x,
                y: (y as i32).saturating_add(roi_offset.y),
            });
        }
        return;
    }

    for x in 0..width {
        points.push(PointI {
            x: (x as i32).saturating_add(roi_offset.x),
            y: roi_offset.y,
        });
    }
    for y in 1..height {
        points.push(PointI {
            x: (width as i32 - 1).saturating_add(roi_offset.x),
            y: (y as i32).saturating_add(roi_offset.y),
        });
    }
    for x in (0..width - 1).rev() {
        points.push(PointI {
            x: (x as i32).saturating_add(roi_offset.x),
            y: (height as i32 - 1).saturating_add(roi_offset.y),
        });
    }
    for y in (1..height - 1).rev() {
        points.push(PointI {
            x: roi_offset.x,
            y: (y as i32).saturating_add(roi_offset.y),
        });
    }
}

/// A full frame's border as a tracer follows it: [`push_frame_boundary_points`],
/// a one-row or one-column frame walked there and back when
/// `there_and_back` (the CCOMP tracers), and only the turns when
/// `chain_approx_simple`.
pub(crate) fn push_traced_frame_points(
    points: &mut Vec<PointI>,
    roi_offset: PointI,
    width: usize,
    height: usize,
    there_and_back: bool,
    chain_approx_simple: bool,
) {
    let first = points.len();
    push_frame_boundary_points(points, roi_offset, width, height);
    if there_and_back && (width == 1) != (height == 1) {
        for index in (first + 1..points.len() - 1).rev() {
            points.push(points[index]);
        }
    }
    if chain_approx_simple {
        keep_chain_turns(points, first);
    }
}

/// ChainApproxSimple over a traced chain, the tracers' rule: a point that
/// continues the last emitted point's step replaces it.
fn keep_chain_turns(points: &mut Vec<PointI>, first: usize) {
    let mut kept = first;
    let mut emitted = None;
    let mut previous = None;
    for index in first..points.len() {
        let point = points[index];
        let step = previous.map(|p: PointI| ((point.x - p.x).signum(), (point.y - p.y).signum()));
        previous = Some(point);
        if kept >= first + 2 && step.is_some() && emitted == step {
            points[kept - 1] = point;
            continue;
        }
        if kept > first {
            emitted = step;
        }
        points[kept] = point;
        kept += 1;
    }
    points.truncate(kept);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct BorderPoint {
    pub(crate) x: isize,
    pub(crate) y: isize,
}

pub(crate) const MOORE_DIRECTIONS: [BorderPoint; 8] = [
    BorderPoint { x: -1, y: 0 },
    BorderPoint { x: -1, y: -1 },
    BorderPoint { x: 0, y: -1 },
    BorderPoint { x: 1, y: -1 },
    BorderPoint { x: 1, y: 0 },
    BorderPoint { x: 1, y: 1 },
    BorderPoint { x: 0, y: 1 },
    BorderPoint { x: -1, y: 1 },
];

pub(crate) const SUZUKI_DIRECTIONS: [BorderPoint; 8] = [
    BorderPoint { x: 1, y: 0 },
    BorderPoint { x: 1, y: 1 },
    BorderPoint { x: 0, y: 1 },
    BorderPoint { x: -1, y: 1 },
    BorderPoint { x: -1, y: 0 },
    BorderPoint { x: -1, y: -1 },
    BorderPoint { x: 0, y: -1 },
    BorderPoint { x: 1, y: -1 },
];

pub(crate) const SUZUKI_NO_DIRECTION: usize = usize::MAX;
pub(crate) const SUZUKI_U8_RIGHT_FLAG: u8 = 0x80;
pub(crate) const SUZUKI_U8_LOW_MASK: u8 = 0x7f;
pub(crate) const SUZUKI_U8_MAX_LABEL: u8 = SUZUKI_U8_LOW_MASK;
pub(crate) const SUZUKI_ROW_EMPTY: u8 = 0;
pub(crate) const SUZUKI_ROW_MIXED: u8 = 1;
pub(crate) const SUZUKI_ROW_FULL: u8 = 2;
