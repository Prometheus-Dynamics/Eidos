pub(crate) use super::*;
use eidos_frame::{
    first_nonzero_u8, last_nonzero_u8, row_all_nonzero_u8, row_all_zero_u8, slice_has_zero_u8,
};

struct TraceMeasurement {
    min_x: i32,
    min_y: i32,
    max_x: i32,
    max_y: i32,
    point_count: usize,
}

impl TraceMeasurement {
    fn new() -> Self {
        Self {
            min_x: i32::MAX,
            min_y: i32::MAX,
            max_x: i32::MIN,
            max_y: i32::MIN,
            point_count: 0,
        }
    }

    #[inline(always)]
    fn push(&mut self, x: i32, y: i32) {
        self.min_x = self.min_x.min(x);
        self.min_y = self.min_y.min(y);
        self.max_x = self.max_x.max(x);
        self.max_y = self.max_y.max(y);
        self.point_count = self.point_count.saturating_add(1);
    }

    fn finish(self) -> ContourMeasurement {
        if self.point_count == 0 {
            return ContourMeasurement {
                bounds: RectI {
                    x: 0,
                    y: 0,
                    width: 0,
                    height: 0,
                },
                point_count: 0,
            };
        }
        ContourMeasurement {
            bounds: RectI {
                x: self.min_x,
                y: self.min_y,
                width: (self.max_x - self.min_x + 1) as u32,
                height: (self.max_y - self.min_y + 1) as u32,
            },
            point_count: self.point_count,
        }
    }
}

#[inline]
fn translate_contour_points(points: &mut [PointI], roi_offset: PointI) {
    if roi_offset.x == 0 && roi_offset.y == 0 {
        return;
    }
    for point in points {
        point.x = point.x.saturating_add(roi_offset.x);
        point.y = point.y.saturating_add(roi_offset.y);
    }
}

pub(crate) fn trace_suzuki_abe_border_u8<const CHAIN_APPROX_SIMPLE: bool>(
    labels: &mut [u8],
    point_buffers: &mut Vec<Vec<PointI>>,
    roi_offset: PointI,
    padded_width: usize,
    start_x: usize,
    start_y: usize,
    neighbor_x: usize,
    neighbor_y: usize,
    nbd: u8,
) -> Contour {
    let mut points = point_buffers.pop().unwrap_or_default();
    points.clear();
    let point_offset_x = roi_offset.x.saturating_sub(1);
    let point_offset_y = roi_offset.y.saturating_sub(1);

    let start_index = start_y * padded_width + start_x;
    let direction_offsets = suzuki_u8_direction_offsets(padded_width);
    let start_direction = suzuki_direction_index_unchecked(
        start_x as isize,
        start_y as isize,
        neighbor_x as isize,
        neighbor_y as isize,
    );
    let Some((first_index, first_direction)) = suzuki_nonzero_clockwise_u8_linear(
        labels,
        start_index,
        start_direction,
        &direction_offsets,
    ) else {
        labels[start_index] = nbd | SUZUKI_U8_RIGHT_FLAG;
        push_contour_point::<CHAIN_APPROX_SIMPLE>(
            &mut points,
            PointI {
                x: (start_x as i32).saturating_add(point_offset_x),
                y: (start_y as i32).saturating_add(point_offset_y),
            },
        );
        return Contour { points };
    };

    let mut previous_direction = first_direction;
    let mut current_index = start_index;
    let mut current_x = start_x;
    let mut current_y = start_y;
    #[cfg(debug_assertions)]
    let max_steps = labels.len().saturating_mul(8).max(1);
    #[cfg(debug_assertions)]
    let mut steps = 0usize;
    let mut incoming_direction = SUZUKI_NO_DIRECTION;
    let mut emitted_direction = SUZUKI_NO_DIRECTION;

    loop {
        let Some((next_index, next_direction)) = suzuki_nonzero_counter_clockwise_u8_linear(
            labels,
            current_index,
            previous_direction,
            &direction_offsets,
        ) else {
            break;
        };

        push_contour_point_with_known_direction::<CHAIN_APPROX_SIMPLE>(
            &mut points,
            PointI {
                x: (current_x as i32).saturating_add(point_offset_x),
                y: (current_y as i32).saturating_add(point_offset_y),
            },
            incoming_direction,
            &mut emitted_direction,
        );

        if suzuki_low_u8(labels[current_index + 1]) == 0 {
            labels[current_index] = nbd | SUZUKI_U8_RIGHT_FLAG;
        } else if labels[current_index] == 1 {
            labels[current_index] = nbd;
        }

        if next_index == start_index && current_index == first_index {
            break;
        }

        current_index = next_index;
        let direction = SUZUKI_DIRECTIONS[next_direction];
        current_x = (current_x as isize + direction.x) as usize;
        current_y = (current_y as isize + direction.y) as usize;
        previous_direction = (next_direction + 4) & 7;
        incoming_direction = next_direction;
        #[cfg(debug_assertions)]
        {
            steps += 1;
            if steps > max_steps {
                break;
            }
        }
    }

    Contour { points }
}

pub(crate) fn trace_suzuki_abe_border_u8_discard(
    labels: &mut [u8],
    padded_width: usize,
    start_x: usize,
    start_y: usize,
    neighbor_x: usize,
    neighbor_y: usize,
    nbd: u8,
) -> ContourMeasurement {
    let start_index = start_y * padded_width + start_x;
    let direction_offsets = suzuki_u8_direction_offsets(padded_width);
    let start_direction = suzuki_direction_index_unchecked(
        start_x as isize,
        start_y as isize,
        neighbor_x as isize,
        neighbor_y as isize,
    );
    let Some((first_index, first_direction)) = suzuki_nonzero_clockwise_u8_linear(
        labels,
        start_index,
        start_direction,
        &direction_offsets,
    ) else {
        labels[start_index] = nbd | SUZUKI_U8_RIGHT_FLAG;
        let mut measurement = TraceMeasurement::new();
        measurement.push(start_x as i32 - 1, start_y as i32 - 1);
        return measurement.finish();
    };

    let mut previous_direction = first_direction;
    let mut current_index = start_index;
    let mut current_x = start_x;
    let mut current_y = start_y;
    #[cfg(debug_assertions)]
    let max_steps = labels.len().saturating_mul(8).max(1);
    #[cfg(debug_assertions)]
    let mut steps = 0usize;
    let mut measurement = TraceMeasurement::new();

    loop {
        let Some((next_index, next_direction)) = suzuki_nonzero_counter_clockwise_u8_linear(
            labels,
            current_index,
            previous_direction,
            &direction_offsets,
        ) else {
            break;
        };

        measurement.push(current_x as i32 - 1, current_y as i32 - 1);

        if suzuki_low_u8(labels[current_index + 1]) == 0 {
            labels[current_index] = nbd | SUZUKI_U8_RIGHT_FLAG;
        } else if labels[current_index] == 1 {
            labels[current_index] = nbd;
        }

        if next_index == start_index && current_index == first_index {
            break;
        }

        current_index = next_index;
        let direction = SUZUKI_DIRECTIONS[next_direction];
        current_x = (current_x as isize + direction.x) as usize;
        current_y = (current_y as isize + direction.y) as usize;
        previous_direction = (next_direction + 4) & 7;
        #[cfg(debug_assertions)]
        {
            steps += 1;
            if steps > max_steps {
                break;
            }
        }
    }

    measurement.finish()
}

pub(crate) fn trace_suzuki_abe_border_u8_mark_only(
    labels: &mut [u8],
    padded_width: usize,
    start_x: usize,
    start_y: usize,
    neighbor_x: usize,
    neighbor_y: usize,
    nbd: u8,
) -> usize {
    let start_index = start_y * padded_width + start_x;
    let direction_offsets = suzuki_u8_direction_offsets(padded_width);
    let start_direction = suzuki_direction_index_unchecked(
        start_x as isize,
        start_y as isize,
        neighbor_x as isize,
        neighbor_y as isize,
    );
    let Some((first_index, first_direction)) = suzuki_nonzero_clockwise_u8_linear(
        labels,
        start_index,
        start_direction,
        &direction_offsets,
    ) else {
        labels[start_index] = nbd | SUZUKI_U8_RIGHT_FLAG;
        return 1;
    };

    let mut previous_direction = first_direction;
    let mut current_index = start_index;
    #[cfg(debug_assertions)]
    let max_steps = labels.len().saturating_mul(8).max(1);
    #[cfg(debug_assertions)]
    let mut steps = 0usize;
    let mut point_count = 0usize;

    loop {
        let Some((next_index, next_direction)) = suzuki_nonzero_counter_clockwise_u8_linear(
            labels,
            current_index,
            previous_direction,
            &direction_offsets,
        ) else {
            break;
        };

        point_count += 1;

        if suzuki_low_u8(labels[current_index + 1]) == 0 {
            labels[current_index] = nbd | SUZUKI_U8_RIGHT_FLAG;
        } else if labels[current_index] == 1 {
            labels[current_index] = nbd;
        }

        if next_index == start_index && current_index == first_index {
            break;
        }

        current_index = next_index;
        previous_direction = (next_direction + 4) & 7;
        #[cfg(debug_assertions)]
        {
            steps += 1;
            if steps > max_steps {
                break;
            }
        }
    }

    point_count
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn trace_suzuki_abe_border<const CHAIN_APPROX_SIMPLE: bool>(
    labels: &mut [i32],
    point_buffers: &mut Vec<Vec<PointI>>,
    roi_offset: PointI,
    width: usize,
    height: usize,
    start_x: isize,
    start_y: isize,
    neighbor_x: isize,
    neighbor_y: isize,
    nbd: i32,
) -> Contour {
    let mut points = point_buffers.pop().unwrap_or_default();
    points.clear();

    let Some(first) = suzuki_nonzero_clockwise(
        labels, width, height, start_x, start_y, neighbor_x, neighbor_y, 0,
    ) else {
        if let Some(index) = suzuki_index(width, height, start_x, start_y) {
            labels[index] = -nbd;
            push_contour_point::<CHAIN_APPROX_SIMPLE>(
                &mut points,
                PointI {
                    x: start_x as i32,
                    y: start_y as i32,
                },
            );
        }
        translate_contour_points(&mut points, roi_offset);
        return Contour { points };
    };

    let mut previous = first;
    let mut current = BorderPoint {
        x: start_x,
        y: start_y,
    };
    #[cfg(debug_assertions)]
    let max_steps = width.saturating_mul(height).saturating_mul(8).max(1);
    #[cfg(debug_assertions)]
    let mut steps = 0usize;

    loop {
        let Some(next) = suzuki_nonzero_counter_clockwise(
            labels, width, height, current.x, current.y, previous.x, previous.y, 1,
        ) else {
            break;
        };

        push_contour_point::<CHAIN_APPROX_SIMPLE>(
            &mut points,
            PointI {
                x: current.x as i32,
                y: current.y as i32,
            },
        );

        if let Some(index) = suzuki_index(width, height, current.x, current.y) {
            if suzuki_label(labels, width, height, current.x + 1, current.y) == 0 {
                labels[index] = -nbd;
            } else if labels[index] == 1 {
                labels[index] = nbd;
            }
        }

        if next.x == start_x && next.y == start_y && current == first {
            break;
        }

        previous = current;
        current = next;
        #[cfg(debug_assertions)]
        {
            steps += 1;
            if steps > max_steps {
                break;
            }
        }
    }

    translate_contour_points(&mut points, roi_offset);
    Contour { points }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn trace_suzuki_abe_border_discard(
    labels: &mut [i32],
    width: usize,
    height: usize,
    start_x: isize,
    start_y: isize,
    neighbor_x: isize,
    neighbor_y: isize,
    nbd: i32,
) -> ContourMeasurement {
    let Some(first) = suzuki_nonzero_clockwise(
        labels, width, height, start_x, start_y, neighbor_x, neighbor_y, 0,
    ) else {
        if let Some(index) = suzuki_index(width, height, start_x, start_y) {
            labels[index] = -nbd;
            let mut measurement = TraceMeasurement::new();
            measurement.push(start_x as i32, start_y as i32);
            return measurement.finish();
        }
        return TraceMeasurement::new().finish();
    };

    let mut previous = first;
    let mut current = BorderPoint {
        x: start_x,
        y: start_y,
    };
    #[cfg(debug_assertions)]
    let max_steps = width.saturating_mul(height).saturating_mul(8).max(1);
    #[cfg(debug_assertions)]
    let mut steps = 0usize;
    let mut measurement = TraceMeasurement::new();

    loop {
        let Some(next) = suzuki_nonzero_counter_clockwise(
            labels, width, height, current.x, current.y, previous.x, previous.y, 1,
        ) else {
            break;
        };

        measurement.push(current.x as i32, current.y as i32);

        if let Some(index) = suzuki_index(width, height, current.x, current.y) {
            if suzuki_label(labels, width, height, current.x + 1, current.y) == 0 {
                labels[index] = -nbd;
            } else if labels[index] == 1 {
                labels[index] = nbd;
            }
        }

        if next.x == start_x && next.y == start_y && current == first {
            break;
        }

        previous = current;
        current = next;
        #[cfg(debug_assertions)]
        {
            steps += 1;
            if steps > max_steps {
                break;
            }
        }
    }

    measurement.finish()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn trace_suzuki_abe_border_i16<const CHAIN_APPROX_SIMPLE: bool>(
    labels: &mut [i16],
    point_buffers: &mut Vec<Vec<PointI>>,
    roi_offset: PointI,
    width: usize,
    height: usize,
    start_x: isize,
    start_y: isize,
    neighbor_x: isize,
    neighbor_y: isize,
    nbd: i16,
) -> Contour {
    let mut points = point_buffers.pop().unwrap_or_default();
    points.clear();

    let start_index = start_y as usize * width + start_x as usize;
    let direction_offsets = suzuki_i16_direction_offsets(width);
    let Some(first) = suzuki_first_clockwise_i16(
        labels,
        width,
        height,
        start_x,
        start_y,
        start_index,
        neighbor_x,
        neighbor_y,
        &direction_offsets,
    ) else {
        if let Some(index) = suzuki_index(width, height, start_x, start_y) {
            labels[index] = -nbd;
            push_contour_point::<CHAIN_APPROX_SIMPLE>(
                &mut points,
                PointI {
                    x: start_x as i32,
                    y: start_y as i32,
                },
            );
        }
        translate_contour_points(&mut points, roi_offset);
        return Contour { points };
    };

    let mut previous = first;
    let mut current = BorderPoint {
        x: start_x,
        y: start_y,
    };
    let mut current_index = start_index;
    #[cfg(debug_assertions)]
    let max_steps = width.saturating_mul(height).saturating_mul(8).max(1);
    #[cfg(debug_assertions)]
    let mut steps = 0usize;

    loop {
        let Some((next, next_index)) = suzuki_next_counter_clockwise_i16(
            labels,
            width,
            height,
            current,
            current_index,
            previous,
            &direction_offsets,
        ) else {
            break;
        };

        push_contour_point::<CHAIN_APPROX_SIMPLE>(
            &mut points,
            PointI {
                x: current.x as i32,
                y: current.y as i32,
            },
        );

        if current.x as usize + 1 >= width || labels[current_index + 1] == 0 {
            labels[current_index] = -nbd;
        } else if labels[current_index] == 1 {
            labels[current_index] = nbd;
        }

        if next.x == start_x && next.y == start_y && current == first {
            break;
        }

        previous = current;
        current = next;
        current_index = next_index;
        #[cfg(debug_assertions)]
        {
            steps += 1;
            if steps > max_steps {
                break;
            }
        }
    }

    translate_contour_points(&mut points, roi_offset);
    Contour { points }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn trace_suzuki_abe_border_i16_discard(
    labels: &mut [i16],
    width: usize,
    height: usize,
    start_x: isize,
    start_y: isize,
    neighbor_x: isize,
    neighbor_y: isize,
    nbd: i16,
) -> ContourMeasurement {
    let start_index = start_y as usize * width + start_x as usize;
    let direction_offsets = suzuki_i16_direction_offsets(width);
    let Some(first) = suzuki_first_clockwise_i16(
        labels,
        width,
        height,
        start_x,
        start_y,
        start_index,
        neighbor_x,
        neighbor_y,
        &direction_offsets,
    ) else {
        if let Some(index) = suzuki_index(width, height, start_x, start_y) {
            labels[index] = -nbd;
            let mut measurement = TraceMeasurement::new();
            measurement.push(start_x as i32, start_y as i32);
            return measurement.finish();
        }
        return TraceMeasurement::new().finish();
    };

    let mut previous = first;
    let mut current = BorderPoint {
        x: start_x,
        y: start_y,
    };
    let mut current_index = start_index;
    #[cfg(debug_assertions)]
    let max_steps = width.saturating_mul(height).saturating_mul(8).max(1);
    #[cfg(debug_assertions)]
    let mut steps = 0usize;
    let mut measurement = TraceMeasurement::new();

    loop {
        let Some((next, next_index)) = suzuki_next_counter_clockwise_i16(
            labels,
            width,
            height,
            current,
            current_index,
            previous,
            &direction_offsets,
        ) else {
            break;
        };

        measurement.push(current.x as i32, current.y as i32);

        if current.x as usize + 1 >= width || labels[current_index + 1] == 0 {
            labels[current_index] = -nbd;
        } else if labels[current_index] == 1 {
            labels[current_index] = nbd;
        }

        if next.x == start_x && next.y == start_y && current == first {
            break;
        }

        previous = current;
        current = next;
        current_index = next_index;
        #[cfg(debug_assertions)]
        {
            steps += 1;
            if steps > max_steps {
                break;
            }
        }
    }

    measurement.finish()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn trace_suzuki_abe_border_i16_mark_only(
    labels: &mut [i16],
    width: usize,
    height: usize,
    start_x: isize,
    start_y: isize,
    neighbor_x: isize,
    neighbor_y: isize,
    nbd: i16,
) -> usize {
    let start_index = start_y as usize * width + start_x as usize;
    let direction_offsets = suzuki_i16_direction_offsets(width);
    let Some(first) = suzuki_first_clockwise_i16(
        labels,
        width,
        height,
        start_x,
        start_y,
        start_index,
        neighbor_x,
        neighbor_y,
        &direction_offsets,
    ) else {
        if let Some(index) = suzuki_index(width, height, start_x, start_y) {
            labels[index] = -nbd;
            return 1;
        }
        return 0;
    };

    let mut previous = first;
    let mut current = BorderPoint {
        x: start_x,
        y: start_y,
    };
    let mut current_index = start_index;
    #[cfg(debug_assertions)]
    let max_steps = width.saturating_mul(height).saturating_mul(8).max(1);
    #[cfg(debug_assertions)]
    let mut steps = 0usize;
    let mut point_count = 0usize;

    loop {
        let Some((next, next_index)) = suzuki_next_counter_clockwise_i16(
            labels,
            width,
            height,
            current,
            current_index,
            previous,
            &direction_offsets,
        ) else {
            break;
        };

        point_count += 1;

        if current.x as usize + 1 >= width || labels[current_index + 1] == 0 {
            labels[current_index] = -nbd;
        } else if labels[current_index] == 1 {
            labels[current_index] = nbd;
        }

        if next.x == start_x && next.y == start_y && current == first {
            break;
        }

        previous = current;
        current = next;
        current_index = next_index;
        #[cfg(debug_assertions)]
        {
            steps += 1;
            if steps > max_steps {
                break;
            }
        }
    }

    point_count
}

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
    if points.len() >= 2 {
        if incoming_direction != SUZUKI_NO_DIRECTION && *emitted_direction == incoming_direction {
            let last_index = points.len() - 1;
            points[last_index] = point;
            return;
        }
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

pub(crate) fn mask_likely_fits_suzuki_u8_budget(
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
) -> bool {
    let sample_rows = height.min(8);
    let mut transitions = 0usize;
    for row in mask_rows.iter().take(sample_rows) {
        let mut previous = false;
        for &value in &row[..width] {
            let current = value != 0;
            if current != previous {
                transitions += 1;
                if transitions >= SUZUKI_U8_MAX_LABEL as usize {
                    return false;
                }
                previous = current;
            }
        }
        if previous {
            transitions += 1;
            if transitions >= SUZUKI_U8_MAX_LABEL as usize {
                return false;
            }
        }
    }
    true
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

pub(crate) fn mask_all_nonzero_contiguous(
    rows_data: &[u8],
    stride: usize,
    width: usize,
    height: usize,
) -> bool {
    (0..height).all(|y| {
        let row_start = y * stride;
        !slice_has_zero_u8(&rows_data[row_start..row_start + width])
    })
}

#[inline]
pub(crate) fn row_all_zero(row: &[u8], width: usize) -> bool {
    row_all_zero_u8(row, width)
}

#[inline]
pub(crate) fn row_all_nonzero(row: &[u8], width: usize) -> bool {
    row_all_nonzero_u8(row, width)
}
