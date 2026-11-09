use super::*;

impl ContourFinder {
    pub(crate) fn trace_connected_component_boundaries_u8(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
    ) -> bool {
        let Self {
            config,
            labels,
            queue,
            marked_boundary_indices,
            label_to_contour,
            point_buffers,
            contours,
            hierarchy,
            ..
        } = self;
        let LabelPlane::U8(labels) = labels else {
            return false;
        };
        let config = *config;
        let labels = labels.as_mut_slice();
        let mut next_label = 1u8;

        for y in 0..height {
            let row = mask_rows[y];
            let row_base = y * width;
            let mut x = 0usize;
            while x < width {
                let index = row_base + x;
                if row[x] == 0 || labels[index] != 0 {
                    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
                    if let Some(next) = crate::find_contours::rvv::skip_zero(row, x, width) {
                        x = next;
                    }
                    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                    if let Some(next) = crate::find_contours::neon::skip_zero(row, x, width) {
                        x = next;
                    }
                    while x < width && (row[x] == 0 || labels[row_base + x] != 0) {
                        x += 1;
                    }
                    continue;
                }
                if next_label == BACKGROUND_VISITED_LABEL_U8 as u8 {
                    return true;
                }

                let contour = trace_component_boundary_scanline_u8(
                    labels,
                    queue,
                    point_buffers,
                    config.roi_offset,
                    mask_rows,
                    width,
                    height,
                    x,
                    y,
                    next_label,
                );
                if !contour.points.is_empty() {
                    let contour_index = contours.items.len();
                    contours.items.push(contour);
                    hierarchy.push(ContourHierarchyEntry::default());
                    if label_to_contour.len() <= next_label as usize {
                        label_to_contour.resize(next_label as usize + 1, None);
                    }
                    label_to_contour[next_label as usize] = Some(contour_index);
                }
                next_label = next_label.saturating_add(1);
                x += 1;
            }
        }

        if !config.external_only {
            trace_hole_contours_u8(
                labels,
                queue,
                marked_boundary_indices,
                label_to_contour,
                point_buffers,
                contours,
                hierarchy,
                config.roi_offset,
                mask_rows,
                width,
                height,
            );
        }
        false
    }

    pub(crate) fn trace_component_boundary(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
        label: u32,
    ) -> EidosResult<Contour> {
        if self.config.connectivity == ContourConnectivity::Four {
            return Ok(self.trace_component_boundary_scanline(
                mask_rows, width, height, start_x, start_y, label,
            ));
        }
        self.queue.clear();
        let start = start_y * width + start_x;
        self.labels.set(start, label);
        self.queue.push(start as u32);

        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();
        let mut contour = Contour { points };
        while let Some(index) = self.queue.pop() {
            let index = index as usize;
            let x = index % width;
            let y = index / width;

            if is_boundary(mask_rows, width, height, x, y) {
                contour.points.push(PointI {
                    x: (x as i32).saturating_add(self.config.roi_offset.x),
                    y: (y as i32).saturating_add(self.config.roi_offset.y),
                });
            }

            self.enqueue_component_neighbors(mask_rows, width, height, x, y, label);
        }

        Ok(contour)
    }

    pub(crate) fn trace_component_boundary_scanline(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
        label: u32,
    ) -> Contour {
        self.queue.clear();
        self.queue.push((start_y * width + start_x) as u32);

        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();

        while let Some(seed) = self.queue.pop() {
            let seed = seed as usize;
            if self.labels.get(seed) != 0 {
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
                if row[next] == 0 || self.labels.get(row_base + next) != 0 {
                    break;
                }
                left = next;
            }
            let mut right = x;
            while right + 1 < width {
                let next = right + 1;
                if row[next] == 0 || self.labels.get(row_base + next) != 0 {
                    break;
                }
                right = next;
            }

            self.labels
                .fill_range(row_base + left, row_base + right + 1, label);

            push_scanline_run_boundary_points(
                &mut points,
                self.config.roi_offset,
                mask_rows,
                width,
                height,
                left,
                right,
                y,
            );

            if y > 0 {
                self.enqueue_scanline_neighbor_runs(mask_rows, width, y - 1, left, right);
            }
            if y + 1 < height {
                self.enqueue_scanline_neighbor_runs(mask_rows, width, y + 1, left, right);
            }
        }

        Contour { points }
    }

    pub(crate) fn enqueue_scanline_neighbor_runs(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        y: usize,
        left: usize,
        right: usize,
    ) {
        let row = mask_rows[y];
        let row_base = y * width;
        let mut x = left;
        while x <= right {
            let index = row_base + x;
            if row[x] == 0 || self.labels.get(index) != 0 {
                x += 1;
                continue;
            }
            self.queue.push(index as u32);
            x += 1;
            while x <= right && row[x] != 0 && self.labels.get(row_base + x) == 0 {
                x += 1;
            }
        }
    }

    pub(crate) fn try_enqueue(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        x: usize,
        y: usize,
        label: u32,
    ) {
        let index = y * width + x;
        if self.labels.get(index) != 0 {
            return;
        }
        if mask_rows[y][x] == 0 {
            return;
        }
        self.labels.set(index, label);
        self.queue.push(index as u32);
    }

    pub(crate) fn enqueue_component_neighbors(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        x: usize,
        y: usize,
        label: u32,
    ) {
        if x > 0 {
            self.try_enqueue(mask_rows, width, x - 1, y, label);
        }
        if x + 1 < width {
            self.try_enqueue(mask_rows, width, x + 1, y, label);
        }
        if y > 0 {
            self.try_enqueue(mask_rows, width, x, y - 1, label);
        }
        if y + 1 < height {
            self.try_enqueue(mask_rows, width, x, y + 1, label);
        }
        if self.config.connectivity == ContourConnectivity::Eight {
            if x > 0 && y > 0 {
                self.try_enqueue(mask_rows, width, x - 1, y - 1, label);
            }
            if x + 1 < width && y > 0 {
                self.try_enqueue(mask_rows, width, x + 1, y - 1, label);
            }
            if x > 0 && y + 1 < height {
                self.try_enqueue(mask_rows, width, x - 1, y + 1, label);
            }
            if x + 1 < width && y + 1 < height {
                self.try_enqueue(mask_rows, width, x + 1, y + 1, label);
            }
        }
    }

    pub(crate) fn mark_labeled_neighbors(
        &mut self,
        width: usize,
        height: usize,
        x: usize,
        y: usize,
        parent: &mut Option<usize>,
        parent_label: &mut u32,
    ) {
        if x > 0 {
            self.mark_labeled_neighbor(width, x - 1, y, parent, parent_label);
        }
        if x + 1 < width {
            self.mark_labeled_neighbor(width, x + 1, y, parent, parent_label);
        }
        if y > 0 {
            self.mark_labeled_neighbor(width, x, y - 1, parent, parent_label);
        }
        if y + 1 < height {
            self.mark_labeled_neighbor(width, x, y + 1, parent, parent_label);
        }
        if self.config.connectivity == ContourConnectivity::Eight {
            if x > 0 && y > 0 {
                self.mark_labeled_neighbor(width, x - 1, y - 1, parent, parent_label);
            }
            if x + 1 < width && y > 0 {
                self.mark_labeled_neighbor(width, x + 1, y - 1, parent, parent_label);
            }
            if x > 0 && y + 1 < height {
                self.mark_labeled_neighbor(width, x - 1, y + 1, parent, parent_label);
            }
            if x + 1 < width && y + 1 < height {
                self.mark_labeled_neighbor(width, x + 1, y + 1, parent, parent_label);
            }
        }
    }

    pub(crate) fn mark_labeled_scanline_run_neighbors(
        &mut self,
        width: usize,
        height: usize,
        left: usize,
        right: usize,
        y: usize,
        parent: &mut Option<usize>,
        parent_label: &mut u32,
    ) {
        if left > 0 {
            self.mark_labeled_neighbor(width, left - 1, y, parent, parent_label);
        }
        if right + 1 < width {
            self.mark_labeled_neighbor(width, right + 1, y, parent, parent_label);
        }
        if y > 0 {
            for x in left..=right {
                self.mark_labeled_neighbor(width, x, y - 1, parent, parent_label);
            }
        }
        if y + 1 < height {
            for x in left..=right {
                self.mark_labeled_neighbor(width, x, y + 1, parent, parent_label);
            }
        }
    }

    pub(crate) fn mark_labeled_neighbor(
        &mut self,
        width: usize,
        x: usize,
        y: usize,
        parent: &mut Option<usize>,
        parent_label: &mut u32,
    ) {
        let index = y * width + x;
        let label = self.labels.get(index);
        if label == 0 || label == self.background_visited_label() {
            return;
        }
        self.marked_boundary_indices.push(index as u32);
        if parent.is_none() || label < *parent_label {
            *parent_label = label;
            *parent = self
                .label_to_contour
                .get(label as usize)
                .and_then(|contour| *contour);
        }
    }
}
