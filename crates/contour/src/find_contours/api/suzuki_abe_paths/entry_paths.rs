use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl ContourFinder {
    #[inline]
    pub(crate) fn record_suzuki_border_trace(&mut self, pixels_visited: usize) {
        if !self.metrics.level().records_summary() {
            return;
        }
        self.borders_followed = self.borders_followed.saturating_add(1);
        self.border_pixels_visited = self
            .border_pixels_visited
            .saturating_add(pixels_visited as u64);
    }

    pub(crate) fn trace_suzuki_abe_external_borders(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        pixels: usize,
    ) {
        if mask_all_nonzero(mask_rows, width, height) {
            self.trace_all_foreground_frame_contour(width, height);
            return;
        }
        self.boundary_marks.ensure_clear(pixels);
        let stage = self.metrics.level().records_detailed().then(Instant::now);
        self.mark_frame_connected_background(mask_rows, width, height, pixels);
        if let Some(stage) = stage {
            self.metrics.record_stage_timing(
                CONTOUR_STAGE_EXTERNAL_BACKGROUND_TOTAL,
                stage.elapsed().as_nanos(),
            );
        }
        let stage = self.metrics.level().records_detailed().then(Instant::now);
        for y in 0..height {
            let row = mask_rows[y];
            let row_base = y * width;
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
                if x >= width {
                    break;
                }
                let index = row_base + x;
                if !self.boundary_marks.is_set(index)
                    && self.is_suzuki_abe_external_start(row_base, row, x)
                {
                    let contour = self.trace_moore_external_border(mask_rows, width, height, x, y);
                    if !contour.points.is_empty() {
                        self.record_suzuki_border_trace(contour.points.len());
                        self.push_contour(contour);
                        self.hierarchy.push(ContourHierarchyEntry::default());
                    }
                }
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
            }
        }
        if let Some(stage) = stage {
            self.metrics
                .record_stage_timing(CONTOUR_STAGE_RASTER_FOLLOW, stage.elapsed().as_nanos());
        }
    }

    pub(crate) fn trace_suzuki_abe_ccomp_borders(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        pixels: usize,
    ) {
        self.suzuki_selected_label_width_bits = 0;
        self.suzuki_selected_label_bytes = 0;
        if mask_all_nonzero(mask_rows, width, height) {
            self.release_suzuki_abe_ccomp_label_scratch();
            self.trace_all_foreground_frame_contour(width, height);
            return;
        }
        let Some(bounds) = mask_foreground_bounds(mask_rows, width, height) else {
            self.release_suzuki_abe_ccomp_label_scratch();
            return;
        };
        if bounds.left != 0 || bounds.top != 0 || bounds.right != width || bounds.bottom != height {
            let cropped_width = bounds.right - bounds.left;
            let cropped_height = bounds.bottom - bounds.top;
            let mut cropped_rows = self.cropped_row_slices.take();
            for row in mask_rows.iter().take(bounds.bottom).skip(bounds.top) {
                cropped_rows.push(&row[bounds.left..bounds.right]);
            }
            let previous_offset = self.config.roi_offset;
            self.config.roi_offset = PointI {
                x: previous_offset.x.saturating_add(bounds.left as i32),
                y: previous_offset.y.saturating_add(bounds.top as i32),
            };
            self.trace_suzuki_abe_ccomp_borders_roi(
                &cropped_rows,
                cropped_width,
                cropped_height,
                cropped_width * cropped_height,
            );
            self.cropped_row_slices.restore(cropped_rows);
            self.config.roi_offset = previous_offset;
            return;
        }

        self.trace_suzuki_abe_ccomp_borders_roi(mask_rows, width, height, pixels);
    }

    pub(crate) fn trace_suzuki_abe_ccomp_borders_contiguous(
        &mut self,
        rows_data: &[u8],
        stride: usize,
        width: usize,
        height: usize,
        pixels: usize,
    ) {
        self.suzuki_selected_label_width_bits = 0;
        self.suzuki_selected_label_bytes = 0;
        let Some(bounds) = mask_foreground_bounds_contiguous(rows_data, stride, width, height)
        else {
            self.release_suzuki_abe_ccomp_label_scratch();
            return;
        };
        if bounds.left != 0 || bounds.top != 0 || bounds.right != width || bounds.bottom != height {
            let cropped_width = bounds.right - bounds.left;
            let cropped_height = bounds.bottom - bounds.top;
            let previous_offset = self.config.roi_offset;
            self.config.roi_offset = PointI {
                x: previous_offset.x.saturating_add(bounds.left as i32),
                y: previous_offset.y.saturating_add(bounds.top as i32),
            };
            let data_offset = bounds.top * stride + bounds.left;
            self.trace_suzuki_abe_ccomp_borders_contiguous_roi(
                &rows_data[data_offset..],
                stride,
                cropped_width,
                cropped_height,
                cropped_width * cropped_height,
            );
            self.config.roi_offset = previous_offset;
            return;
        }

        self.trace_suzuki_abe_ccomp_borders_contiguous_roi(
            rows_data, stride, width, height, pixels,
        );
    }

    pub(crate) fn trace_suzuki_abe_ccomp_borders_roi(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        pixels: usize,
    ) {
        if !self.trace_suzuki_abe_ccomp_borders_u8(mask_rows, width, height) {
            self.record_suzuki_ccomp_label_storage(8);
            return;
        }
        self.suzuki_labels_u8 = Vec::new();
        self.suzuki_u8_row_states = Vec::new();
        if !self.trace_suzuki_abe_ccomp_borders_i16(mask_rows, width, height, pixels) {
            self.record_suzuki_ccomp_label_storage(16);
            return;
        }
        self.suzuki_labels_i16 = Vec::new();
        let stage = self.metrics.level().records_detailed().then(Instant::now);
        self.suzuki_labels.resize(pixels, 0);
        self.record_suzuki_ccomp_label_storage(32);
        for (y, row) in mask_rows.iter().copied().enumerate().take(height) {
            let row_base = y * width;
            for (x, &value) in row.iter().enumerate().take(width) {
                self.suzuki_labels[row_base + x] = i32::from(value != 0);
            }
        }

        if !self.config.external_only {
            self.suzuki_nbd_to_contour.clear();
            self.suzuki_border_parent_nbd.clear();
            self.suzuki_border_is_hole.clear();
            self.suzuki_nbd_to_contour.resize(2, SUZUKI_NO_CONTOUR);
            self.suzuki_border_parent_nbd.resize(2, 1);
            self.suzuki_border_is_hole.resize(2, false);
        }
        if let Some(stage) = stage {
            self.metrics
                .record_stage_timing(CONTOUR_STAGE_LABEL_SETUP, stage.elapsed().as_nanos());
        }

        let mut nbd = 1i32;
        let stage = self.metrics.level().records_detailed().then(Instant::now);
        for y in 0..height {
            let mut lnbd = 1i32;
            for x in 0..width {
                let index = y * width + x;
                let value = self.suzuki_labels[index];
                if value == 0 {
                    continue;
                }

                let mut start_neighbor = None;
                let mut is_hole = false;
                if value == 1
                    && suzuki_label(
                        &self.suzuki_labels,
                        width,
                        height,
                        x as isize - 1,
                        y as isize,
                    ) == 0
                {
                    nbd = nbd.saturating_add(1);
                    start_neighbor = Some((x as isize - 1, y as isize));
                } else if value >= 1
                    && suzuki_label(
                        &self.suzuki_labels,
                        width,
                        height,
                        x as isize + 1,
                        y as isize,
                    ) == 0
                {
                    nbd = nbd.saturating_add(1);
                    start_neighbor = Some((x as isize + 1, y as isize));
                    is_hole = true;
                    if value > 1 {
                        lnbd = value;
                    }
                }

                if let Some((neighbor_x, neighbor_y)) = start_neighbor {
                    let parent_nbd = suzuki_parent_border_nbd(
                        lnbd,
                        is_hole,
                        &self.suzuki_border_parent_nbd,
                        &self.suzuki_border_is_hole,
                    );
                    let parent = if parent_nbd > 1 {
                        Self::suzuki_nbd_parent_contour(&self.suzuki_nbd_to_contour, parent_nbd)
                    } else {
                        None
                    };

                    if self.config.external_only && is_hole {
                        let measurement = trace_suzuki_abe_border_discard(
                            &mut self.suzuki_labels,
                            width,
                            height,
                            x as isize,
                            y as isize,
                            neighbor_x,
                            neighbor_y,
                            nbd,
                        );
                        self.record_suzuki_border_trace(measurement.point_count);

                        let nbd_index = nbd as usize;
                        if self.suzuki_nbd_to_contour.len() <= nbd_index {
                            self.suzuki_nbd_to_contour
                                .resize(nbd_index + 1, SUZUKI_NO_CONTOUR);
                            self.suzuki_border_parent_nbd.resize(nbd_index + 1, 1);
                            self.suzuki_border_is_hole.resize(nbd_index + 1, false);
                        }
                        self.suzuki_nbd_to_contour[nbd_index] = SUZUKI_NO_CONTOUR;
                        self.suzuki_border_parent_nbd[nbd_index] = parent_nbd;
                        self.suzuki_border_is_hole[nbd_index] = is_hole;
                        continue;
                    }

                    // The hierarchy needs the Suzuki-Abe right-neighbour rule; external-only
                    // traces keep the wider one that `trace_run_outer_contours` replays.
                    macro_rules! trace_border {
                        ($simple:literal, $examined:literal) => {
                            trace_suzuki_abe_border::<$simple, $examined>(
                                &mut self.suzuki_labels,
                                &mut self.point_buffers,
                                self.config.roi_offset,
                                width,
                                height,
                                x as isize,
                                y as isize,
                                neighbor_x,
                                neighbor_y,
                                nbd,
                            )
                        };
                    }
                    let simple =
                        self.config.approximation == ContourApproximationMode::ChainApproxSimple;
                    let contour = match (simple, self.config.external_only) {
                        (true, false) => trace_border!(true, true),
                        (true, true) => trace_border!(true, false),
                        (false, false) => trace_border!(false, true),
                        (false, true) => trace_border!(false, false),
                    };
                    self.record_suzuki_border_trace(contour.points.len());

                    let contour_index = if !self.config.external_only || !is_hole {
                        if contour.points.is_empty() {
                            None
                        } else {
                            let contour_index = self.push_contour(contour);
                            let next_sibling = parent
                                .and_then(|parent_index| self.hierarchy.get(parent_index))
                                .and_then(|entry| entry.first_child);
                            self.hierarchy.push(ContourHierarchyEntry {
                                parent,
                                first_child: None,
                                next_sibling,
                                is_hole,
                            });
                            if let Some(parent_index) = parent {
                                self.hierarchy[parent_index].first_child = Some(contour_index);
                            }
                            Some(contour_index)
                        }
                    } else {
                        self.point_buffers.push(contour.points);
                        None
                    };

                    let nbd_index = nbd as usize;
                    if self.suzuki_nbd_to_contour.len() <= nbd_index {
                        self.suzuki_nbd_to_contour
                            .resize(nbd_index + 1, SUZUKI_NO_CONTOUR);
                        self.suzuki_border_parent_nbd.resize(nbd_index + 1, 1);
                        self.suzuki_border_is_hole.resize(nbd_index + 1, false);
                    }
                    self.suzuki_nbd_to_contour[nbd_index] =
                        contour_index.map_or(SUZUKI_NO_CONTOUR, |index| index as u32);
                    self.suzuki_border_parent_nbd[nbd_index] = parent_nbd;
                    self.suzuki_border_is_hole[nbd_index] = is_hole;
                }

                let updated = self.suzuki_labels[index];
                if updated != 0 && updated != 1 {
                    lnbd = updated.abs();
                }
            }
        }

        if let Some(stage) = stage {
            self.metrics
                .record_stage_timing(CONTOUR_STAGE_RASTER_FOLLOW, stage.elapsed().as_nanos());
        }
    }

    pub(crate) fn trace_suzuki_abe_ccomp_borders_contiguous_roi(
        &mut self,
        rows_data: &[u8],
        stride: usize,
        width: usize,
        height: usize,
        pixels: usize,
    ) {
        if !self.trace_suzuki_abe_ccomp_borders_u8_contiguous(rows_data, stride, width, height) {
            self.record_suzuki_ccomp_label_storage(8);
            return;
        }
        self.suzuki_labels_u8 = Vec::new();
        self.suzuki_u8_row_states = Vec::new();

        let mut mask_rows = self.cropped_row_slices.take();
        for y in 0..height {
            let row_start = y * stride;
            mask_rows.push(&rows_data[row_start..row_start + width]);
        }
        if self.trace_suzuki_abe_ccomp_borders_i16(&mask_rows, width, height, pixels) {
            self.suzuki_labels_i16 = Vec::new();
            self.trace_suzuki_abe_ccomp_borders_roi(&mask_rows, width, height, pixels);
        } else {
            self.record_suzuki_ccomp_label_storage(16);
        }
        self.cropped_row_slices.restore(mask_rows);
    }
}
