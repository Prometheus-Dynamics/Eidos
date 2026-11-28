use super::*;
use crate::types::{ContourRun, LinkRunHoleComponent};
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl ContourFinder {
    pub(crate) fn trace_link_runs_external_boundaries(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
    ) {
        self.link_runs.clear();
        self.link_previous_runs.clear();
        self.link_current_runs.clear();
        self.link_parent_labels.clear();
        self.link_parent_labels.push(0);
        let mut next_label = 1u32;

        for (y, row) in mask_rows.iter().copied().enumerate().take(height) {
            self.link_current_runs.clear();
            let mut x = 0usize;
            while x < width {
                #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
                if let Some(next) = crate::find_contours::rvv::skip_zero(row, x, width) {
                    x = next;
                }
                #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                if let Some(next) = crate::find_contours::neon::skip_zero(row, x, width) {
                    x = next;
                }
                while x < width && row[x] == 0 {
                    x += 1;
                }
                if x == width {
                    break;
                }

                let start_x = x;
                #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
                if let Some(next) = crate::find_contours::rvv::skip_nonzero(row, x, width) {
                    x = next;
                }
                #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                if let Some(next) = crate::find_contours::neon::skip_nonzero(row, x, width) {
                    x = next;
                }
                while x < width && row[x] != 0 {
                    x += 1;
                }
                let end_x = x - 1;
                let label = next_label;
                next_label = next_label.saturating_add(1);
                self.link_parent_labels.push(label);
                let run = ContourRun {
                    y: y as u32,
                    start_x: start_x as u32,
                    end_x: end_x as u32,
                    label,
                };
                for previous in self.link_previous_runs.iter().copied() {
                    if contour_runs_touch(self.config.connectivity, run, previous) {
                        union_link_run_labels(
                            &mut self.link_parent_labels,
                            run.label,
                            previous.label,
                        );
                    }
                }
                self.link_current_runs.push(run);
                self.link_runs.push(run);
            }
            core::mem::swap(&mut self.link_previous_runs, &mut self.link_current_runs);
        }

        self.link_final_labels.clear();
        self.link_final_labels.resize(next_label as usize, 0);
        self.link_label_to_contour.clear();
        self.link_label_to_contour.push(None);
        let mut next_final_label = 1u32;
        for run_index in 0..self.link_runs.len() {
            let run = self.link_runs[run_index];
            let root = find_link_run_label(&mut self.link_parent_labels, run.label) as usize;
            let final_label = if self.link_final_labels[root] == 0 {
                let label = next_final_label;
                next_final_label = next_final_label.saturating_add(1);
                self.link_final_labels[root] = label;
                self.link_label_to_contour.push(None);
                label
            } else {
                self.link_final_labels[root]
            };
            self.link_runs[run_index].label = final_label;
            let contour_index = match self
                .link_label_to_contour
                .get(final_label as usize)
                .and_then(|index| *index)
            {
                Some(index) => index,
                None => {
                    let mut points = self.point_buffers.pop().unwrap_or_default();
                    points.clear();
                    let index = self.contours.items.len();
                    self.contours.items.push(Contour { points });
                    self.hierarchy.push(ContourHierarchyEntry::default());
                    if self.link_label_to_contour.len() <= final_label as usize {
                        self.link_label_to_contour
                            .resize(final_label as usize + 1, None);
                    }
                    self.link_label_to_contour[final_label as usize] = Some(index);
                    index
                }
            };

            let contour = &mut self.contours.items[contour_index];
            push_scanline_run_boundary_points(
                &mut contour.points,
                self.config.roi_offset,
                mask_rows,
                width,
                height,
                run.start_x as usize,
                run.end_x as usize,
                run.y as usize,
            );
        }

        build_link_row_offsets(&self.link_runs, height, &mut self.link_row_offsets);
        if !self.config.external_only {
            self.trace_link_run_holes(mask_rows, width, height);
        }

        self.borders_followed = self.contours.items.len() as u64;
        self.border_pixels_visited = self
            .contours
            .items
            .iter()
            .map(|contour| contour.points.len() as u64)
            .sum();
    }

    pub(crate) fn link_runs_scratch_bytes(&self) -> usize {
        self.link_runs.capacity() * size_of::<ContourRun>()
            + self.link_previous_runs.capacity() * size_of::<ContourRun>()
            + self.link_current_runs.capacity() * size_of::<ContourRun>()
            + self.link_parent_labels.capacity() * size_of::<u32>()
            + self.link_final_labels.capacity() * size_of::<u32>()
            + self.link_label_to_contour.capacity() * size_of::<Option<usize>>()
            + self.link_background_runs.capacity() * size_of::<ContourRun>()
            + self.link_background_previous_runs.capacity() * size_of::<ContourRun>()
            + self.link_background_current_runs.capacity() * size_of::<ContourRun>()
            + self.link_background_parent_labels.capacity() * size_of::<u32>()
            + self.link_background_final_labels.capacity() * size_of::<u32>()
            + self.link_hole_components.capacity() * size_of::<LinkRunHoleComponent>()
            + self.link_label_to_hole_contour.capacity() * size_of::<Option<usize>>()
            + self.link_row_offsets.capacity() * size_of::<usize>()
            + self.hierarchy.capacity() * size_of::<ContourHierarchyEntry>()
    }

    fn trace_link_run_holes(&mut self, mask_rows: &[&[u8]], width: usize, height: usize) {
        self.link_background_runs.clear();
        self.link_background_previous_runs.clear();
        self.link_background_current_runs.clear();
        self.link_background_parent_labels.clear();
        self.link_background_parent_labels.push(0);
        let mut next_label = 1u32;

        for (y, row) in mask_rows.iter().copied().enumerate().take(height) {
            self.link_background_current_runs.clear();
            let mut x = 0usize;
            while x < width {
                #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
                if let Some(next) = crate::find_contours::rvv::skip_nonzero(row, x, width) {
                    x = next;
                }
                #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                if let Some(next) = crate::find_contours::neon::skip_nonzero(row, x, width) {
                    x = next;
                }
                while x < width && row[x] != 0 {
                    x += 1;
                }
                if x == width {
                    break;
                }

                let start_x = x;
                #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
                if let Some(next) = crate::find_contours::rvv::skip_zero(row, x, width) {
                    x = next;
                }
                #[cfg(all(feature = "neon", target_arch = "aarch64"))]
                if let Some(next) = crate::find_contours::neon::skip_zero(row, x, width) {
                    x = next;
                }
                while x < width && row[x] == 0 {
                    x += 1;
                }
                let end_x = x - 1;
                let label = next_label;
                next_label = next_label.saturating_add(1);
                self.link_background_parent_labels.push(label);
                let run = ContourRun {
                    y: y as u32,
                    start_x: start_x as u32,
                    end_x: end_x as u32,
                    label,
                };
                for previous in self.link_background_previous_runs.iter().copied() {
                    if contour_runs_touch(ContourConnectivity::Four, run, previous) {
                        union_link_run_labels(
                            &mut self.link_background_parent_labels,
                            run.label,
                            previous.label,
                        );
                    }
                }
                self.link_background_current_runs.push(run);
                self.link_background_runs.push(run);
            }
            core::mem::swap(
                &mut self.link_background_previous_runs,
                &mut self.link_background_current_runs,
            );
        }

        self.link_background_final_labels.clear();
        self.link_background_final_labels
            .resize(next_label as usize, 0);
        self.link_hole_components.clear();
        self.link_hole_components
            .push(LinkRunHoleComponent::default());
        let mut next_final_label = 1u32;
        for run_index in 0..self.link_background_runs.len() {
            let run = self.link_background_runs[run_index];
            let root =
                find_link_run_label(&mut self.link_background_parent_labels, run.label) as usize;
            let final_label = if self.link_background_final_labels[root] == 0 {
                let label = next_final_label;
                next_final_label = next_final_label.saturating_add(1);
                self.link_background_final_labels[root] = label;
                self.link_hole_components
                    .push(LinkRunHoleComponent::default());
                label
            } else {
                self.link_background_final_labels[root]
            };
            self.link_background_runs[run_index].label = final_label;
            let component = &mut self.link_hole_components[final_label as usize];
            let y = run.y as usize;
            let start_x = run.start_x as usize;
            let end_x = run.end_x as usize;
            component.touches_frame_border |=
                y == 0 || y + 1 == height || start_x == 0 || end_x + 1 == width;
            let parent_label = link_run_neighbor_parent_label(
                &self.link_runs,
                &self.link_row_offsets,
                width,
                height,
                start_x,
                end_x,
                y,
            );
            if parent_label != 0
                && (component.parent_label == 0 || parent_label < component.parent_label)
            {
                component.parent_label = parent_label;
            }
        }

        self.link_label_to_hole_contour.clear();
        self.link_label_to_hole_contour
            .resize(self.link_hole_components.len(), None);
        for label in 1..self.link_hole_components.len() {
            let component = self.link_hole_components[label];
            if component.touches_frame_border || component.parent_label == 0 {
                continue;
            }
            let Some(parent_index) = self
                .link_label_to_contour
                .get(component.parent_label as usize)
                .and_then(|index| *index)
            else {
                continue;
            };
            let mut points = self.point_buffers.pop().unwrap_or_default();
            points.clear();
            let contour_index = self.contours.items.len();
            self.contours.items.push(Contour { points });
            let next_sibling = self.hierarchy[parent_index].first_child;
            self.hierarchy.push(ContourHierarchyEntry {
                parent: Some(parent_index),
                first_child: None,
                next_sibling,
                is_hole: true,
            });
            self.hierarchy[parent_index].first_child = Some(contour_index);
            self.link_label_to_hole_contour[label] = Some(contour_index);
        }

        for run in self.link_background_runs.iter().copied() {
            let Some(contour_index) = self
                .link_label_to_hole_contour
                .get(run.label as usize)
                .and_then(|index| *index)
            else {
                continue;
            };
            push_link_run_hole_boundary_points(
                &mut self.contours.items[contour_index].points,
                self.config.roi_offset,
                &self.link_runs,
                &self.link_row_offsets,
                width,
                height,
                run,
            );
        }

        for contour_index in self.link_label_to_hole_contour.iter().flatten().copied() {
            sort_dedup_contour_points(&mut self.contours.items[contour_index].points);
        }
    }
}

fn build_link_row_offsets(runs: &[ContourRun], height: usize, row_offsets: &mut Vec<usize>) {
    row_offsets.clear();
    row_offsets.resize(height + 1, runs.len());
    let mut run_index = 0usize;
    for (y, row_offset) in row_offsets.iter_mut().enumerate().take(height) {
        *row_offset = run_index;
        while run_index < runs.len() && runs[run_index].y as usize == y {
            run_index += 1;
        }
    }
    row_offsets[height] = runs.len();
}

fn link_run_neighbor_parent_label(
    runs: &[ContourRun],
    row_offsets: &[usize],
    width: usize,
    height: usize,
    start_x: usize,
    end_x: usize,
    y: usize,
) -> u32 {
    let mut parent_label = 0u32;
    if start_x > 0 {
        parent_label = min_nonzero(
            parent_label,
            link_run_label_at(runs, row_offsets, start_x - 1, y),
        );
    }
    if end_x + 1 < width {
        parent_label = min_nonzero(
            parent_label,
            link_run_label_at(runs, row_offsets, end_x + 1, y),
        );
    }
    if y > 0 {
        parent_label = min_nonzero(
            parent_label,
            min_link_run_label_in_span(runs, row_offsets, start_x, end_x, y - 1),
        );
    }
    if y + 1 < height {
        parent_label = min_nonzero(
            parent_label,
            min_link_run_label_in_span(runs, row_offsets, start_x, end_x, y + 1),
        );
    }
    parent_label
}

fn link_run_label_at(runs: &[ContourRun], row_offsets: &[usize], x: usize, y: usize) -> u32 {
    if y + 1 >= row_offsets.len() {
        return 0;
    }
    runs[row_offsets[y]..row_offsets[y + 1]]
        .iter()
        .find(|run| (run.start_x as usize) <= x && x <= run.end_x as usize)
        .map_or(0, |run| run.label)
}

fn min_link_run_label_in_span(
    runs: &[ContourRun],
    row_offsets: &[usize],
    start_x: usize,
    end_x: usize,
    y: usize,
) -> u32 {
    if y + 1 >= row_offsets.len() {
        return 0;
    }
    let mut label = 0u32;
    for run in &runs[row_offsets[y]..row_offsets[y + 1]] {
        if run.end_x as usize >= start_x && run.start_x as usize <= end_x {
            label = min_nonzero(label, run.label);
        }
    }
    label
}

fn push_link_run_hole_boundary_points(
    points: &mut Vec<PointI>,
    roi_offset: PointI,
    runs: &[ContourRun],
    row_offsets: &[usize],
    width: usize,
    height: usize,
    background_run: ContourRun,
) {
    let y = background_run.y as usize;
    let start_x = background_run.start_x as usize;
    let end_x = background_run.end_x as usize;
    if start_x > 0 && link_run_label_at(runs, row_offsets, start_x - 1, y) != 0 {
        points.push(PointI {
            x: (start_x as i32 - 1).saturating_add(roi_offset.x),
            y: (y as i32).saturating_add(roi_offset.y),
        });
    }
    if end_x + 1 < width && link_run_label_at(runs, row_offsets, end_x + 1, y) != 0 {
        points.push(PointI {
            x: (end_x as i32 + 1).saturating_add(roi_offset.x),
            y: (y as i32).saturating_add(roi_offset.y),
        });
    }
    if y > 0 {
        push_link_run_span_points(points, roi_offset, runs, row_offsets, start_x, end_x, y - 1);
    }
    if y + 1 < height {
        push_link_run_span_points(points, roi_offset, runs, row_offsets, start_x, end_x, y + 1);
    }
}

fn push_link_run_span_points(
    points: &mut Vec<PointI>,
    roi_offset: PointI,
    runs: &[ContourRun],
    row_offsets: &[usize],
    start_x: usize,
    end_x: usize,
    y: usize,
) {
    if y + 1 >= row_offsets.len() {
        return;
    }
    for run in &runs[row_offsets[y]..row_offsets[y + 1]] {
        let left = start_x.max(run.start_x as usize);
        let right = end_x.min(run.end_x as usize);
        if left > right {
            continue;
        }
        for x in left..=right {
            points.push(PointI {
                x: (x as i32).saturating_add(roi_offset.x),
                y: (y as i32).saturating_add(roi_offset.y),
            });
        }
    }
}

fn sort_dedup_contour_points(points: &mut Vec<PointI>) {
    fn cmp_point_yx(a: &PointI, b: &PointI) -> core::cmp::Ordering {
        a.y.cmp(&b.y).then_with(|| a.x.cmp(&b.x))
    }
    points.sort_unstable_by(cmp_point_yx as fn(&PointI, &PointI) -> core::cmp::Ordering);
    points.dedup();
}

#[inline]
fn min_nonzero(lhs: u32, rhs: u32) -> u32 {
    if lhs == 0 {
        rhs
    } else if rhs == 0 {
        lhs
    } else {
        lhs.min(rhs)
    }
}

#[inline]
fn contour_runs_touch(
    connectivity: ContourConnectivity,
    current: ContourRun,
    previous: ContourRun,
) -> bool {
    if current.y != previous.y.saturating_add(1) {
        return false;
    }
    match connectivity {
        ContourConnectivity::Four => {
            current.start_x <= previous.end_x && previous.start_x <= current.end_x
        }
        ContourConnectivity::Eight => {
            current.start_x <= previous.end_x.saturating_add(1)
                && previous.start_x <= current.end_x.saturating_add(1)
        }
    }
}

#[inline]
fn find_link_run_label(parent_labels: &mut [u32], label: u32) -> u32 {
    let mut root = label;
    while parent_labels[root as usize] != root {
        root = parent_labels[root as usize];
    }
    let mut current = label;
    while parent_labels[current as usize] != current {
        let next = parent_labels[current as usize];
        parent_labels[current as usize] = root;
        current = next;
    }
    root
}

#[inline]
fn union_link_run_labels(parent_labels: &mut [u32], lhs: u32, rhs: u32) {
    let lhs_root = find_link_run_label(parent_labels, lhs);
    let rhs_root = find_link_run_label(parent_labels, rhs);
    if lhs_root == rhs_root {
        return;
    }
    let min_root = lhs_root.min(rhs_root);
    let max_root = lhs_root.max(rhs_root);
    parent_labels[max_root as usize] = min_root;
}
