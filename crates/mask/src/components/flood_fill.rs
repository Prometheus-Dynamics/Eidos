use super::*;

impl ConnectedComponents {
    pub fn apply_flood_fill(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
    ) -> EidosResult<&Components> {
        validate_mask_dst(args.mask)?;
        let rows = args.mask.as_frame().visible_rows(0)?;
        let width = rows.row_bytes();
        let height = rows.len();
        self.apply_flood_fill_rows(&rows, width, height, 0, 0)
    }

    pub(in crate::components) fn apply_flood_fill_rows<R: ComponentRowSource + ?Sized>(
        &mut self,
        mask_rows: &R,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
    ) -> EidosResult<&Components> {
        let pixels = width
            .checked_mul(height)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "component label buffer size overflowed",
            })?;
        if width > u16::MAX as usize || height > u16::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run coordinates exceed u16 compact run capacity",
            });
        }
        self.labels.clear();
        self.labels.resize(pixels, 0);
        self.components.items.clear();
        self.width = width;
        self.height = height;
        self.origin_x = x_offset;
        self.origin_y = y_offset;

        let mut next_label = 1u32;
        let mut queue_high_water = 0usize;
        let scan_start = Instant::now();
        for y in 0..height {
            let row = mask_rows.row(y, "component scan row is outside frame data")?;
            let mut next_x = 0usize;
            while let Some(x) = {
                let row_labels = &self.labels[y * width..(y + 1) * width];
                next_unlabeled_foreground(row, row_labels, next_x)
            } {
                let component = self.flood_component(
                    mask_rows, width, height, x, y, next_label, x_offset, y_offset,
                )?;
                queue_high_water = queue_high_water.max(self.queue.len());
                self.components.items.push(component);
                next_label = next_label.saturating_add(1);
                next_x = x.saturating_add(1);
            }
        }
        self.diagnostics = ConnectedComponentsDiagnostics {
            component_count: self.components.items.len(),
            run_count: 0,
            identical_row_count: 0,
            identical_row_run_count: 0,
            zero_overlap_run_count: 0,
            single_overlap_run_count: 0,
            multi_overlap_run_count: 0,
            union_count: 0,
            previous_index_advance_count: 0,
            overlap_scan_iteration_count: 0,
            root_find_count: 0,
            root_canonical_hit_count: 0,
            root_full_walk_count: 0,
            union_attempt_count: 0,
            parent_rewrite_count: 0,
            queue_high_water,
            label_width_bits: 32,
            label_bytes: self.labels.capacity().saturating_mul(size_of::<u32>()),
            scan_ns: scan_start.elapsed().as_nanos(),
            finalize_ns: 0,
            row_scan_ns: 0,
            run_emit_ns: 0,
            overlap_resolve_ns: 0,
            component_stat_update_ns: 0,
            filter_ns: 0,
            final_compact_ns: 0,
        };
        Ok(&self.components)
    }

    fn flood_component<R: ComponentRowSource + ?Sized>(
        &mut self,
        mask_rows: &R,
        width: usize,
        height: usize,
        start_x: usize,
        start_y: usize,
        label: u32,
        x_offset: u32,
        y_offset: u32,
    ) -> EidosResult<Component> {
        self.queue.clear();
        let start = start_y * width + start_x;
        self.labels[start] = label;
        self.queue.push(start);

        let mut area = 0u32;
        let mut min_x = start_x;
        let mut max_x = start_x;
        let mut min_y = start_y;
        let mut max_y = start_y;
        let mut head = 0usize;

        while head < self.queue.len() {
            let index = self.queue[head];
            head += 1;
            let x = index % width;
            let y = index / width;
            area = area.saturating_add(1);
            min_x = min_x.min(x);
            max_x = max_x.max(x);
            min_y = min_y.min(y);
            max_y = max_y.max(y);

            if x > 0 {
                self.try_enqueue(mask_rows, width, x - 1, y, label)?;
            }
            if x + 1 < width {
                self.try_enqueue(mask_rows, width, x + 1, y, label)?;
            }
            if y > 0 {
                self.try_enqueue(mask_rows, width, x, y - 1, label)?;
            }
            if y + 1 < height {
                self.try_enqueue(mask_rows, width, x, y + 1, label)?;
            }
            if self.connectivity == Connectivity::Eight {
                if x > 0 && y > 0 {
                    self.try_enqueue(mask_rows, width, x - 1, y - 1, label)?;
                }
                if x + 1 < width && y > 0 {
                    self.try_enqueue(mask_rows, width, x + 1, y - 1, label)?;
                }
                if x > 0 && y + 1 < height {
                    self.try_enqueue(mask_rows, width, x - 1, y + 1, label)?;
                }
                if x + 1 < width && y + 1 < height {
                    self.try_enqueue(mask_rows, width, x + 1, y + 1, label)?;
                }
            }
        }

        Ok(Component {
            label,
            area,
            min_x: x_offset.saturating_add(min_x as u32),
            min_y: y_offset.saturating_add(min_y as u32),
            max_x: x_offset.saturating_add(max_x as u32),
            max_y: y_offset.saturating_add(max_y as u32),
        })
    }

    fn try_enqueue<R: ComponentRowSource + ?Sized>(
        &mut self,
        mask_rows: &R,
        width: usize,
        x: usize,
        y: usize,
        label: u32,
    ) -> EidosResult<()> {
        let index = y * width + x;
        if self.labels[index] != 0 {
            return Ok(());
        }
        let row = mask_rows.row(y, "component neighbor row is outside frame data")?;
        if row[x] == 0 {
            return Ok(());
        }
        self.labels[index] = label;
        self.queue.push(index);
        Ok(())
    }
}

fn next_unlabeled_foreground(row: &[u8], labels: &[u32], mut start: usize) -> Option<usize> {
    while start < row.len() {
        let offset = eidos_frame::first_nonzero_u8(row.get(start..)?)?;
        start += offset;
        if labels.get(start).copied().unwrap_or(0) == 0 {
            return Some(start);
        }
        start += 1;
        while start < row.len() && row[start] != 0 && labels[start] != 0 {
            start += 1;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::next_unlabeled_foreground;

    #[test]
    fn next_unlabeled_foreground_skips_background_and_labeled_runs() {
        let row = [0, 0, 255, 255, 255, 0, 255, 0, 255];
        let labels = [0, 0, 3, 3, 3, 0, 0, 0, 8];

        assert_eq!(next_unlabeled_foreground(&row, &labels, 0), Some(6));
        assert_eq!(next_unlabeled_foreground(&row, &labels, 7), None);
    }
}
