use super::*;

impl ContourFinder {
    pub(crate) fn trace_raster_boundary_scan(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        pixels: usize,
    ) {
        self.boundary_marks.ensure_clear(pixels);
        self.queue.clear();
        for y in 0..height {
            for x in 0..width {
                let index = y * width + x;
                if self.boundary_marks.is_set(index)
                    || !is_boundary_at(mask_rows, width, height, x, y)
                {
                    continue;
                }
                let contour = self.trace_boundary_component(mask_rows, width, height, x, y);
                if !contour.points.is_empty() {
                    self.contours.items.push(contour);
                    self.hierarchy.push(ContourHierarchyEntry::default());
                }
            }
        }
    }

    pub(crate) fn trace_boundary_component(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
    ) -> Contour {
        let start = start_y * width + start_x;
        self.boundary_marks.set(start);
        self.queue.push(start as u32);
        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();
        while let Some(index) = self.queue.pop() {
            let index = index as usize;
            let x = index % width;
            let y = index / width;
            points.push(PointI {
                x: (x as i32).saturating_add(self.config.roi_offset.x),
                y: (y as i32).saturating_add(self.config.roi_offset.y),
            });
            self.enqueue_boundary_neighbors(mask_rows, width, height, x, y);
        }
        Contour { points }
    }

    pub(crate) fn enqueue_boundary_neighbors(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        x: usize,
        y: usize,
    ) {
        let x0 = x.saturating_sub(1);
        let x1 = (x + 1).min(width.saturating_sub(1));
        let y0 = y.saturating_sub(1);
        let y1 = (y + 1).min(height.saturating_sub(1));
        for yy in y0..=y1 {
            for xx in x0..=x1 {
                if xx == x && yy == y {
                    continue;
                }
                let index = yy * width + xx;
                if self.boundary_marks.is_set(index)
                    || !is_boundary_at(mask_rows, width, height, xx, yy)
                {
                    continue;
                }
                self.boundary_marks.set(index);
                self.queue.push(index as u32);
            }
        }
    }

    pub(crate) fn raster_boundary_scratch_bytes(&self) -> usize {
        self.boundary_marks.capacity_bytes()
            + self.background_marks.capacity_bytes()
            + self.queue.capacity() * size_of::<u32>()
            + self.hierarchy.capacity() * size_of::<ContourHierarchyEntry>()
    }
}
