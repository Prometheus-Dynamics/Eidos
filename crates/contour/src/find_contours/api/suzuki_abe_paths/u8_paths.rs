use super::*;

impl ContourFinder {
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
        for (y, src) in mask_rows.iter().copied().enumerate().take(height) {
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
                .unwrap_or(true)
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
        let mut full_row_count = 0usize;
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
                let old_state = self.suzuki_u8_row_states[dst_y];
                let new_state = if foreground == 0 {
                    SUZUKI_ROW_EMPTY
                } else if foreground >= width {
                    SUZUKI_ROW_FULL
                } else {
                    SUZUKI_ROW_MIXED
                };
                if old_state == SUZUKI_ROW_FULL && new_state != SUZUKI_ROW_FULL {
                    full_row_count = full_row_count.saturating_sub(1);
                } else if old_state != SUZUKI_ROW_FULL && new_state == SUZUKI_ROW_FULL {
                    full_row_count = full_row_count.saturating_add(1);
                }
                self.suzuki_u8_row_states[dst_y] = new_state;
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

        if full_row_count == height {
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
}
