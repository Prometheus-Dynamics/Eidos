use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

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

/// `EXAMINED_RIGHT` picks how a border pixel is marked as having background
/// on its right: true follows Suzuki-Abe (only when the neighbour search
/// examined that zero pixel), which the hole hierarchy needs; false marks
/// every pixel whose right neighbour is zero, the rule external-only traces
/// and `trace_run_outer_contours` share.
pub(crate) fn trace_suzuki_abe_border_u8<
    const CHAIN_APPROX_SIMPLE: bool,
    const EXAMINED_RIGHT: bool,
>(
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
    // Padded coordinates: one less is the mask's, then the offset saturates
    // as on the 16- and 32-bit routes.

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
                x: (start_x as i32 - 1).saturating_add(roi_offset.x),
                y: (start_y as i32 - 1).saturating_add(roi_offset.y),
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

    while let Some((next_index, next_direction)) = suzuki_nonzero_counter_clockwise_u8_linear(
        labels,
        current_index,
        previous_direction,
        &direction_offsets,
    ) {
        push_contour_point_with_known_direction::<CHAIN_APPROX_SIMPLE>(
            &mut points,
            PointI {
                x: (current_x as i32 - 1).saturating_add(roi_offset.x),
                y: (current_y as i32 - 1).saturating_add(roi_offset.y),
            },
            incoming_direction,
            &mut emitted_direction,
        );

        let right_seen = if EXAMINED_RIGHT {
            suzuki_right_zero_examined(previous_direction, next_direction)
        } else {
            suzuki_low_u8(labels[current_index + 1]) == 0
        };
        if right_seen {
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

    while let Some((next_index, next_direction)) = suzuki_nonzero_counter_clockwise_u8_linear(
        labels,
        current_index,
        previous_direction,
        &direction_offsets,
    ) {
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

/// `EXAMINED_RIGHT` picks how a border pixel is marked as having background
/// on its right: true follows Suzuki-Abe (only when the neighbour search
/// examined that zero pixel), which the hole hierarchy needs; false marks
/// every pixel whose right neighbour is zero, the rule external-only traces
/// and `trace_run_outer_contours` share.
#[allow(clippy::too_many_arguments)]
pub(crate) fn trace_suzuki_abe_border<
    const CHAIN_APPROX_SIMPLE: bool,
    const EXAMINED_RIGHT: bool,
>(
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

    while let Some(next) = suzuki_nonzero_counter_clockwise(
        labels, width, height, current.x, current.y, previous.x, previous.y, 1,
    ) {
        push_contour_point::<CHAIN_APPROX_SIMPLE>(
            &mut points,
            PointI {
                x: current.x as i32,
                y: current.y as i32,
            },
        );

        if let Some(index) = suzuki_index(width, height, current.x, current.y) {
            let right_seen = if EXAMINED_RIGHT {
                suzuki_right_zero_examined(
                    suzuki_direction_index_unchecked(current.x, current.y, previous.x, previous.y),
                    suzuki_direction_index_unchecked(current.x, current.y, next.x, next.y),
                )
            } else {
                suzuki_label(labels, width, height, current.x + 1, current.y) == 0
            };
            if right_seen {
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

    while let Some(next) = suzuki_nonzero_counter_clockwise(
        labels, width, height, current.x, current.y, previous.x, previous.y, 1,
    ) {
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

/// `EXAMINED_RIGHT` picks how a border pixel is marked as having background
/// on its right: true follows Suzuki-Abe (only when the neighbour search
/// examined that zero pixel), which the hole hierarchy needs; false marks
/// every pixel whose right neighbour is zero, the rule external-only traces
/// and `trace_run_outer_contours` share.
#[allow(clippy::too_many_arguments)]
pub(crate) fn trace_suzuki_abe_border_i16<
    const CHAIN_APPROX_SIMPLE: bool,
    const EXAMINED_RIGHT: bool,
>(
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

    while let Some((next, next_index)) = suzuki_next_counter_clockwise_i16(
        labels,
        width,
        height,
        current,
        current_index,
        previous,
        &direction_offsets,
    ) {
        push_contour_point::<CHAIN_APPROX_SIMPLE>(
            &mut points,
            PointI {
                x: current.x as i32,
                y: current.y as i32,
            },
        );

        let right_seen = if EXAMINED_RIGHT {
            suzuki_right_zero_examined(
                suzuki_direction_index_unchecked(current.x, current.y, previous.x, previous.y),
                suzuki_direction_index_unchecked(current.x, current.y, next.x, next.y),
            )
        } else {
            current.x as usize + 1 >= width || labels[current_index + 1] == 0
        };
        if right_seen {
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

    while let Some((next, next_index)) = suzuki_next_counter_clockwise_i16(
        labels,
        width,
        height,
        current,
        current_index,
        previous,
        &direction_offsets,
    ) {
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
