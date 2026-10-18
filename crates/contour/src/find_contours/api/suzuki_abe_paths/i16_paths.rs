use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl ContourFinder {
    pub(crate) fn trace_suzuki_abe_ccomp_borders_i16(
        &mut self,
        mask_rows: &[&[u8]],
        width: usize,
        height: usize,
        pixels: usize,
    ) -> bool {
        let stage = self.metrics.level().records_detailed().then(Instant::now);
        self.suzuki_labels_i16.resize(pixels, 0);
        for (y, row) in mask_rows.iter().copied().enumerate().take(height) {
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
            for (x, &value) in row.iter().enumerate().take(width) {
                dst[x] = i16::from(value != 0);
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
        for (y, row) in mask_rows.iter().copied().enumerate().take(height) {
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

        // The hierarchy needs the Suzuki-Abe right-neighbour rule; external-only
        // traces keep the wider one that `trace_run_outer_contours` replays.
        macro_rules! trace_border {
            ($simple:literal, $examined:literal) => {
                trace_suzuki_abe_border_i16::<$simple, $examined>(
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
        }
        let simple = self.config.approximation == ContourApproximationMode::ChainApproxSimple;
        let contour = match (simple, self.config.external_only) {
            (true, false) => trace_border!(true, true),
            (true, true) => trace_border!(true, false),
            (false, false) => trace_border!(false, true),
            (false, true) => trace_border!(false, false),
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

    pub(crate) fn release_suzuki_abe_ccomp_label_scratch(&mut self) {
        self.suzuki_labels_u8 = Vec::new();
        self.suzuki_u8_row_states = Vec::new();
        self.suzuki_labels_i16 = Vec::new();
        self.suzuki_labels = Vec::new();
        self.suzuki_nbd_to_contour = Vec::new();
        self.suzuki_border_parent_nbd = Vec::new();
        self.suzuki_border_is_hole = Vec::new();
    }

    pub(crate) fn record_suzuki_ccomp_label_storage(&mut self, width_bits: u8) {
        self.suzuki_selected_label_width_bits = width_bits;
        self.suzuki_selected_label_bytes = match width_bits {
            8 => self.suzuki_labels_u8.capacity() * size_of::<u8>(),
            16 => self.suzuki_labels_i16.capacity() * size_of::<i16>(),
            32 => self.suzuki_labels.capacity() * size_of::<i32>(),
            _ => 0,
        };
    }

    #[inline(always)]
    pub(crate) fn suzuki_nbd_parent_contour(
        nbd_to_contour: &[u32],
        parent_nbd: i32,
    ) -> Option<usize> {
        let contour = *nbd_to_contour.get(parent_nbd as usize)?;
        (contour != SUZUKI_NO_CONTOUR).then_some(contour as usize)
    }
}
