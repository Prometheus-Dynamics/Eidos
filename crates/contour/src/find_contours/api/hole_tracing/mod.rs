use super::*;

impl ContourFinder {
    pub(crate) fn trace_hole_contours(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
    ) -> EidosResult<()> {
        let background_visited_label = self.background_visited_label();
        for y in 0..height {
            let row = mask_rows[y];
            let row_base = y * width;
            let mut x = 0usize;
            while x < width {
                let index = y * width + x;
                if self.labels.get(index) == background_visited_label || mask_rows[y][x] != 0 {
                    while x < width
                        && (row[x] != 0
                            || self.labels.get(row_base + x) == background_visited_label)
                    {
                        x += 1;
                    }
                    continue;
                }
                if let Some((parent, contour)) =
                    self.trace_background_component(mask_rows, width, height, x, y)?
                {
                    let contour_index = self.contours.items.len();
                    self.contours.items.push(contour);
                    let next_sibling = self.hierarchy[parent].first_child;
                    self.hierarchy.push(ContourHierarchyEntry {
                        parent: Some(parent),
                        first_child: None,
                        next_sibling,
                        is_hole: true,
                    });
                    self.hierarchy[parent].first_child = Some(contour_index);
                }
                x += 1;
            }
        }
        Ok(())
    }

    pub(crate) fn trace_background_component(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
    ) -> EidosResult<Option<(usize, Contour)>> {
        if self.config.connectivity == ContourConnectivity::Four {
            return Ok(self
                .trace_background_component_scanline(mask_rows, width, height, start_x, start_y));
        }
        self.queue.clear();
        self.marked_boundary_indices.clear();
        let start = start_y * width + start_x;
        let background_visited_label = self.background_visited_label();
        self.labels.set(start, background_visited_label);
        self.queue.push(start as u32);
        let mut touches_frame_border = false;
        let mut parent = None;
        let mut parent_label = 0u32;

        while let Some(index) = self.queue.pop() {
            let index = index as usize;
            let x = index % width;
            let y = index / width;
            let was_border_background = touches_frame_border;
            touches_frame_border |= x == 0 || y == 0 || x + 1 == width || y + 1 == height;

            self.visit_background_neighbor(mask_rows, width, x.wrapping_sub(1), y, x > 0);
            self.visit_background_neighbor(mask_rows, width, x + 1, y, x + 1 < width);
            self.visit_background_neighbor(mask_rows, width, x, y.wrapping_sub(1), y > 0);
            self.visit_background_neighbor(mask_rows, width, x, y + 1, y + 1 < height);

            if touches_frame_border {
                if !was_border_background {
                    self.clear_marked_boundary();
                    parent = None;
                    parent_label = 0;
                }
                continue;
            }
            self.mark_labeled_neighbors(width, height, x, y, &mut parent, &mut parent_label);
        }

        if touches_frame_border {
            self.clear_marked_boundary();
            return Ok(None);
        }
        let Some(parent) = parent else {
            self.clear_marked_boundary();
            return Ok(None);
        };

        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();
        self.dedup_marked_boundary_indices();
        for index in self.marked_boundary_indices.drain(..) {
            let index = index as usize;
            let x = index % width;
            let y = index / width;
            points.push(PointI {
                x: (x as i32).saturating_add(self.config.roi_offset.x),
                y: (y as i32).saturating_add(self.config.roi_offset.y),
            });
        }
        Ok(Some((parent, Contour { points })))
    }

    pub(crate) fn trace_background_component_scanline(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
    ) -> Option<(usize, Contour)> {
        self.queue.clear();
        self.marked_boundary_indices.clear();
        self.queue.push((start_y * width + start_x) as u32);

        let background_visited_label = self.background_visited_label();
        let mut touches_frame_border = false;
        let mut parent = None;
        let mut parent_label = 0u32;

        while let Some(seed) = self.queue.pop() {
            let seed = seed as usize;
            if self.labels.get(seed) != 0 {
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
                if row[next] != 0 || self.labels.get(row_base + next) != 0 {
                    break;
                }
                left = next;
            }
            let mut right = x;
            while right + 1 < width {
                let next = right + 1;
                if row[next] != 0 || self.labels.get(row_base + next) != 0 {
                    break;
                }
                right = next;
            }

            self.labels.fill_range(
                row_base + left,
                row_base + right + 1,
                background_visited_label,
            );

            let was_border_background = touches_frame_border;
            touches_frame_border |= y == 0 || y + 1 == height || left == 0 || right + 1 == width;
            if touches_frame_border {
                if !was_border_background {
                    self.clear_marked_boundary();
                    parent = None;
                    parent_label = 0;
                }
            } else {
                self.mark_labeled_scanline_run_neighbors(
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
                self.enqueue_background_scanline_neighbor_runs(
                    mask_rows,
                    width,
                    y - 1,
                    left,
                    right,
                );
            }
            if y + 1 < height {
                self.enqueue_background_scanline_neighbor_runs(
                    mask_rows,
                    width,
                    y + 1,
                    left,
                    right,
                );
            }
        }

        if touches_frame_border {
            self.clear_marked_boundary();
            return None;
        }
        let parent = parent?;

        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();
        self.dedup_marked_boundary_indices();
        for index in self.marked_boundary_indices.drain(..) {
            let index = index as usize;
            let x = index % width;
            let y = index / width;
            points.push(PointI {
                x: (x as i32).saturating_add(self.config.roi_offset.x),
                y: (y as i32).saturating_add(self.config.roi_offset.y),
            });
        }
        Some((parent, Contour { points }))
    }

    pub(crate) fn enqueue_background_scanline_neighbor_runs(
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
            if row[x] != 0 || self.labels.get(index) != 0 {
                x += 1;
                continue;
            }
            self.queue.push(index as u32);
            x += 1;
            while x <= right && row[x] == 0 && self.labels.get(row_base + x) == 0 {
                x += 1;
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn visit_background_neighbor(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        nx: usize,
        ny: usize,
        in_bounds: bool,
    ) {
        if !in_bounds {
            return;
        }
        let index = ny * width + nx;
        if self.labels.get(index) != 0 || mask_rows[ny][nx] != 0 {
            return;
        }
        self.labels.set(index, self.background_visited_label());
        self.queue.push(index as u32);
    }

    pub(crate) fn clear_marked_boundary(&mut self) {
        self.marked_boundary_indices.clear();
    }

    pub(crate) fn dedup_marked_boundary_indices(&mut self) {
        sort_dedup_boundary_indices(&mut self.marked_boundary_indices);
    }
}
