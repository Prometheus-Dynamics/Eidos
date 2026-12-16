pub(crate) use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;
pub(crate) fn next_moore_border_point(
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
    current: BorderPoint,
    previous: BorderPoint,
) -> Option<(BorderPoint, BorderPoint)> {
    let previous_dir = moore_direction_index(BorderPoint {
        x: previous.x - current.x,
        y: previous.y - current.y,
    })
    .unwrap_or(0);
    let mut last_checked = previous;
    for step in 1..=8 {
        let direction = MOORE_DIRECTIONS[(previous_dir + step) & 7];
        let candidate = BorderPoint {
            x: current.x + direction.x,
            y: current.y + direction.y,
        };
        if is_foreground_point(mask_rows, width, height, candidate) {
            return Some((candidate, last_checked));
        }
        last_checked = candidate;
    }
    None
}

#[inline]
pub(crate) fn moore_direction_index(direction: BorderPoint) -> Option<usize> {
    MOORE_DIRECTIONS
        .iter()
        .position(|candidate| *candidate == direction)
}

#[inline]
pub(crate) fn is_foreground_point(
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
    point: BorderPoint,
) -> bool {
    point.x >= 0
        && point.y >= 0
        && (point.x as usize) < width
        && (point.y as usize) < height
        && mask_rows[point.y as usize][point.x as usize] != 0
}

#[inline]
pub(crate) fn is_boundary_interior(mask_rows: &[&[u8]], x: usize, y: usize) -> bool {
    let row = mask_rows[y];
    row[x] != 0
        && (row[x - 1] == 0
            || row[x + 1] == 0
            || mask_rows[y - 1][x] == 0
            || mask_rows[y + 1][x] == 0)
}

#[inline]
pub(crate) fn is_boundary(
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> bool {
    mask_rows[y][x] != 0
        && (x == 0
            || y == 0
            || x + 1 == width
            || y + 1 == height
            || mask_rows[y][x - 1] == 0
            || mask_rows[y][x + 1] == 0
            || mask_rows[y - 1][x] == 0
            || mask_rows[y + 1][x] == 0)
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn trace_component_boundary_scanline_u8(
    labels: &mut [u8],
    queue: &mut Vec<u32>,
    point_buffers: &mut Vec<Vec<PointI>>,
    roi_offset: PointI,
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
    start_x: usize,
    start_y: usize,
    label: u8,
) -> Contour {
    queue.clear();
    queue.push((start_y * width + start_x) as u32);

    let mut points = point_buffers.pop().unwrap_or_default();
    points.clear();

    while let Some(seed) = queue.pop() {
        let seed = seed as usize;
        if labels[seed] != 0 {
            continue;
        }
        let y = seed / width;
        let x = seed - y * width;
        if mask_rows[y][x] == 0 {
            continue;
        }

        let row = mask_rows[y];
        let row_base = y * width;
        let mut left = x;
        while left > 0 {
            let next = left - 1;
            if row[next] == 0 || labels[row_base + next] != 0 {
                break;
            }
            left = next;
        }
        let mut right = x;
        while right + 1 < width {
            let next = right + 1;
            if row[next] == 0 || labels[row_base + next] != 0 {
                break;
            }
            right = next;
        }

        labels[row_base + left..row_base + right + 1].fill(label);

        push_scanline_run_boundary_points(
            &mut points,
            roi_offset,
            mask_rows,
            width,
            height,
            left,
            right,
            y,
        );

        if y > 0 {
            enqueue_scanline_neighbor_runs_u8(labels, queue, mask_rows, width, y - 1, left, right);
        }
        if y + 1 < height {
            enqueue_scanline_neighbor_runs_u8(labels, queue, mask_rows, width, y + 1, left, right);
        }
    }

    Contour { points }
}

pub(crate) fn enqueue_scanline_neighbor_runs_u8(
    labels: &[u8],
    queue: &mut Vec<u32>,
    mask_rows: &[&[u8]],
    width: usize,
    y: usize,
    left: usize,
    right: usize,
) {
    if left > right {
        return;
    }
    let row_base = y * width;
    // The span in the mask and label rows, sliced once to one length, so
    // the scan below reads both unchecked.
    let label_row = &labels[row_base..row_base + width][left..=right];
    let row = &mask_rows[y][left..][..label_row.len()];
    let unlabelled = |i: usize| row[i] != 0 && label_row[i] == 0;
    let mut i = 0;
    while i < row.len() {
        if !unlabelled(i) {
            i += 1;
            continue;
        }
        queue.push((row_base + left + i) as u32);
        i += 1;
        while i < row.len() && unlabelled(i) {
            i += 1;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn trace_hole_contours_u8(
    labels: &mut [u8],
    queue: &mut Vec<u32>,
    marked_boundary_indices: &mut Vec<u32>,
    label_to_contour: &[Option<usize>],
    point_buffers: &mut Vec<Vec<PointI>>,
    contours: &mut Contours,
    hierarchy: &mut Vec<ContourHierarchyEntry>,
    roi_offset: PointI,
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
) {
    for y in 0..height {
        let row = mask_rows[y];
        let row_base = y * width;
        let mut x = 0usize;
        while x < width {
            let index = row_base + x;
            if labels[index] == BACKGROUND_VISITED_LABEL_U8 as u8 || row[x] != 0 {
                while x < width
                    && (row[x] != 0 || labels[row_base + x] == BACKGROUND_VISITED_LABEL_U8 as u8)
                {
                    x += 1;
                }
                continue;
            }
            if let Some((parent, contour)) = trace_background_component_scanline_u8(
                labels,
                queue,
                marked_boundary_indices,
                label_to_contour,
                point_buffers,
                roi_offset,
                mask_rows,
                width,
                height,
                x,
                y,
            ) {
                let contour_index = contours.items.len();
                contours.items.push(contour);
                let next_sibling = hierarchy[parent].first_child;
                hierarchy.push(ContourHierarchyEntry {
                    parent: Some(parent),
                    first_child: None,
                    next_sibling,
                    is_hole: true,
                });
                hierarchy[parent].first_child = Some(contour_index);
            }
            x += 1;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn trace_background_component_scanline_u8(
    labels: &mut [u8],
    queue: &mut Vec<u32>,
    marked_boundary_indices: &mut Vec<u32>,
    label_to_contour: &[Option<usize>],
    point_buffers: &mut Vec<Vec<PointI>>,
    roi_offset: PointI,
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
    start_x: usize,
    start_y: usize,
) -> Option<(usize, Contour)> {
    queue.clear();
    marked_boundary_indices.clear();

    if let Some(hole) = trace_isolated_background_pixel_hole_u8(
        labels,
        label_to_contour,
        point_buffers,
        roi_offset,
        mask_rows,
        width,
        height,
        start_x,
        start_y,
    ) {
        return Some(hole);
    }

    queue.push((start_y * width + start_x) as u32);

    let mut touches_frame_border = false;
    let mut parent = None;
    let mut parent_label = 0u8;

    while let Some(seed) = queue.pop() {
        let seed = seed as usize;
        if labels[seed] != 0 {
            continue;
        }
        let y = seed / width;
        let x = seed - y * width;
        if mask_rows[y][x] != 0 {
            continue;
        }

        let row = mask_rows[y];
        let row_base = y * width;
        let mut left = x;
        while left > 0 {
            let next = left - 1;
            if row[next] != 0 || labels[row_base + next] != 0 {
                break;
            }
            left = next;
        }
        let mut right = x;
        while right + 1 < width {
            let next = right + 1;
            if row[next] != 0 || labels[row_base + next] != 0 {
                break;
            }
            right = next;
        }

        labels[row_base + left..row_base + right + 1].fill(BACKGROUND_VISITED_LABEL_U8 as u8);

        let was_border_background = touches_frame_border;
        touches_frame_border |= y == 0 || y + 1 == height || left == 0 || right + 1 == width;
        if touches_frame_border {
            if !was_border_background {
                marked_boundary_indices.clear();
                parent = None;
                parent_label = 0;
            }
        } else {
            mark_labeled_scanline_run_neighbors_u8(
                labels,
                label_to_contour,
                marked_boundary_indices,
                width,
                height,
                left,
                right,
                y,
                &mut parent,
                &mut parent_label,
            );
        }

        if y > 0 {
            enqueue_background_scanline_neighbor_runs_u8(
                labels,
                queue,
                mask_rows,
                width,
                y - 1,
                left,
                right,
            );
        }
        if y + 1 < height {
            enqueue_background_scanline_neighbor_runs_u8(
                labels,
                queue,
                mask_rows,
                width,
                y + 1,
                left,
                right,
            );
        }
    }

    if touches_frame_border {
        marked_boundary_indices.clear();
        return None;
    }
    let parent = parent?;

    let mut points = point_buffers.pop().unwrap_or_default();
    points.clear();
    sort_dedup_boundary_indices(marked_boundary_indices);
    for index in marked_boundary_indices.drain(..) {
        let index = index as usize;
        let x = index % width;
        let y = index / width;
        points.push(PointI {
            x: (x as i32).saturating_add(roi_offset.x),
            y: (y as i32).saturating_add(roi_offset.y),
        });
    }
    Some((parent, Contour { points }))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn trace_isolated_background_pixel_hole_u8(
    labels: &mut [u8],
    label_to_contour: &[Option<usize>],
    point_buffers: &mut Vec<Vec<PointI>>,
    roi_offset: PointI,
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
    x: usize,
    y: usize,
) -> Option<(usize, Contour)> {
    if x == 0 || y == 0 || x + 1 == width || y + 1 == height {
        return None;
    }

    let row = mask_rows[y];
    if row[x - 1] == 0 || row[x + 1] == 0 || mask_rows[y - 1][x] == 0 || mask_rows[y + 1][x] == 0 {
        return None;
    }

    let index = y * width + x;
    let left_index = index - 1;
    let right_index = index + 1;
    let top_index = index - width;
    let bottom_index = index + width;
    let left_label = labels[left_index];
    let right_label = labels[right_index];
    let top_label = labels[top_index];
    let bottom_label = labels[bottom_index];
    let background_label = BACKGROUND_VISITED_LABEL_U8 as u8;
    if left_label == 0
        || right_label == 0
        || top_label == 0
        || bottom_label == 0
        || left_label == background_label
        || right_label == background_label
        || top_label == background_label
        || bottom_label == background_label
    {
        return None;
    }

    let parent_label = left_label.min(right_label).min(top_label).min(bottom_label);
    let parent = label_to_contour
        .get(parent_label as usize)
        .and_then(|contour| *contour)?;

    labels[index] = background_label;
    let mut points = point_buffers.pop().unwrap_or_default();
    points.clear();
    points.push(PointI {
        x: (x as i32).saturating_add(roi_offset.x),
        y: ((y - 1) as i32).saturating_add(roi_offset.y),
    });
    points.push(PointI {
        x: ((x - 1) as i32).saturating_add(roi_offset.x),
        y: (y as i32).saturating_add(roi_offset.y),
    });
    points.push(PointI {
        x: ((x + 1) as i32).saturating_add(roi_offset.x),
        y: (y as i32).saturating_add(roi_offset.y),
    });
    points.push(PointI {
        x: (x as i32).saturating_add(roi_offset.x),
        y: ((y + 1) as i32).saturating_add(roi_offset.y),
    });
    Some((parent, Contour { points }))
}

pub(crate) fn enqueue_background_scanline_neighbor_runs_u8(
    labels: &[u8],
    queue: &mut Vec<u32>,
    mask_rows: &[&[u8]],
    width: usize,
    y: usize,
    left: usize,
    right: usize,
) {
    let row = mask_rows[y];
    let row_base = y * width;
    let label_row = &labels[row_base..row_base + width];
    let mut x = left;
    while x <= right {
        let index = row_base + x;
        if row[x] != 0 || label_row[x] != 0 {
            x += 1;
            continue;
        }
        queue.push(index as u32);
        x += 1;
        while x <= right && row[x] == 0 && label_row[x] == 0 {
            x += 1;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn mark_labeled_scanline_run_neighbors_u8(
    labels: &[u8],
    label_to_contour: &[Option<usize>],
    marked_boundary_indices: &mut Vec<u32>,
    width: usize,
    height: usize,
    left: usize,
    right: usize,
    y: usize,
    parent: &mut Option<usize>,
    parent_label: &mut u8,
) {
    if left > 0 {
        let index = y * width + left - 1;
        mark_labeled_neighbor_index_u8(
            labels,
            label_to_contour,
            marked_boundary_indices,
            index,
            parent,
            parent_label,
        );
    }
    if right + 1 < width {
        let index = y * width + right + 1;
        mark_labeled_neighbor_index_u8(
            labels,
            label_to_contour,
            marked_boundary_indices,
            index,
            parent,
            parent_label,
        );
    }
    if y > 0 {
        mark_labeled_neighbor_row_u8(
            labels,
            label_to_contour,
            marked_boundary_indices,
            (y - 1) * width,
            left,
            right,
            parent,
            parent_label,
        );
    }
    if y + 1 < height {
        mark_labeled_neighbor_row_u8(
            labels,
            label_to_contour,
            marked_boundary_indices,
            (y + 1) * width,
            left,
            right,
            parent,
            parent_label,
        );
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn mark_labeled_neighbor_row_u8(
    labels: &[u8],
    label_to_contour: &[Option<usize>],
    marked_boundary_indices: &mut Vec<u32>,
    row_base: usize,
    left: usize,
    right: usize,
    parent: &mut Option<usize>,
    parent_label: &mut u8,
) {
    let label_row = &labels[row_base + left..row_base + right + 1];
    for (offset, &label) in label_row.iter().enumerate() {
        let x = left + offset;
        if label == 0 || label == BACKGROUND_VISITED_LABEL_U8 as u8 {
            continue;
        }
        let index = row_base + x;
        marked_boundary_indices.push(index as u32);
        if parent.is_none() || label < *parent_label {
            *parent_label = label;
            *parent = label_to_contour
                .get(label as usize)
                .and_then(|contour| *contour);
        }
    }
}

pub(crate) fn mark_labeled_neighbor_index_u8(
    labels: &[u8],
    label_to_contour: &[Option<usize>],
    marked_boundary_indices: &mut Vec<u32>,
    index: usize,
    parent: &mut Option<usize>,
    parent_label: &mut u8,
) {
    let label = labels[index];
    if label == 0 || label == BACKGROUND_VISITED_LABEL_U8 as u8 {
        return;
    }
    marked_boundary_indices.push(index as u32);
    if parent.is_none() || label < *parent_label {
        *parent_label = label;
        *parent = label_to_contour
            .get(label as usize)
            .and_then(|contour| *contour);
    }
}

pub(crate) fn sort_dedup_boundary_indices(indices: &mut Vec<u32>) {
    let len = indices.len();
    if len <= 1 {
        return;
    }
    if len > 32 {
        indices.sort_unstable();
        indices.dedup();
        return;
    }

    for i in 1..len {
        let value = indices[i];
        let mut j = i;
        while j > 0 && indices[j - 1] > value {
            indices[j] = indices[j - 1];
            j -= 1;
        }
        indices[j] = value;
    }

    let mut write = 1usize;
    for read in 1..len {
        if indices[read] != indices[write - 1] {
            indices[write] = indices[read];
            write += 1;
        }
    }
    indices.truncate(write);
}
