use super::*;
use eidos_core::CvBackendKind;
#[allow(unused_imports)]
use eidos_core::prelude::*;

mod rows;

impl ContourFinder {
    /// Traces every 4-connected boundary component in raster order. The
    /// boundary test of each row runs up front on the vector lanes, so the
    /// scan visits only flagged pixels, eight flags per word; the traces
    /// themselves are sequential. Returns the lanes' backend.
    pub(crate) fn trace_raster_boundary_scan(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        pixels: usize,
    ) -> CvBackendKind {
        self.boundary_marks.ensure_clear(pixels);
        self.queue.clear();
        let mut backend = CvBackendKind::ScalarSpecialized;
        let mut flags = vec![0u8; width.next_multiple_of(8)];
        for y in 0..height {
            let any;
            (any, backend) = rows::boundary_flags(mask_rows, width, height, y, &mut flags);
            if !any {
                continue;
            }
            for (word_index, word) in flags.chunks_exact(8).enumerate() {
                let mut bits = u64::from_le_bytes(word.try_into().expect("eight flags"));
                while bits != 0 {
                    let x = word_index * 8 + bits.trailing_zeros() as usize / 8;
                    bits &= !(0xFF << (bits.trailing_zeros() / 8 * 8));
                    let index = y * width + x;
                    if self.boundary_marks.is_set(index) {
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
        backend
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
