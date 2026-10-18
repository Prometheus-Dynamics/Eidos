pub(crate) use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
use eidos_frame::{
    first_nonzero_u8, last_nonzero_u8, row_all_nonzero_u8, row_all_zero_u8, slice_has_zero_u8,
};

mod trace;

pub(crate) use trace::{
    trace_suzuki_abe_border, trace_suzuki_abe_border_discard, trace_suzuki_abe_border_i16,
    trace_suzuki_abe_border_i16_mark_only, trace_suzuki_abe_border_u8,
    trace_suzuki_abe_border_u8_mark_only,
};

pub(crate) fn suzuki_parent_border_nbd(
    lnbd: i32,
    is_hole: bool,
    parent_by_nbd: &[i32],
    is_hole_by_nbd: &[bool],
) -> i32 {
    if lnbd <= 1 {
        return 1;
    }
    let lnbd_index = lnbd as usize;
    let lnbd_is_hole = is_hole_by_nbd.get(lnbd_index).copied().unwrap_or(false);
    if lnbd_is_hole == is_hole {
        parent_by_nbd.get(lnbd_index).copied().unwrap_or(1)
    } else {
        lnbd
    }
}

#[inline]
pub(crate) fn suzuki_i16_direction_offsets(width: usize) -> [isize; 8] {
    let row = width as isize;
    [1, row + 1, row, row - 1, -1, -row - 1, -row, 1 - row]
}

#[inline]
pub(crate) fn suzuki_first_clockwise_i16(
    labels: &[i16],
    width: usize,
    height: usize,
    center_x: isize,
    center_y: isize,
    center_index: usize,
    from_x: isize,
    from_y: isize,
    direction_offsets: &[isize; 8],
) -> Option<BorderPoint> {
    if center_x > 0
        && center_y > 0
        && (center_x as usize) + 1 < width
        && (center_y as usize) + 1 < height
    {
        let start = suzuki_direction_index_unchecked(center_x, center_y, from_x, from_y);
        let (_, direction) =
            suzuki_nonzero_clockwise_i16_linear(labels, center_index, start, direction_offsets)?;
        let direction = SUZUKI_DIRECTIONS[direction];
        return Some(BorderPoint {
            x: center_x + direction.x,
            y: center_y + direction.y,
        });
    }

    suzuki_nonzero_clockwise_i16(labels, width, height, center_x, center_y, from_x, from_y, 0)
}

#[inline]
pub(crate) fn suzuki_nonzero_clockwise_i16_linear(
    labels: &[i16],
    center_index: usize,
    start: usize,
    direction_offsets: &[isize; 8],
) -> Option<(usize, usize)> {
    for step in 0..8 {
        let direction = (start + 16 - step) & 7;
        let candidate_index = center_index.wrapping_add_signed(direction_offsets[direction]);
        if labels[candidate_index] != 0 {
            return Some((candidate_index, direction));
        }
    }
    None
}

#[inline]
pub(crate) fn suzuki_u8_direction_offsets(padded_width: usize) -> [isize; 8] {
    let row = padded_width as isize;
    [1, row + 1, row, row - 1, -1, -row - 1, -row, 1 - row]
}

#[inline(always)]
pub(crate) fn suzuki_nonzero_clockwise_u8_linear(
    labels: &[u8],
    center_index: usize,
    start: usize,
    direction_offsets: &[isize; 8],
) -> Option<(usize, usize)> {
    macro_rules! check {
        ($direction:expr) => {{
            let direction = $direction;
            let candidate_index = center_index.wrapping_add_signed(direction_offsets[direction]);
            if suzuki_low_u8(labels[candidate_index]) != 0 {
                return Some((candidate_index, direction));
            }
        }};
    }
    match start & 7 {
        0 => {
            check!(0);
            check!(7);
            check!(6);
            check!(5);
            check!(4);
            check!(3);
            check!(2);
            check!(1);
        }
        1 => {
            check!(1);
            check!(0);
            check!(7);
            check!(6);
            check!(5);
            check!(4);
            check!(3);
            check!(2);
        }
        2 => {
            check!(2);
            check!(1);
            check!(0);
            check!(7);
            check!(6);
            check!(5);
            check!(4);
            check!(3);
        }
        3 => {
            check!(3);
            check!(2);
            check!(1);
            check!(0);
            check!(7);
            check!(6);
            check!(5);
            check!(4);
        }
        4 => {
            check!(4);
            check!(3);
            check!(2);
            check!(1);
            check!(0);
            check!(7);
            check!(6);
            check!(5);
        }
        5 => {
            check!(5);
            check!(4);
            check!(3);
            check!(2);
            check!(1);
            check!(0);
            check!(7);
            check!(6);
        }
        6 => {
            check!(6);
            check!(5);
            check!(4);
            check!(3);
            check!(2);
            check!(1);
            check!(0);
            check!(7);
        }
        _ => {
            check!(7);
            check!(6);
            check!(5);
            check!(4);
            check!(3);
            check!(2);
            check!(1);
            check!(0);
        }
    }
    None
}

#[inline(always)]
pub(crate) fn suzuki_nonzero_counter_clockwise_u8_linear(
    labels: &[u8],
    center_index: usize,
    start: usize,
    direction_offsets: &[isize; 8],
) -> Option<(usize, usize)> {
    macro_rules! check {
        ($direction:expr) => {{
            let direction = $direction;
            let candidate_index = center_index.wrapping_add_signed(direction_offsets[direction]);
            if suzuki_low_u8(labels[candidate_index]) != 0 {
                return Some((candidate_index, direction));
            }
        }};
    }
    match start & 7 {
        0 => {
            check!(1);
            check!(2);
            check!(3);
            check!(4);
            check!(5);
            check!(6);
            check!(7);
            check!(0);
        }
        1 => {
            check!(2);
            check!(3);
            check!(4);
            check!(5);
            check!(6);
            check!(7);
            check!(0);
            check!(1);
        }
        2 => {
            check!(3);
            check!(4);
            check!(5);
            check!(6);
            check!(7);
            check!(0);
            check!(1);
            check!(2);
        }
        3 => {
            check!(4);
            check!(5);
            check!(6);
            check!(7);
            check!(0);
            check!(1);
            check!(2);
            check!(3);
        }
        4 => {
            check!(5);
            check!(6);
            check!(7);
            check!(0);
            check!(1);
            check!(2);
            check!(3);
            check!(4);
        }
        5 => {
            check!(6);
            check!(7);
            check!(0);
            check!(1);
            check!(2);
            check!(3);
            check!(4);
            check!(5);
        }
        6 => {
            check!(7);
            check!(0);
            check!(1);
            check!(2);
            check!(3);
            check!(4);
            check!(5);
            check!(6);
        }
        _ => {
            check!(0);
            check!(1);
            check!(2);
            check!(3);
            check!(4);
            check!(5);
            check!(6);
            check!(7);
        }
    }
    None
}

pub(crate) fn suzuki_nonzero_clockwise(
    labels: &[i32],
    width: usize,
    height: usize,
    center_x: isize,
    center_y: isize,
    from_x: isize,
    from_y: isize,
    offset: usize,
) -> Option<BorderPoint> {
    let start = suzuki_direction_index(center_x, center_y, from_x, from_y)?;
    for step in 0..8 {
        let direction = SUZUKI_DIRECTIONS[(start + 16 - offset - step) & 7];
        let candidate = BorderPoint {
            x: center_x + direction.x,
            y: center_y + direction.y,
        };
        if suzuki_label(labels, width, height, candidate.x, candidate.y) != 0 {
            return Some(candidate);
        }
    }
    None
}

pub(crate) fn suzuki_nonzero_clockwise_i16(
    labels: &[i16],
    width: usize,
    height: usize,
    center_x: isize,
    center_y: isize,
    from_x: isize,
    from_y: isize,
    offset: usize,
) -> Option<BorderPoint> {
    let start = suzuki_direction_index(center_x, center_y, from_x, from_y)?;
    for step in 0..8 {
        let direction = SUZUKI_DIRECTIONS[(start + 16 - offset - step) & 7];
        let candidate = BorderPoint {
            x: center_x + direction.x,
            y: center_y + direction.y,
        };
        if suzuki_label_i16(labels, width, height, candidate.x, candidate.y) != 0 {
            return Some(candidate);
        }
    }
    None
}

#[inline]
pub(crate) fn suzuki_next_counter_clockwise_i16(
    labels: &[i16],
    width: usize,
    height: usize,
    current: BorderPoint,
    current_index: usize,
    previous: BorderPoint,
    direction_offsets: &[isize; 8],
) -> Option<(BorderPoint, usize)> {
    if current.x > 0
        && current.y > 0
        && (current.x as usize) + 1 < width
        && (current.y as usize) + 1 < height
    {
        let start = suzuki_direction_index_unchecked(current.x, current.y, previous.x, previous.y);
        let (next_index, next_direction) = suzuki_nonzero_counter_clockwise_i16_linear(
            labels,
            current_index,
            start,
            direction_offsets,
        )?;
        let direction = SUZUKI_DIRECTIONS[next_direction];
        return Some((
            BorderPoint {
                x: current.x + direction.x,
                y: current.y + direction.y,
            },
            next_index,
        ));
    }

    let next = suzuki_nonzero_counter_clockwise_i16(
        labels, width, height, current.x, current.y, previous.x, previous.y, 1,
    )?;
    let next_index = suzuki_index(width, height, next.x, next.y)?;
    Some((next, next_index))
}

#[inline]
pub(crate) fn suzuki_nonzero_counter_clockwise_i16_linear(
    labels: &[i16],
    center_index: usize,
    start: usize,
    direction_offsets: &[isize; 8],
) -> Option<(usize, usize)> {
    for step in 1..=8 {
        let direction = (start + step) & 7;
        let candidate_index = center_index.wrapping_add_signed(direction_offsets[direction]);
        if labels[candidate_index] != 0 {
            return Some((candidate_index, direction));
        }
    }
    None
}

pub(crate) fn suzuki_nonzero_counter_clockwise(
    labels: &[i32],
    width: usize,
    height: usize,
    center_x: isize,
    center_y: isize,
    from_x: isize,
    from_y: isize,
    offset: usize,
) -> Option<BorderPoint> {
    let start = suzuki_direction_index(center_x, center_y, from_x, from_y)?;
    for step in 0..8 {
        let direction = SUZUKI_DIRECTIONS[(start + offset + step) & 7];
        let candidate = BorderPoint {
            x: center_x + direction.x,
            y: center_y + direction.y,
        };
        if suzuki_label(labels, width, height, candidate.x, candidate.y) != 0 {
            return Some(candidate);
        }
    }
    None
}

pub(crate) fn suzuki_nonzero_counter_clockwise_i16(
    labels: &[i16],
    width: usize,
    height: usize,
    center_x: isize,
    center_y: isize,
    from_x: isize,
    from_y: isize,
    offset: usize,
) -> Option<BorderPoint> {
    let start = suzuki_direction_index(center_x, center_y, from_x, from_y)?;
    for step in 0..8 {
        let direction = SUZUKI_DIRECTIONS[(start + offset + step) & 7];
        let candidate = BorderPoint {
            x: center_x + direction.x,
            y: center_y + direction.y,
        };
        if suzuki_label_i16(labels, width, height, candidate.x, candidate.y) != 0 {
            return Some(candidate);
        }
    }
    None
}

pub(crate) fn suzuki_direction_index(
    center_x: isize,
    center_y: isize,
    x: isize,
    y: isize,
) -> Option<usize> {
    let direction = BorderPoint {
        x: x - center_x,
        y: y - center_y,
    };
    SUZUKI_DIRECTIONS
        .iter()
        .position(|candidate| *candidate == direction)
}

#[inline]
pub(crate) fn suzuki_direction_index_unchecked(
    center_x: isize,
    center_y: isize,
    x: isize,
    y: isize,
) -> usize {
    match (x - center_x, y - center_y) {
        (1, 0) => 0,
        (1, 1) => 1,
        (0, 1) => 2,
        (-1, 1) => 3,
        (-1, 0) => 4,
        (-1, -1) => 5,
        (0, -1) => 6,
        (1, -1) => 7,
        _ => 0,
    }
}

/// Whether the counter-clockwise search around a border pixel examined its
/// right neighbour (direction 0) and found it zero. The search starts after
/// `previous_direction` and stopped at `next_direction`, so the right
/// neighbour was examined when it comes strictly before the stop. Suzuki-Abe
/// marks a pixel as "right side seen" only in that case; a zero right
/// neighbour the search never looked at belongs to another border, such as
/// the hole inside a one-pixel-wide ring, whose start must stay possible.
#[inline(always)]
pub(crate) fn suzuki_right_zero_examined(previous_direction: usize, next_direction: usize) -> bool {
    let right_step = (7 + 8 - previous_direction) & 7;
    let next_step = (next_direction + 7 + 8 - previous_direction) & 7;
    right_step < next_step
}

#[inline]
pub(crate) fn suzuki_index(width: usize, height: usize, x: isize, y: isize) -> Option<usize> {
    (x >= 0 && y >= 0 && (x as usize) < width && (y as usize) < height)
        .then(|| y as usize * width + x as usize)
}

#[inline]
pub(crate) fn suzuki_label(labels: &[i32], width: usize, height: usize, x: isize, y: isize) -> i32 {
    suzuki_index(width, height, x, y).map_or(0, |index| labels[index])
}

#[inline(always)]
pub(crate) fn suzuki_low_u8(value: u8) -> u8 {
    value & SUZUKI_U8_LOW_MASK
}

#[inline]
pub(crate) fn suzuki_label_i16(
    labels: &[i16],
    width: usize,
    height: usize,
    x: isize,
    y: isize,
) -> i16 {
    suzuki_index(width, height, x, y).map_or(0, |index| labels[index])
}

#[inline]
fn push_contour_point<const CHAIN_APPROX_SIMPLE: bool>(points: &mut Vec<PointI>, point: PointI) {
    if CHAIN_APPROX_SIMPLE {
        push_chain_approx_simple_point(points, point);
    } else {
        points.push(point);
    }
}

#[inline(always)]
fn push_contour_point_with_known_direction<const CHAIN_APPROX_SIMPLE: bool>(
    points: &mut Vec<PointI>,
    point: PointI,
    incoming_direction: usize,
    emitted_direction: &mut usize,
) {
    if !CHAIN_APPROX_SIMPLE {
        points.push(point);
        return;
    }
    if points.len() >= 2
        && incoming_direction != SUZUKI_NO_DIRECTION
        && *emitted_direction == incoming_direction
    {
        let last_index = points.len() - 1;
        points[last_index] = point;
        return;
    }
    if !points.is_empty() {
        *emitted_direction = incoming_direction;
    }
    points.push(point);
}

#[inline]
fn push_chain_approx_simple_point(points: &mut Vec<PointI>, point: PointI) {
    if points.last().copied() == Some(point) {
        return;
    }
    if points.len() >= 2 {
        let previous = points[points.len() - 2];
        let current = points[points.len() - 1];
        if same_contour_direction(previous, current, point) {
            let last_index = points.len() - 1;
            points[last_index] = point;
            return;
        }
    }
    points.push(point);
}

#[inline]
fn same_contour_direction(a: PointI, b: PointI, c: PointI) -> bool {
    let abx = (b.x - a.x).signum();
    let aby = (b.y - a.y).signum();
    let bcx = (c.x - b.x).signum();
    let bcy = (c.y - b.y).signum();
    abx == bcx && aby == bcy
}

#[derive(Clone, Copy)]
pub(crate) struct MaskForegroundBounds {
    pub(crate) left: usize,
    pub(crate) top: usize,
    pub(crate) right: usize,
    pub(crate) bottom: usize,
}

pub(crate) fn mask_foreground_bounds(
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
) -> Option<MaskForegroundBounds> {
    let mut left = width;
    let mut top = height;
    let mut right = 0usize;
    let mut bottom = 0usize;
    for (y, row) in mask_rows.iter().take(height).enumerate() {
        let row = &row[..width];
        let Some(row_left) = first_nonzero_u8(row) else {
            continue;
        };
        let row_right = last_nonzero_u8(row).expect("row has a foreground pixel") + 1;
        left = left.min(row_left);
        right = right.max(row_right);
        top = top.min(y);
        bottom = y + 1;
    }
    (top < bottom).then_some(MaskForegroundBounds {
        left,
        top,
        right,
        bottom,
    })
}

pub(crate) fn mask_foreground_bounds_contiguous(
    rows_data: &[u8],
    stride: usize,
    width: usize,
    height: usize,
) -> Option<MaskForegroundBounds> {
    let mut left = width;
    let mut top = height;
    let mut right = 0usize;
    let mut bottom = 0usize;
    for y in 0..height {
        let row_start = y * stride;
        let row = &rows_data[row_start..row_start + width];
        let Some(row_left) = first_nonzero_u8(row) else {
            continue;
        };
        let row_right = last_nonzero_u8(row).expect("row has a foreground pixel") + 1;
        left = left.min(row_left);
        right = right.max(row_right);
        top = top.min(y);
        bottom = y + 1;
    }
    (top < bottom).then_some(MaskForegroundBounds {
        left,
        top,
        right,
        bottom,
    })
}

pub(crate) fn mask_all_nonzero(mask_rows: &[&[u8]], width: usize, height: usize) -> bool {
    mask_rows
        .iter()
        .take(height)
        .all(|row| !slice_has_zero_u8(&row[..width]))
}

#[inline]
pub(crate) fn row_all_zero(row: &[u8], width: usize) -> bool {
    row_all_zero_u8(row, width)
}

#[inline]
pub(crate) fn row_all_nonzero(row: &[u8], width: usize) -> bool {
    row_all_nonzero_u8(row, width)
}
