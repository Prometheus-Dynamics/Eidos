use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl ContourFinder {
    pub(crate) fn trace_moore_external_border(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
    ) -> Contour {
        if self.config.approximation == ContourApproximationMode::ChainApproxSimple {
            return self.trace_moore_external_border_impl::<true>(
                mask_rows, width, height, start_x, start_y,
            );
        }
        self.trace_moore_external_border_impl::<false>(mask_rows, width, height, start_x, start_y)
    }

    fn trace_moore_external_border_impl<const CHAIN_APPROX_SIMPLE: bool>(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
    ) -> Contour {
        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();

        let start = BorderPoint {
            x: start_x as isize,
            y: start_y as isize,
        };
        let mut current = start;
        let mut previous = BorderPoint {
            x: start.x - 1,
            y: start.y,
        };
        let mut second = None;
        let mut steps = 0usize;
        let max_steps = width.saturating_mul(height).saturating_mul(8).max(1);

        loop {
            let current_index = current.y as usize * width + current.x as usize;
            if !self.boundary_marks.is_set(current_index) {
                self.boundary_marks.set(current_index);
                let point = PointI {
                    x: (current.x as i32).saturating_add(self.config.roi_offset.x),
                    y: (current.y as i32).saturating_add(self.config.roi_offset.y),
                };
                push_contour_point::<CHAIN_APPROX_SIMPLE>(&mut points, point);
            }

            let Some((next, next_previous)) =
                next_moore_border_point(mask_rows, width, height, current, previous)
            else {
                break;
            };
            if second.is_none() {
                second = Some(next);
            } else if current == start && Some(next) == second {
                break;
            }
            previous = next_previous;
            current = next;
            steps = steps.saturating_add(1);
            if steps > max_steps {
                break;
            }
        }

        Contour { points }
    }

    pub(crate) fn trace_external_component_boundaries(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        pixels: usize,
    ) {
        self.boundary_marks.ensure_clear(pixels);
        self.queue.clear();
        for y in 0..height {
            let row = mask_rows[y];
            let row_base = y * width;
            let mut x = 0usize;
            while x < width {
                let index = y * width + x;
                if mask_rows[y][x] == 0 || self.boundary_marks.is_set(index) {
                    #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
                    if let Some(next) = crate::find_contours::rvv::skip_zero(row, x, width) {
                        x = next;
                    }
                    #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                    if let Some(next) = crate::find_contours::neon::skip_zero(row, x, width) {
                        x = next;
                    }
                    while x < width && (row[x] == 0 || self.boundary_marks.is_set(row_base + x)) {
                        x += 1;
                    }
                    continue;
                }
                let contour =
                    self.trace_external_component_boundary(mask_rows, width, height, x, y);
                if !contour.points.is_empty() {
                    self.contours.items.push(contour);
                    self.hierarchy.push(ContourHierarchyEntry::default());
                }
                x += 1;
            }
        }
    }

    pub(crate) fn trace_external_component_boundary(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
    ) -> Contour {
        if self.config.connectivity == ContourConnectivity::Four {
            return self.trace_external_component_boundary_scanline(
                mask_rows, width, height, start_x, start_y,
            );
        }
        let start = start_y * width + start_x;
        self.boundary_marks.set(start);
        self.queue.push(start as u32);

        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();
        while let Some(index) = self.queue.pop() {
            let index = index as usize;
            let x = index % width;
            let y = index / width;

            if is_boundary(mask_rows, width, height, x, y) {
                points.push(PointI {
                    x: (x as i32).saturating_add(self.config.roi_offset.x),
                    y: (y as i32).saturating_add(self.config.roi_offset.y),
                });
            }

            self.enqueue_external_component_neighbors(mask_rows, width, height, x, y);
        }

        Contour { points }
    }

    pub(crate) fn trace_external_component_boundary_scanline(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
    ) -> Contour {
        self.queue.push((start_y * width + start_x) as u32);

        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();

        while let Some(seed) = self.queue.pop() {
            let seed = seed as usize;
            if self.boundary_marks.is_set(seed) {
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
                if row[next] == 0 || self.boundary_marks.is_set(row_base + next) {
                    break;
                }
                left = next;
            }
            let mut right = x;
            while right + 1 < width {
                let next = right + 1;
                if row[next] == 0 || self.boundary_marks.is_set(row_base + next) {
                    break;
                }
                right = next;
            }

            self.boundary_marks
                .set_range(row_base + left, row_base + right + 1);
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
                self.enqueue_external_scanline_neighbor_runs(mask_rows, width, y - 1, left, right);
            }
            if y + 1 < height {
                self.enqueue_external_scanline_neighbor_runs(mask_rows, width, y + 1, left, right);
            }
        }

        Contour { points }
    }

    pub(crate) fn enqueue_external_scanline_neighbor_runs(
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
            if row[x] == 0 || self.boundary_marks.is_set(index) {
                x += 1;
                continue;
            }
            self.queue.push(index as u32);
            x += 1;
            while x <= right && row[x] != 0 && !self.boundary_marks.is_set(row_base + x) {
                x += 1;
            }
        }
    }

    pub(crate) fn enqueue_external_component_neighbors(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        x: usize,
        y: usize,
    ) {
        self.try_enqueue_external(mask_rows, width, x.wrapping_sub(1), y, x > 0);
        self.try_enqueue_external(mask_rows, width, x + 1, y, x + 1 < width);
        self.try_enqueue_external(mask_rows, width, x, y.wrapping_sub(1), y > 0);
        self.try_enqueue_external(mask_rows, width, x, y + 1, y + 1 < height);
        if self.config.connectivity == ContourConnectivity::Eight {
            self.try_enqueue_external(
                mask_rows,
                width,
                x.wrapping_sub(1),
                y.wrapping_sub(1),
                x > 0 && y > 0,
            );
            self.try_enqueue_external(
                mask_rows,
                width,
                x + 1,
                y.wrapping_sub(1),
                x + 1 < width && y > 0,
            );
            self.try_enqueue_external(
                mask_rows,
                width,
                x.wrapping_sub(1),
                y + 1,
                x > 0 && y + 1 < height,
            );
            self.try_enqueue_external(
                mask_rows,
                width,
                x + 1,
                y + 1,
                x + 1 < width && y + 1 < height,
            );
        }
    }

    pub(crate) fn try_enqueue_external(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        x: usize,
        y: usize,
        in_bounds: bool,
    ) {
        if !in_bounds {
            return;
        }
        let index = y * width + x;
        if self.boundary_marks.is_set(index) || mask_rows[y][x] == 0 {
            return;
        }
        self.boundary_marks.set(index);
        self.queue.push(index as u32);
    }

    pub(crate) fn external_component_scratch_bytes(&self) -> usize {
        self.boundary_marks.capacity_bytes()
            + self.queue.capacity() * size_of::<u32>()
            + self.hierarchy.capacity() * size_of::<ContourHierarchyEntry>()
    }
}

#[inline]
pub(crate) fn push_contour_point<const CHAIN_APPROX_SIMPLE: bool>(
    points: &mut Vec<PointI>,
    point: PointI,
) {
    if CHAIN_APPROX_SIMPLE {
        push_chain_approx_simple_point(points, point);
    } else {
        points.push(point);
    }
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
