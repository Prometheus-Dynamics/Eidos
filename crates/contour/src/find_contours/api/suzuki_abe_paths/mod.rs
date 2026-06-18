use super::*;
use crate::types::MarkPlane;

const SUZUKI_NO_CONTOUR: u32 = u32::MAX;
const CONTOUR_STAGE_EXTERNAL_BACKGROUND_TOTAL: u16 = 1;
const CONTOUR_STAGE_LABEL_SETUP: u16 = 2;
const CONTOUR_STAGE_RASTER_FOLLOW: u16 = 3;
const CONTOUR_STAGE_BACKGROUND_CLEAR: u16 = 4;
const CONTOUR_STAGE_BACKGROUND_SCAN: u16 = 5;

impl ContourFinder {
    #[inline]
    fn record_suzuki_border_trace(&mut self, pixels_visited: usize) {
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
            let mut cropped_rows = SmallVec::<[&[u8]; 256]>::new();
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
        for y in 0..height {
            let row = mask_rows[y];
            let row_base = y * width;
            for x in 0..width {
                self.suzuki_labels[row_base + x] = i32::from(row[x] != 0);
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

                    let contour = if self.config.approximation
                        == ContourApproximationMode::ChainApproxSimple
                    {
                        trace_suzuki_abe_border::<true>(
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
                    } else {
                        trace_suzuki_abe_border::<false>(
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

        let mut mask_rows = SmallVec::<[&[u8]; 256]>::new();
        for y in 0..height {
            let row_start = y * stride;
            mask_rows.push(&rows_data[row_start..row_start + width]);
        }
        if !self.trace_suzuki_abe_ccomp_borders_i16(&mask_rows, width, height, pixels) {
            self.record_suzuki_ccomp_label_storage(16);
            return;
        }
        self.suzuki_labels_i16 = Vec::new();
        self.trace_suzuki_abe_ccomp_borders_roi(&mask_rows, width, height, pixels);
    }

    pub(crate) fn trace_suzuki_abe_ccomp_borders_u8(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
    ) -> bool {
        let padded_width = width + 2;
        let padded_height = height + 2;
        let padded_pixels = padded_width * padded_height;
        let stage = self.metrics.level().records_detailed().then(Instant::now);
        self.suzuki_labels_u8.resize(padded_pixels, 0);
        self.suzuki_u8_row_states.resize(height, SUZUKI_ROW_EMPTY);
        self.suzuki_labels_u8[..padded_width].fill(0);
        self.suzuki_labels_u8[(padded_height - 1) * padded_width..].fill(0);
        for y in 0..height {
            let src = mask_rows[y];
            let row_base = (y + 1) * padded_width;
            self.suzuki_labels_u8[row_base] = 0;
            self.suzuki_labels_u8[row_base + width + 1] = 0;
            let dst_base = row_base + 1;
            let dst = &mut self.suzuki_labels_u8[dst_base..dst_base + width];
            if row_all_zero(src, width) {
                self.suzuki_u8_row_states[y] = SUZUKI_ROW_EMPTY;
                continue;
            }
            let foreground_count = copy_mask_row_to_suzuki_u8_labels(src, dst, width);
            self.suzuki_u8_row_states[y] = if foreground_count == 0 {
                SUZUKI_ROW_EMPTY
            } else if foreground_count == width {
                SUZUKI_ROW_FULL
            } else {
                SUZUKI_ROW_MIXED
            };
        }
        for y in 0..height {
            if self.suzuki_u8_row_states[y] != SUZUKI_ROW_EMPTY {
                continue;
            }
            let previous_nonempty = y > 0 && self.suzuki_u8_row_states[y - 1] != SUZUKI_ROW_EMPTY;
            let next_nonempty =
                y + 1 < height && self.suzuki_u8_row_states[y + 1] != SUZUKI_ROW_EMPTY;
            if previous_nonempty || next_nonempty {
                let row_base = (y + 1) * padded_width + 1;
                self.suzuki_labels_u8[row_base..row_base + width].fill(0);
            }
        }

        if self.config.external_only {
            return self.trace_suzuki_abe_ccomp_prepared_u8_external_only(
                padded_width,
                width,
                height,
            );
        }

        self.suzuki_nbd_to_contour.clear();
        self.suzuki_border_parent_nbd.clear();
        self.suzuki_border_is_hole.clear();
        self.suzuki_nbd_to_contour.resize(2, SUZUKI_NO_CONTOUR);
        self.suzuki_border_parent_nbd.resize(2, 1);
        self.suzuki_border_is_hole.resize(2, false);
        if let Some(stage) = stage {
            self.metrics
                .record_stage_timing(CONTOUR_STAGE_LABEL_SETUP, stage.elapsed().as_nanos());
        }

        self.trace_suzuki_abe_ccomp_prepared_u8(padded_width, width, height)
    }

    pub(crate) fn trace_suzuki_abe_ccomp_borders_u8_contiguous(
        &mut self,
        rows_data: &[u8],
        stride: usize,
        width: usize,
        height: usize,
    ) -> bool {
        let padded_width = width + 2;
        let padded_height = height + 2;
        let padded_pixels = padded_width * padded_height;
        let stage = self.metrics.level().records_detailed().then(Instant::now);
        self.suzuki_labels_u8.resize(padded_pixels, 0);
        self.suzuki_u8_row_states.resize(height, SUZUKI_ROW_EMPTY);
        self.suzuki_labels_u8[..padded_width].fill(0);
        self.suzuki_labels_u8[(padded_height - 1) * padded_width..].fill(0);
        for y in 0..height {
            let row_start = y * stride;
            let src = &rows_data[row_start..row_start + width];
            let row_base = (y + 1) * padded_width;
            self.suzuki_labels_u8[row_base] = 0;
            self.suzuki_labels_u8[row_base + width + 1] = 0;
            let dst_base = row_base + 1;
            let dst = &mut self.suzuki_labels_u8[dst_base..dst_base + width];
            if row_all_zero(src, width) {
                self.suzuki_u8_row_states[y] = SUZUKI_ROW_EMPTY;
                continue;
            }
            let foreground_count = copy_mask_row_to_suzuki_u8_labels(src, dst, width);
            self.suzuki_u8_row_states[y] = if foreground_count == 0 {
                SUZUKI_ROW_EMPTY
            } else if foreground_count == width {
                SUZUKI_ROW_FULL
            } else {
                SUZUKI_ROW_MIXED
            };
        }
        for y in 0..height {
            if self.suzuki_u8_row_states[y] != SUZUKI_ROW_EMPTY {
                continue;
            }
            let previous_nonempty = y > 0 && self.suzuki_u8_row_states[y - 1] != SUZUKI_ROW_EMPTY;
            let next_nonempty =
                y + 1 < height && self.suzuki_u8_row_states[y + 1] != SUZUKI_ROW_EMPTY;
            if previous_nonempty || next_nonempty {
                let row_base = (y + 1) * padded_width + 1;
                self.suzuki_labels_u8[row_base..row_base + width].fill(0);
            }
        }

        self.suzuki_nbd_to_contour.clear();
        self.suzuki_border_parent_nbd.clear();
        self.suzuki_border_is_hole.clear();
        self.suzuki_nbd_to_contour.resize(2, SUZUKI_NO_CONTOUR);
        self.suzuki_border_parent_nbd.resize(2, 1);
        self.suzuki_border_is_hole.resize(2, false);
        if let Some(stage) = stage {
            self.metrics
                .record_stage_timing(CONTOUR_STAGE_LABEL_SETUP, stage.elapsed().as_nanos());
        }

        self.trace_suzuki_abe_ccomp_prepared_u8(padded_width, width, height)
    }

    pub(crate) fn trace_suzuki_abe_ccomp_borders_compact_run_bands_u8<'a, I>(
        &mut self,
        frame_width: usize,
        frame_height: usize,
        bands: I,
        roi: eidos_frame::FrameRoi,
    ) -> bool
    where
        I: IntoIterator<Item = (usize, &'a eidos_mask::CompactRunImage)>,
    {
        let width = roi.width as usize;
        let height = roi.height as usize;
        let padded_width = width + 2;
        let padded_height = height + 2;
        let padded_pixels = padded_width * padded_height;
        if self.suzuki_labels_u8.len() < padded_pixels {
            self.suzuki_labels_u8.resize(padded_pixels, 0);
        }
        self.suzuki_u8_row_states.resize(height, SUZUKI_ROW_EMPTY);
        self.suzuki_u8_row_states.fill(SUZUKI_ROW_EMPTY);
        static COMPACT_SPARSE_CLEAR: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        let sparse_clear = *COMPACT_SPARSE_CLEAR.get_or_init(|| {
            std::env::var("CONTOUR_COMPACT_SPARSE_CLEAR")
                .map(|value| value == "1" || value.eq_ignore_ascii_case("true"))
                .unwrap_or(false)
        });
        if sparse_clear {
            self.suzuki_labels_u8[..padded_width].fill(0);
            self.suzuki_labels_u8[(padded_height - 1) * padded_width..padded_pixels].fill(0);
            for y in 0..height {
                let row_base = (y + 1) * padded_width;
                self.suzuki_labels_u8[row_base] = 0;
                self.suzuki_labels_u8[row_base + width + 1] = 0;
            }
        } else {
            self.suzuki_labels_u8[..padded_pixels].fill(0);
        }

        let roi_x0 = roi.x as usize;
        let roi_y0 = roi.y as usize;
        let roi_x1 = roi_x0.saturating_add(width).min(frame_width);
        let roi_y1 = roi_y0.saturating_add(height).min(frame_height);
        for (row_start, runs) in bands {
            let band_y0 = row_start;
            let band_y1 = band_y0.saturating_add(runs.height() as usize);
            if band_y1 <= roi_y0 || band_y0 >= roi_y1 {
                continue;
            }
            let local_start = roi_y0.saturating_sub(band_y0);
            let local_end = roi_y1.min(band_y1).saturating_sub(band_y0);
            let row_offsets = runs.row_offsets();
            let all_runs = runs.runs();
            for local_y in local_start..local_end {
                let global_y = band_y0 + local_y;
                let dst_y = global_y - roi_y0;
                let row_base = (dst_y + 1) * padded_width + 1;
                let mut foreground = 0usize;
                let start = row_offsets[local_y];
                let end = row_offsets[local_y + 1];
                let row_runs = &all_runs[start..end];
                let first = row_runs.partition_point(|run| run.end_x as usize <= roi_x0);
                let last = first
                    + row_runs[first..].partition_point(|run| (run.start_x as usize) < roi_x1);
                if sparse_clear
                    && first < last
                    && self.suzuki_u8_row_states[dst_y] == SUZUKI_ROW_EMPTY
                {
                    self.suzuki_labels_u8[row_base..row_base + width].fill(0);
                }
                for run in &row_runs[first..last] {
                    let run_x0 = run.start_x as usize;
                    let run_x1 = run.end_x as usize;
                    let x0 = run_x0.max(roi_x0);
                    let x1 = run_x1.min(roi_x1);
                    if x0 >= x1 {
                        continue;
                    }
                    let dst_x0 = x0 - roi_x0;
                    let dst_x1 = x1 - roi_x0;
                    self.suzuki_labels_u8[row_base + dst_x0..row_base + dst_x1].fill(1);
                    foreground = foreground.saturating_add(dst_x1 - dst_x0);
                }
                self.suzuki_u8_row_states[dst_y] = if foreground == 0 {
                    SUZUKI_ROW_EMPTY
                } else if foreground >= width {
                    SUZUKI_ROW_FULL
                } else {
                    SUZUKI_ROW_MIXED
                };
            }
        }
        if sparse_clear {
            for y in 0..height {
                if self.suzuki_u8_row_states[y] != SUZUKI_ROW_EMPTY {
                    continue;
                }
                let previous_nonempty =
                    y > 0 && self.suzuki_u8_row_states[y - 1] != SUZUKI_ROW_EMPTY;
                let next_nonempty =
                    y + 1 < height && self.suzuki_u8_row_states[y + 1] != SUZUKI_ROW_EMPTY;
                if previous_nonempty || next_nonempty {
                    let row_base = (y + 1) * padded_width + 1;
                    self.suzuki_labels_u8[row_base..row_base + width].fill(0);
                }
            }
        }

        if self
            .suzuki_u8_row_states
            .iter()
            .all(|state| *state == SUZUKI_ROW_FULL)
        {
            self.trace_all_foreground_frame_contour(width, height);
            return false;
        }

        if self.config.external_only {
            return self.trace_suzuki_abe_ccomp_prepared_u8_external_only(
                padded_width,
                width,
                height,
            );
        }

        self.suzuki_nbd_to_contour.clear();
        self.suzuki_border_parent_nbd.clear();
        self.suzuki_border_is_hole.clear();
        self.suzuki_nbd_to_contour.resize(2, SUZUKI_NO_CONTOUR);
        self.suzuki_border_parent_nbd.resize(2, 1);
        self.suzuki_border_is_hole.resize(2, false);

        self.trace_suzuki_abe_ccomp_prepared_u8(padded_width, width, height)
    }

    pub(crate) fn trace_suzuki_abe_ccomp_borders_compact_run_bands_i16<'a, I>(
        &mut self,
        frame_width: usize,
        frame_height: usize,
        bands: I,
        roi: eidos_frame::FrameRoi,
    ) -> bool
    where
        I: IntoIterator<Item = (usize, &'a eidos_mask::CompactRunImage)>,
    {
        let width = roi.width as usize;
        let height = roi.height as usize;
        let pixels = width.saturating_mul(height);
        if self.suzuki_labels_i16.len() < pixels {
            self.suzuki_labels_i16.resize(pixels, 0);
        }
        self.suzuki_labels_i16[..pixels].fill(0);
        self.suzuki_u8_row_states.resize(height, SUZUKI_ROW_EMPTY);
        self.suzuki_u8_row_states.fill(SUZUKI_ROW_EMPTY);

        let roi_x0 = roi.x as usize;
        let roi_y0 = roi.y as usize;
        let roi_x1 = roi_x0.saturating_add(width).min(frame_width);
        let roi_y1 = roi_y0.saturating_add(height).min(frame_height);
        for (row_start, runs) in bands {
            let band_y0 = row_start;
            let band_y1 = band_y0.saturating_add(runs.height() as usize);
            if band_y1 <= roi_y0 || band_y0 >= roi_y1 {
                continue;
            }
            let local_start = roi_y0.saturating_sub(band_y0);
            let local_end = roi_y1.min(band_y1).saturating_sub(band_y0);
            let row_offsets = runs.row_offsets();
            let all_runs = runs.runs();
            for local_y in local_start..local_end {
                let global_y = band_y0 + local_y;
                let dst_y = global_y - roi_y0;
                let row_base = dst_y * width;
                let mut foreground = 0usize;
                let start = row_offsets[local_y];
                let end = row_offsets[local_y + 1];
                let row_runs = &all_runs[start..end];
                let first = row_runs.partition_point(|run| run.end_x as usize <= roi_x0);
                let last = first
                    + row_runs[first..].partition_point(|run| (run.start_x as usize) < roi_x1);
                for run in &row_runs[first..last] {
                    let run_x0 = run.start_x as usize;
                    let run_x1 = run.end_x as usize;
                    let x0 = run_x0.max(roi_x0);
                    let x1 = run_x1.min(roi_x1);
                    if x0 >= x1 {
                        continue;
                    }
                    let dst_x0 = x0 - roi_x0;
                    let dst_x1 = x1 - roi_x0;
                    self.suzuki_labels_i16[row_base + dst_x0..row_base + dst_x1].fill(1);
                    foreground = foreground.saturating_add(dst_x1 - dst_x0);
                }
                self.suzuki_u8_row_states[dst_y] = if foreground == 0 {
                    SUZUKI_ROW_EMPTY
                } else if foreground >= width {
                    SUZUKI_ROW_FULL
                } else {
                    SUZUKI_ROW_MIXED
                };
            }
        }

        if self
            .suzuki_u8_row_states
            .iter()
            .all(|state| *state == SUZUKI_ROW_FULL)
        {
            self.trace_all_foreground_frame_contour(width, height);
            return false;
        }

        self.suzuki_nbd_to_contour.clear();
        self.suzuki_border_parent_nbd.clear();
        self.suzuki_border_is_hole.clear();
        self.suzuki_nbd_to_contour.resize(2, SUZUKI_NO_CONTOUR);
        self.suzuki_border_parent_nbd.resize(2, 1);
        self.suzuki_border_is_hole.resize(2, false);

        let mut nbd = 1i32;
        for y in 0..height {
            if self.suzuki_u8_row_states[y] == SUZUKI_ROW_EMPTY {
                continue;
            }
            let mut lnbd = 1i32;
            let row_base = y * width;
            let mut x = 0usize;
            while x < width {
                while x < width && self.suzuki_labels_i16[row_base + x] == 0 {
                    x += 1;
                }
                if x >= width {
                    break;
                }

                let value = i32::from(self.suzuki_labels_i16[row_base + x]);
                if value == 0 {
                    x += 1;
                    continue;
                }

                let run_start = x;
                let left = if run_start == 0 {
                    0
                } else {
                    i32::from(self.suzuki_labels_i16[row_base + run_start - 1])
                };
                if value == 1 && left == 0 {
                    if nbd == i16::MAX as i32 {
                        self.contours.items.clear();
                        self.hierarchy.clear();
                        return true;
                    }
                    nbd += 1;
                    self.trace_suzuki_abe_ccomp_border_i16(
                        width,
                        height,
                        run_start,
                        y,
                        run_start as isize - 1,
                        y as isize,
                        nbd as i16,
                        false,
                        lnbd,
                    );
                }

                while x < width && self.suzuki_labels_i16[row_base + x] != 0 {
                    let value = i32::from(self.suzuki_labels_i16[row_base + x]);
                    let abs_value = value.abs();
                    if abs_value > 1 {
                        lnbd = abs_value;
                    }
                    x += 1;
                }

                let run_end = x - 1;
                let right = if run_end + 1 < width {
                    i32::from(self.suzuki_labels_i16[row_base + run_end + 1])
                } else {
                    0
                };
                let end_value = i32::from(self.suzuki_labels_i16[row_base + run_end]);
                if end_value >= 1 && right == 0 {
                    if nbd == i16::MAX as i32 {
                        self.contours.items.clear();
                        self.hierarchy.clear();
                        return true;
                    }
                    nbd += 1;
                    if end_value > 1 {
                        lnbd = end_value.abs();
                    }
                    self.trace_suzuki_abe_ccomp_border_i16(
                        width,
                        height,
                        run_end,
                        y,
                        run_end as isize + 1,
                        y as isize,
                        nbd as i16,
                        true,
                        lnbd,
                    );
                }
            }
        }
        false
    }

    pub(crate) fn trace_suzuki_abe_ccomp_prepared_u8(
        &mut self,
        padded_width: usize,
        width: usize,
        height: usize,
    ) -> bool {
        if self.config.external_only {
            return self.trace_suzuki_abe_ccomp_prepared_u8_external_only(
                padded_width,
                width,
                height,
            );
        }
        let mut nbd = 1i32;
        let stage = self.metrics.level().records_detailed().then(Instant::now);
        for y in 1..=height {
            match self.suzuki_u8_row_states[y - 1] {
                SUZUKI_ROW_EMPTY => continue,
                SUZUKI_ROW_FULL => {
                    if self.trace_suzuki_abe_full_u8_row(padded_width, width, y, &mut nbd) {
                        return true;
                    }
                    continue;
                }
                _ => {}
            }
            let row_base = y * padded_width;
            let mut lnbd = 1i32;
            let mut x = 1usize;
            while x <= width {
                x = advance_zero_u8_row(
                    &self.suzuki_labels_u8[row_base..row_base + width + 2],
                    x,
                    width + 1,
                );
                if x > width {
                    break;
                }

                let run_start = x;
                let left = suzuki_low_u8(self.suzuki_labels_u8[row_base + run_start - 1]);
                if self.suzuki_labels_u8[row_base + run_start] == 1 && left == 0 {
                    if nbd == SUZUKI_U8_MAX_LABEL as i32 {
                        self.contours.items.clear();
                        self.hierarchy.clear();
                        return true;
                    }
                    nbd += 1;
                    self.trace_suzuki_abe_ccomp_border_u8(
                        padded_width,
                        run_start,
                        y,
                        run_start - 1,
                        y,
                        nbd as u8,
                        false,
                        lnbd,
                    );
                }

                x = advance_suzuki_foreground_u8_row(
                    &self.suzuki_labels_u8[row_base..row_base + width + 2],
                    x,
                    width + 1,
                    &mut lnbd,
                );

                let run_end = x - 1;
                let right = suzuki_low_u8(self.suzuki_labels_u8[row_base + run_end + 1]);
                let end_raw = self.suzuki_labels_u8[row_base + run_end];
                let end_value = suzuki_low_u8(end_raw);
                if end_value >= 1 && right == 0 && (end_raw & SUZUKI_U8_RIGHT_FLAG) == 0 {
                    if nbd == SUZUKI_U8_MAX_LABEL as i32 {
                        self.contours.items.clear();
                        self.hierarchy.clear();
                        return true;
                    }
                    nbd += 1;
                    if end_value > 1 {
                        lnbd = i32::from(end_value);
                    }
                    self.trace_suzuki_abe_ccomp_border_u8(
                        padded_width,
                        run_end,
                        y,
                        run_end + 1,
                        y,
                        nbd as u8,
                        true,
                        lnbd,
                    );
                }
            }
        }
        if let Some(stage) = stage {
            self.metrics
                .record_stage_timing(CONTOUR_STAGE_RASTER_FOLLOW, stage.elapsed().as_nanos());
        }
        false
    }

    pub(crate) fn trace_suzuki_abe_ccomp_prepared_u8_external_only(
        &mut self,
        padded_width: usize,
        width: usize,
        height: usize,
    ) -> bool {
        let mut nbd = 1i32;
        let stage = self.metrics.level().records_detailed().then(Instant::now);
        for y in 1..=height {
            match self.suzuki_u8_row_states[y - 1] {
                SUZUKI_ROW_EMPTY => continue,
                SUZUKI_ROW_FULL => {
                    if self.trace_suzuki_abe_full_u8_row_external_only(
                        padded_width,
                        width,
                        y,
                        &mut nbd,
                    ) {
                        return true;
                    }
                    continue;
                }
                _ => {}
            }
            let row_base = y * padded_width;
            let mut x = 1usize;
            while x <= width {
                x = advance_zero_u8_row(
                    &self.suzuki_labels_u8[row_base..row_base + width + 2],
                    x,
                    width + 1,
                );
                if x > width {
                    break;
                }

                let run_start = x;
                let left = suzuki_low_u8(self.suzuki_labels_u8[row_base + run_start - 1]);
                if self.suzuki_labels_u8[row_base + run_start] == 1 && left == 0 {
                    if nbd == SUZUKI_U8_MAX_LABEL as i32 {
                        self.contours.items.clear();
                        self.hierarchy.clear();
                        return true;
                    }
                    nbd += 1;
                    self.trace_suzuki_abe_ccomp_border_u8(
                        padded_width,
                        run_start,
                        y,
                        run_start - 1,
                        y,
                        nbd as u8,
                        false,
                        1,
                    );
                }

                x = advance_foreground_u8_row(
                    &self.suzuki_labels_u8[row_base..row_base + width + 2],
                    x,
                    width + 1,
                );

                let run_end = x - 1;
                let right = suzuki_low_u8(self.suzuki_labels_u8[row_base + run_end + 1]);
                let end_raw = self.suzuki_labels_u8[row_base + run_end];
                let end_value = suzuki_low_u8(end_raw);
                if end_value >= 1 && right == 0 && (end_raw & SUZUKI_U8_RIGHT_FLAG) == 0 {
                    if nbd == SUZUKI_U8_MAX_LABEL as i32 {
                        self.contours.items.clear();
                        self.hierarchy.clear();
                        return true;
                    }
                    nbd += 1;
                    self.trace_suzuki_abe_ccomp_border_u8(
                        padded_width,
                        run_end,
                        y,
                        run_end + 1,
                        y,
                        nbd as u8,
                        true,
                        1,
                    );
                }
            }
        }
        if let Some(stage) = stage {
            self.metrics
                .record_stage_timing(CONTOUR_STAGE_RASTER_FOLLOW, stage.elapsed().as_nanos());
        }
        false
    }

    pub(crate) fn trace_all_foreground_frame_contour(&mut self, width: usize, height: usize) {
        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();
        if width == 0 || height == 0 {
            return;
        }
        push_frame_boundary_points(&mut points, self.config.roi_offset, width, height);
        self.push_contour(Contour { points });
        self.hierarchy.push(ContourHierarchyEntry::default());
    }

    pub(crate) fn trace_suzuki_abe_full_u8_row(
        &mut self,
        padded_width: usize,
        width: usize,
        y: usize,
        nbd: &mut i32,
    ) -> bool {
        let row_base = y * padded_width;
        if self.suzuki_labels_u8[row_base + 1] == 1
            && suzuki_low_u8(self.suzuki_labels_u8[row_base]) == 0
        {
            if *nbd == SUZUKI_U8_MAX_LABEL as i32 {
                self.contours.items.clear();
                self.hierarchy.clear();
                return true;
            }
            *nbd += 1;
            self.trace_suzuki_abe_ccomp_border_u8(padded_width, 1, y, 0, y, *nbd as u8, false, 1);
        }

        let run_end = width;
        let right = suzuki_low_u8(self.suzuki_labels_u8[row_base + run_end + 1]);
        let end_raw = self.suzuki_labels_u8[row_base + run_end];
        let end_value = suzuki_low_u8(end_raw);
        if end_value >= 1 && right == 0 && (end_raw & SUZUKI_U8_RIGHT_FLAG) == 0 {
            if *nbd == SUZUKI_U8_MAX_LABEL as i32 {
                self.contours.items.clear();
                self.hierarchy.clear();
                return true;
            }
            *nbd += 1;
            let lnbd = if end_value > 1 {
                i32::from(end_value)
            } else {
                1
            };
            self.trace_suzuki_abe_ccomp_border_u8(
                padded_width,
                run_end,
                y,
                run_end + 1,
                y,
                *nbd as u8,
                true,
                lnbd,
            );
        }
        false
    }

    pub(crate) fn trace_suzuki_abe_full_u8_row_external_only(
        &mut self,
        padded_width: usize,
        width: usize,
        y: usize,
        nbd: &mut i32,
    ) -> bool {
        let row_base = y * padded_width;
        if self.suzuki_labels_u8[row_base + 1] == 1
            && suzuki_low_u8(self.suzuki_labels_u8[row_base]) == 0
        {
            if *nbd == SUZUKI_U8_MAX_LABEL as i32 {
                self.contours.items.clear();
                self.hierarchy.clear();
                return true;
            }
            *nbd += 1;
            self.trace_suzuki_abe_ccomp_external_border_u8(
                padded_width,
                1,
                y,
                0,
                y,
                *nbd as u8,
                false,
            );
        }

        let run_end = width;
        let right = suzuki_low_u8(self.suzuki_labels_u8[row_base + run_end + 1]);
        let end_raw = self.suzuki_labels_u8[row_base + run_end];
        let end_value = suzuki_low_u8(end_raw);
        if end_value >= 1 && right == 0 && (end_raw & SUZUKI_U8_RIGHT_FLAG) == 0 {
            if *nbd == SUZUKI_U8_MAX_LABEL as i32 {
                self.contours.items.clear();
                self.hierarchy.clear();
                return true;
            }
            *nbd += 1;
            self.trace_suzuki_abe_ccomp_external_border_u8(
                padded_width,
                run_end,
                y,
                run_end + 1,
                y,
                *nbd as u8,
                true,
            );
        }

        false
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn trace_suzuki_abe_ccomp_external_border_u8(
        &mut self,
        padded_width: usize,
        start_x: usize,
        start_y: usize,
        neighbor_x: usize,
        neighbor_y: usize,
        nbd: u8,
        is_hole: bool,
    ) {
        if is_hole {
            let point_count = trace_suzuki_abe_border_u8_mark_only(
                &mut self.suzuki_labels_u8,
                padded_width,
                start_x,
                start_y,
                neighbor_x,
                neighbor_y,
                nbd,
            );
            self.record_suzuki_border_trace(point_count);
            return;
        }

        let contour = if self.config.approximation == ContourApproximationMode::ChainApproxSimple {
            trace_suzuki_abe_border_u8::<true>(
                &mut self.suzuki_labels_u8,
                &mut self.point_buffers,
                self.config.roi_offset,
                padded_width,
                start_x,
                start_y,
                neighbor_x,
                neighbor_y,
                nbd,
            )
        } else {
            trace_suzuki_abe_border_u8::<false>(
                &mut self.suzuki_labels_u8,
                &mut self.point_buffers,
                self.config.roi_offset,
                padded_width,
                start_x,
                start_y,
                neighbor_x,
                neighbor_y,
                nbd,
            )
        };
        self.record_suzuki_border_trace(contour.points.len());
        if contour.points.is_empty() {
            return;
        }
        if self.push_external_contour_if_accepted(contour).is_some() {
            self.hierarchy.push(ContourHierarchyEntry {
                parent: None,
                first_child: None,
                next_sibling: None,
                is_hole: false,
            });
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn trace_suzuki_abe_ccomp_border_u8(
        &mut self,
        padded_width: usize,
        start_x: usize,
        start_y: usize,
        neighbor_x: usize,
        neighbor_y: usize,
        nbd: u8,
        is_hole: bool,
        lnbd: i32,
    ) {
        let (parent_nbd, parent) = if self.config.external_only {
            (1, None)
        } else {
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
            (parent_nbd, parent)
        };

        if self.config.external_only && is_hole {
            let point_count = trace_suzuki_abe_border_u8_mark_only(
                &mut self.suzuki_labels_u8,
                padded_width,
                start_x,
                start_y,
                neighbor_x,
                neighbor_y,
                nbd,
            );
            self.record_suzuki_border_trace(point_count);
            return;
        }

        let contour = if self.config.approximation == ContourApproximationMode::ChainApproxSimple {
            trace_suzuki_abe_border_u8::<true>(
                &mut self.suzuki_labels_u8,
                &mut self.point_buffers,
                self.config.roi_offset,
                padded_width,
                start_x,
                start_y,
                neighbor_x,
                neighbor_y,
                nbd,
            )
        } else {
            trace_suzuki_abe_border_u8::<false>(
                &mut self.suzuki_labels_u8,
                &mut self.point_buffers,
                self.config.roi_offset,
                padded_width,
                start_x,
                start_y,
                neighbor_x,
                neighbor_y,
                nbd,
            )
        };
        self.record_suzuki_border_trace(contour.points.len());

        let contour_index = if !self.config.external_only {
            if contour.points.is_empty() {
                None
            } else {
                let contour_index = self.push_external_contour_if_accepted(contour);
                if let Some(contour_index) = contour_index {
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
                }
                contour_index
            }
        } else if !is_hole {
            if contour.points.is_empty() {
                None
            } else {
                let contour_index = self.push_external_contour_if_accepted(contour);
                if contour_index.is_some() {
                    self.hierarchy.push(ContourHierarchyEntry {
                        parent: None,
                        first_child: None,
                        next_sibling: None,
                        is_hole,
                    });
                }
                contour_index
            }
        } else {
            self.point_buffers.push(contour.points);
            None
        };

        if !self.config.external_only {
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
    }

    pub(crate) fn trace_suzuki_abe_ccomp_borders_i16(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        pixels: usize,
    ) -> bool {
        let stage = self.metrics.level().records_detailed().then(Instant::now);
        self.suzuki_labels_i16.resize(pixels, 0);
        for y in 0..height {
            let row = mask_rows[y];
            let row_base = y * width;
            let dst = &mut self.suzuki_labels_i16[row_base..row_base + width];
            if row_all_zero(row, width) {
                dst.fill(0);
                continue;
            }
            if row_all_nonzero(row, width) {
                dst.fill(1);
                continue;
            }
            for x in 0..width {
                dst[x] = i16::from(row[x] != 0);
            }
        }

        self.suzuki_nbd_to_contour.clear();
        self.suzuki_border_parent_nbd.clear();
        self.suzuki_border_is_hole.clear();
        self.suzuki_nbd_to_contour.resize(2, SUZUKI_NO_CONTOUR);
        self.suzuki_border_parent_nbd.resize(2, 1);
        self.suzuki_border_is_hole.resize(2, false);
        if let Some(stage) = stage {
            self.metrics
                .record_stage_timing(CONTOUR_STAGE_LABEL_SETUP, stage.elapsed().as_nanos());
        }

        let mut nbd = 1i32;
        let stage = self.metrics.level().records_detailed().then(Instant::now);
        for y in 0..height {
            let row = mask_rows[y];
            let mut lnbd = 1i32;
            let row_base = y * width;
            let mut x = 0usize;
            while x < width {
                let index = row_base + x;
                if row[x] == 0 {
                    let Some(offset) = eidos_frame::first_nonzero_u8(&row[x + 1..width]) else {
                        break;
                    };
                    x += offset + 1;
                    continue;
                }
                let value = i32::from(self.suzuki_labels_i16[index]);
                if value == 0 {
                    x += 1;
                    continue;
                }

                let run_start = x;
                let left = if run_start == 0 {
                    0
                } else {
                    i32::from(self.suzuki_labels_i16[row_base + run_start - 1])
                };
                if value == 1 && left == 0 {
                    if nbd == i16::MAX as i32 {
                        self.contours.items.clear();
                        self.hierarchy.clear();
                        if let Some(stage) = stage.as_ref() {
                            self.metrics.record_stage_timing(
                                CONTOUR_STAGE_RASTER_FOLLOW,
                                stage.elapsed().as_nanos(),
                            );
                        }
                        return true;
                    }
                    nbd += 1;
                    self.trace_suzuki_abe_ccomp_border_i16(
                        width,
                        height,
                        run_start,
                        y,
                        run_start as isize - 1,
                        y as isize,
                        nbd as i16,
                        false,
                        lnbd,
                    );
                }

                while x < width && row[x] != 0 {
                    let value = i32::from(self.suzuki_labels_i16[row_base + x]);
                    let abs_value = value.abs();
                    if abs_value > 1 {
                        lnbd = abs_value;
                    }
                    x += 1;
                }

                let run_end = x - 1;
                let right = if run_end + 1 < width {
                    i32::from(self.suzuki_labels_i16[row_base + run_end + 1])
                } else {
                    0
                };
                let end_value = i32::from(self.suzuki_labels_i16[row_base + run_end]);
                if end_value >= 1 && right == 0 {
                    if nbd == i16::MAX as i32 {
                        self.contours.items.clear();
                        self.hierarchy.clear();
                        if let Some(stage) = stage.as_ref() {
                            self.metrics.record_stage_timing(
                                CONTOUR_STAGE_RASTER_FOLLOW,
                                stage.elapsed().as_nanos(),
                            );
                        }
                        return true;
                    }
                    nbd += 1;
                    if end_value > 1 {
                        lnbd = end_value.abs();
                    }
                    self.trace_suzuki_abe_ccomp_border_i16(
                        width,
                        height,
                        run_end,
                        y,
                        run_end as isize + 1,
                        y as isize,
                        nbd as i16,
                        true,
                        lnbd,
                    );
                }
            }
        }
        if let Some(stage) = stage {
            self.metrics
                .record_stage_timing(CONTOUR_STAGE_RASTER_FOLLOW, stage.elapsed().as_nanos());
        }
        false
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn trace_suzuki_abe_ccomp_border_i16(
        &mut self,
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
        neighbor_x: isize,
        neighbor_y: isize,
        nbd: i16,
        is_hole: bool,
        lnbd: i32,
    ) {
        let (parent_nbd, parent) = if self.config.external_only {
            (1, None)
        } else {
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
            (parent_nbd, parent)
        };

        if self.config.external_only && is_hole {
            let point_count = trace_suzuki_abe_border_i16_mark_only(
                &mut self.suzuki_labels_i16,
                width,
                height,
                start_x as isize,
                start_y as isize,
                neighbor_x,
                neighbor_y,
                nbd,
            );
            self.record_suzuki_border_trace(point_count);
            return;
        }

        let contour = if self.config.approximation == ContourApproximationMode::ChainApproxSimple {
            trace_suzuki_abe_border_i16::<true>(
                &mut self.suzuki_labels_i16,
                &mut self.point_buffers,
                self.config.roi_offset,
                width,
                height,
                start_x as isize,
                start_y as isize,
                neighbor_x,
                neighbor_y,
                nbd,
            )
        } else {
            trace_suzuki_abe_border_i16::<false>(
                &mut self.suzuki_labels_i16,
                &mut self.point_buffers,
                self.config.roi_offset,
                width,
                height,
                start_x as isize,
                start_y as isize,
                neighbor_x,
                neighbor_y,
                nbd,
            )
        };
        self.record_suzuki_border_trace(contour.points.len());

        let contour_index = if !self.config.external_only {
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
        } else if !is_hole {
            if contour.points.is_empty() {
                None
            } else {
                let contour_index = self.push_external_contour_if_accepted(contour);
                if contour_index.is_some() {
                    self.hierarchy.push(ContourHierarchyEntry {
                        parent: None,
                        first_child: None,
                        next_sibling: None,
                        is_hole,
                    });
                }
                contour_index
            }
        } else {
            self.point_buffers.push(contour.points);
            None
        };

        if !self.config.external_only {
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
    }

    pub(crate) fn suzuki_abe_ccomp_scratch_bytes(&self) -> usize {
        self.suzuki_labels_u8.capacity() * size_of::<u8>()
            + self.suzuki_u8_row_states.capacity() * size_of::<u8>()
            + self.suzuki_labels_i16.capacity() * size_of::<i16>()
            + self.suzuki_labels.capacity() * size_of::<i32>()
            + self.suzuki_nbd_to_contour.capacity() * size_of::<u32>()
            + self.suzuki_border_parent_nbd.capacity() * size_of::<i32>()
            + self.suzuki_border_is_hole.capacity() * size_of::<bool>()
            + self.hierarchy.capacity() * size_of::<ContourHierarchyEntry>()
    }

    fn release_suzuki_abe_ccomp_label_scratch(&mut self) {
        self.suzuki_labels_u8 = Vec::new();
        self.suzuki_u8_row_states = Vec::new();
        self.suzuki_labels_i16 = Vec::new();
        self.suzuki_labels = Vec::new();
        self.suzuki_nbd_to_contour = Vec::new();
        self.suzuki_border_parent_nbd = Vec::new();
        self.suzuki_border_is_hole = Vec::new();
    }

    fn record_suzuki_ccomp_label_storage(&mut self, width_bits: u8) {
        self.suzuki_selected_label_width_bits = width_bits;
        self.suzuki_selected_label_bytes = match width_bits {
            8 => self.suzuki_labels_u8.capacity() * size_of::<u8>(),
            16 => self.suzuki_labels_i16.capacity() * size_of::<i16>(),
            32 => self.suzuki_labels.capacity() * size_of::<i32>(),
            _ => 0,
        };
    }

    #[inline(always)]
    fn suzuki_nbd_parent_contour(nbd_to_contour: &[u32], parent_nbd: i32) -> Option<usize> {
        let contour = *nbd_to_contour.get(parent_nbd as usize)?;
        (contour != SUZUKI_NO_CONTOUR).then_some(contour as usize)
    }

    pub(crate) fn mark_frame_connected_background(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        pixels: usize,
    ) {
        let stage = self.metrics.level().records_detailed().then(Instant::now);
        self.background_marks.ensure_clear(pixels);
        if let Some(stage) = stage {
            self.metrics
                .record_stage_timing(CONTOUR_STAGE_BACKGROUND_CLEAR, stage.elapsed().as_nanos());
        }
        if width == 0 || height == 0 {
            return;
        }
        let stage = self.metrics.level().records_detailed().then(Instant::now);
        if width <= u16::MAX as usize && height <= u16::MAX as usize {
            mark_frame_connected_background_with_queue(
                mask_rows,
                width,
                height,
                &mut self.background_marks,
                &mut self.suzuki_background_runs_u16,
            );
        } else {
            mark_frame_connected_background_with_queue(
                mask_rows,
                width,
                height,
                &mut self.background_marks,
                &mut self.suzuki_background_runs_u32,
            );
        }
        if let Some(stage) = stage {
            self.metrics
                .record_stage_timing(CONTOUR_STAGE_BACKGROUND_SCAN, stage.elapsed().as_nanos());
        }
    }

    pub(crate) fn suzuki_abe_external_scratch_bytes(&self) -> usize {
        self.boundary_marks.capacity_bytes()
            + self.background_marks.capacity_bytes()
            + self.suzuki_background_runs_u16.capacity() * size_of::<u16>()
            + self.suzuki_background_runs_u32.capacity() * size_of::<u32>()
            + self.hierarchy.capacity() * size_of::<ContourHierarchyEntry>()
    }

    #[inline]
    pub(crate) fn is_suzuki_abe_external_start(
        &self,
        row_base: usize,
        row: &[u8],
        x: usize,
    ) -> bool {
        x == 0 || (row[x - 1] == 0 && self.background_marks.is_set(row_base + x - 1))
    }
}

#[inline(always)]
fn advance_zero_u8_row(row: &[u8], mut x: usize, end_exclusive: usize) -> usize {
    while x + 8 <= end_exclusive {
        let chunk = u64::from_ne_bytes(row[x..x + 8].try_into().expect("8-byte row chunk"));
        if chunk != 0 {
            return x + (chunk.trailing_zeros() as usize / 8);
        }
        x += 8;
    }
    while x < end_exclusive && row[x] == 0 {
        x += 1;
    }
    x
}

#[inline(always)]
fn copy_mask_row_to_suzuki_u8_labels(src: &[u8], dst: &mut [u8], width: usize) -> usize {
    const LOW_BITS: u64 = 0x0101_0101_0101_0101;
    const HIGH_BITS: u64 = 0x8080_8080_8080_8080;

    let mut count = 0usize;
    let mut x = 0usize;
    while x + 8 <= width {
        let chunk = u64::from_ne_bytes(src[x..x + 8].try_into().expect("8-byte mask row chunk"));
        let zero_bytes = chunk.wrapping_sub(LOW_BITS) & !chunk & HIGH_BITS;
        let zero_labels = (zero_bytes >> 7) & LOW_BITS;
        let labels = zero_labels ^ LOW_BITS;
        dst[x..x + 8].copy_from_slice(&labels.to_ne_bytes());
        count += labels.count_ones() as usize;
        x += 8;
    }
    while x < width {
        let value = u8::from(src[x] != 0);
        count += value as usize;
        dst[x] = value;
        x += 1;
    }
    count
}

#[inline(always)]
fn advance_foreground_u8_row(row: &[u8], mut x: usize, end_exclusive: usize) -> usize {
    const LOW_BITS: u64 = 0x0101_0101_0101_0101;
    const HIGH_BITS: u64 = 0x8080_8080_8080_8080;
    while x + 8 <= end_exclusive {
        let chunk = u64::from_ne_bytes(row[x..x + 8].try_into().expect("8-byte row chunk"));
        let zero_bytes = chunk.wrapping_sub(LOW_BITS) & !chunk & HIGH_BITS;
        if zero_bytes != 0 {
            return x + (zero_bytes.trailing_zeros() as usize / 8);
        }
        x += 8;
    }
    while x < end_exclusive && row[x] != 0 {
        x += 1;
    }
    x
}

#[inline(always)]
fn advance_suzuki_foreground_u8_row(
    row: &[u8],
    mut x: usize,
    end_exclusive: usize,
    lnbd: &mut i32,
) -> usize {
    const PLAIN_FOREGROUND_8: u64 = u64::from_ne_bytes([1; 8]);
    while x + 8 <= end_exclusive {
        let chunk = u64::from_ne_bytes(row[x..x + 8].try_into().expect("8-byte row chunk"));
        if chunk == PLAIN_FOREGROUND_8 {
            x += 8;
            continue;
        }
        for offset in 0..8 {
            let value = suzuki_low_u8(row[x + offset]);
            if value == 0 {
                return x + offset;
            }
            if value > 1 {
                *lnbd = i32::from(value);
            }
        }
        x += 8;
    }
    while x < end_exclusive {
        let value = suzuki_low_u8(row[x]);
        if value == 0 {
            break;
        }
        if value > 1 {
            *lnbd = i32::from(value);
        }
        x += 1;
    }
    x
}

trait BackgroundRunCoord: Copy {
    fn from_usize(value: usize) -> Self;
    fn to_usize(self) -> usize;
}

impl BackgroundRunCoord for u16 {
    #[inline(always)]
    fn from_usize(value: usize) -> Self {
        value as u16
    }

    #[inline(always)]
    fn to_usize(self) -> usize {
        self as usize
    }
}

impl BackgroundRunCoord for u32 {
    #[inline(always)]
    fn from_usize(value: usize) -> Self {
        value as u32
    }

    #[inline(always)]
    fn to_usize(self) -> usize {
        self as usize
    }
}

fn mark_frame_connected_background_with_queue<T>(
    mask_rows: &[&[u8]],
    width: usize,
    height: usize,
    background_marks: &mut MarkPlane,
    queue: &mut Vec<T>,
) where
    T: BackgroundRunCoord,
{
    queue.clear();
    if width == 0 || height == 0 {
        return;
    }
    for x in 0..width {
        try_enqueue_external_background(mask_rows, width, x, 0, background_marks, queue);
        if height > 1 {
            try_enqueue_external_background(
                mask_rows,
                width,
                x,
                height - 1,
                background_marks,
                queue,
            );
        }
    }
    for y in 1..height.saturating_sub(1) {
        try_enqueue_external_background(mask_rows, width, 0, y, background_marks, queue);
        if width > 1 {
            try_enqueue_external_background(
                mask_rows,
                width,
                width - 1,
                y,
                background_marks,
                queue,
            );
        }
    }
    while let (Some(end_x), Some(start_x), Some(y)) = (queue.pop(), queue.pop(), queue.pop()) {
        let y = y.to_usize();
        let start_x = start_x.to_usize();
        let end_x = end_x.to_usize();
        if y > 0 {
            try_enqueue_external_background_runs_in_span(
                mask_rows,
                width,
                y - 1,
                start_x,
                end_x,
                background_marks,
                queue,
            );
        }
        if y + 1 < height {
            try_enqueue_external_background_runs_in_span(
                mask_rows,
                width,
                y + 1,
                start_x,
                end_x,
                background_marks,
                queue,
            );
        }
    }
}

fn try_enqueue_external_background_runs_in_span<T>(
    mask_rows: &[&[u8]],
    width: usize,
    y: usize,
    start_x: usize,
    end_x: usize,
    background_marks: &mut MarkPlane,
    queue: &mut Vec<T>,
) where
    T: BackgroundRunCoord,
{
    let row = mask_rows[y];
    let row_base = y * width;
    let mut x = start_x;
    while x <= end_x {
        let index = row_base + x;
        if !background_marks.is_set(index) && row[x] == 0 {
            try_enqueue_external_background(mask_rows, width, x, y, background_marks, queue);
        }
        x += 1;
    }
}

fn try_enqueue_external_background<T>(
    mask_rows: &[&[u8]],
    width: usize,
    x: usize,
    y: usize,
    background_marks: &mut MarkPlane,
    queue: &mut Vec<T>,
) where
    T: BackgroundRunCoord,
{
    let index = y * width + x;
    if background_marks.is_set(index) || mask_rows[y][x] != 0 {
        return;
    }
    let row = mask_rows[y];
    let row_base = y * width;
    let mut start_x = x;
    while start_x > 0 {
        let next = start_x - 1;
        let next_index = row_base + next;
        if background_marks.is_set(next_index) || row[next] != 0 {
            break;
        }
        start_x = next;
    }
    let mut end_x = x;
    while end_x + 1 < width {
        let next = end_x + 1;
        let next_index = row_base + next;
        if background_marks.is_set(next_index) || row[next] != 0 {
            break;
        }
        end_x = next;
    }
    background_marks.set_range(row_base + start_x, row_base + end_x + 1);
    queue.push(T::from_usize(y));
    queue.push(T::from_usize(start_x));
    queue.push(T::from_usize(end_x));
}
