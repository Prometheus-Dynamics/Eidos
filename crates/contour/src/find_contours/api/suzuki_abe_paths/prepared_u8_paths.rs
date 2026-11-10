use super::*;

impl ContourFinder {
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
                    nbd = next_external_only_u8_label(nbd);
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
                    nbd = next_external_only_u8_label(nbd);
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

    /// The frame's border, as the algorithm's tracer would follow it: CCOMP
    /// walks a one-row or one-column frame there and back, the external
    /// tracer once; ChainApproxSimple keeps the turns, and a CCOMP
    /// external-only call applies the output gate.
    pub(crate) fn trace_all_foreground_frame_contour(&mut self, width: usize, height: usize) {
        let mut points = self.point_buffers.pop().unwrap_or_default();
        points.clear();
        if width == 0 || height == 0 {
            self.point_buffers.push(points);
            return;
        }
        let ccomp = self.config.algorithm == ContourTraceAlgorithm::SuzukiAbeCcompBorderFollowing;
        push_traced_frame_points(
            &mut points,
            self.config.roi_offset,
            width,
            height,
            ccomp,
            self.config.approximation == ContourApproximationMode::ChainApproxSimple,
        );
        let contour = Contour { points };
        let kept = if ccomp && self.config.external_only {
            self.push_external_contour_if_accepted(contour).is_some()
        } else {
            self.push_contour(contour);
            true
        };
        if kept {
            self.hierarchy.push(ContourHierarchyEntry::default());
        }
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
            *nbd = next_external_only_u8_label(*nbd);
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
            *nbd = next_external_only_u8_label(*nbd);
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

        // External-only traces keep marking every pixel with a zero right
        // neighbour; `trace_run_outer_contours` replays that rule.
        let contour = if self.config.approximation == ContourApproximationMode::ChainApproxSimple {
            trace_suzuki_abe_border_u8::<true, false>(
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
            trace_suzuki_abe_border_u8::<false, false>(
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

        // The hierarchy needs the Suzuki-Abe right-neighbour rule; external-only
        // traces keep the wider one that `trace_run_outer_contours` replays.
        macro_rules! trace_border {
            ($simple:literal, $examined:literal) => {
                trace_suzuki_abe_border_u8::<$simple, $examined>(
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
}

/// The next border label of an external-only u8 trace. Only outer borders
/// are kept and no hierarchy is built, so the labels only have to tell
/// "visited" (anything above 1) from unvisited foreground; once they reach
/// the u8 limit they are reused instead of restarting the frame with wider
/// labels. Traced points and the contours kept are unchanged.
#[inline]
fn next_external_only_u8_label(nbd: i32) -> i32 {
    (nbd + 1).min(SUZUKI_U8_MAX_LABEL as i32)
}
