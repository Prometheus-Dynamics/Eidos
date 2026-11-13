use super::*;

impl ConnectedComponents {
    pub(in crate::components) fn apply_run_length_rows<R: ComponentRowSource + ?Sized>(
        &mut self,
        mask_rows: &R,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
    ) -> EidosResult<&Components> {
        self.apply_run_length_rows_with_label_policy(
            mask_rows, width, height, x_offset, y_offset, true,
        )
    }

    pub(in crate::components) fn apply_run_length_rows_with_label_policy<
        R: ComponentRowSource + ?Sized,
    >(
        &mut self,
        mask_rows: &R,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
        write_label_image: bool,
    ) -> EidosResult<&Components> {
        self.prepare_run_length_state(width, height, x_offset, y_offset, write_label_image)?;
        self.parent_labels.push(0);
        let mut next_label = 1u32;
        let scan_start = Instant::now();
        #[cfg(all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64"),
            not(all(
                feature = "neon",
                any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
            ))
        ))]
        let (next_run, scan_backend) = x86::best_next_foreground_run();
        #[cfg(not(all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64"),
            not(all(
                feature = "neon",
                any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
            ))
        )))]
        let scan_backend = next_foreground_run_backend();
        self.scan_backend = scan_backend;
        for y in 0..height {
            let row = mask_rows.row(y, "component RLE scan row is outside frame data")?;
            self.current_runs.clear();
            let mut x = 0usize;
            let mut previous_index = 0usize;
            while let Some((start_x, end_exclusive)) =
                selected_next_foreground_run!(row, x, width, next_run)
            {
                x = end_exclusive;
                let end_x = end_exclusive - 1;
                let label = next_label;
                next_label = next_label.saturating_add(1);
                self.parent_labels.push(label);
                let run = ComponentRun {
                    y: y as u16,
                    start_x: start_x as u16,
                    end_x: end_x as u16,
                    label,
                };
                union_touching_previous_runs(
                    self.connectivity,
                    run,
                    &self.previous_runs,
                    &mut previous_index,
                    &mut self.parent_labels,
                );
                self.current_runs.push(run);
                self.runs.push(run);
            }
            core::mem::swap(&mut self.previous_runs, &mut self.current_runs);
        }
        let scan_ns = scan_start.elapsed().as_nanos();

        self.finalize_run_components(
            width,
            next_label,
            x_offset,
            y_offset,
            write_label_image,
            scan_ns,
        )
    }

    pub(in crate::components) fn prepare_label_image_state(
        &mut self,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
    ) -> EidosResult<()> {
        let pixels = width
            .checked_mul(height)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "component label buffer size overflowed",
            })?;
        if width > u32::MAX as usize || height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component coordinates exceed u32 capacity",
            });
        }
        self.labels.clear();
        self.labels.resize(pixels, 0);
        self.components.items.clear();
        self.width = width;
        self.height = height;
        self.origin_x = x_offset;
        self.origin_y = y_offset;
        self.parent_labels.clear();
        self.final_labels.clear();
        Ok(())
    }

    pub(in crate::components) fn apply_block_decision_tree_rows<R: ComponentRowSource + ?Sized>(
        &mut self,
        mask_rows: &R,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
    ) -> EidosResult<&Components> {
        self.prepare_label_image_state(width, height, x_offset, y_offset)?;
        self.parent_labels.push(0);
        let mut next_label = 1u32;
        let scan_start = Instant::now();

        for block_y in (0..height).step_by(2) {
            let block_height = (height - block_y).min(2);
            for block_x in (0..width).step_by(2) {
                let block_width = (width - block_x).min(2);
                for dy in 0..block_height {
                    let y = block_y + dy;
                    let row = mask_rows
                        .row(y, "component block decision tree row is outside frame data")?;
                    for dx in 0..block_width {
                        let x = block_x + dx;
                        if row[x] == 0 {
                            continue;
                        }
                        let index = y * width + x;
                        let label = block_decision_tree_label(
                            self.connectivity,
                            &mut self.parent_labels,
                            &self.labels,
                            width,
                            height,
                            x,
                            y,
                            block_y,
                            dy,
                            &mut next_label,
                        );
                        self.labels[index] = label;
                    }
                }
            }
        }
        let scan_ns = scan_start.elapsed().as_nanos();
        self.finalize_label_image_components(next_label, x_offset, y_offset, scan_ns, 0, 32)
    }

    pub(in crate::components) fn finalize_label_image_components(
        &mut self,
        next_label: u32,
        x_offset: u32,
        y_offset: u32,
        scan_ns: u128,
        run_count: usize,
        label_width_bits: u8,
    ) -> EidosResult<&Components> {
        let finalize_start = Instant::now();
        self.final_labels.clear();
        self.final_labels.resize(next_label as usize, 0);
        let mut next_final_label = 1u32;

        for y in 0..self.height {
            for x in 0..self.width {
                let index = y * self.width + x;
                let raw_label = self.labels[index];
                if raw_label == 0 {
                    continue;
                }
                let root = find_label(&mut self.parent_labels, raw_label) as usize;
                let final_label = if self.final_labels[root] == 0 {
                    let label = next_final_label;
                    next_final_label = next_final_label.saturating_add(1);
                    self.components.items.push(Component {
                        label,
                        area: 0,
                        min_x: x_offset.saturating_add(x as u32),
                        min_y: y_offset.saturating_add(y as u32),
                        max_x: x_offset.saturating_add(x as u32),
                        max_y: y_offset.saturating_add(y as u32),
                    });
                    self.final_labels[root] = label;
                    label
                } else {
                    self.final_labels[root]
                };
                self.labels[index] = final_label;
                let component = self
                    .components
                    .items
                    .get_mut(final_label.saturating_sub(1) as usize)
                    .ok_or(EidosError::InvalidFrameDescriptor {
                        reason: "component label image index is outside component table",
                    })?;
                component.area = component.area.saturating_add(1);
                component.min_x = component.min_x.min(x_offset.saturating_add(x as u32));
                component.min_y = component.min_y.min(y_offset.saturating_add(y as u32));
                component.max_x = component.max_x.max(x_offset.saturating_add(x as u32));
                component.max_y = component.max_y.max(y_offset.saturating_add(y as u32));
            }
        }

        self.diagnostics = ConnectedComponentsDiagnostics {
            component_count: self.components.items.len(),
            run_count,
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
            queue_high_water: 0,
            label_width_bits,
            label_bytes: self.labels.capacity().saturating_mul(size_of::<u32>()),
            scan_ns,
            finalize_ns: finalize_start.elapsed().as_nanos(),
            row_scan_ns: 0,
            run_emit_ns: 0,
            overlap_resolve_ns: 0,
            component_stat_update_ns: 0,
            filter_ns: 0,
            final_compact_ns: 0,
        };
        Ok(&self.components)
    }

    pub(in crate::components) fn apply_run_length_rows_without_label_image_online<
        R: ComponentRowSource + ?Sized,
    >(
        &mut self,
        mask_rows: &R,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
    ) -> EidosResult<&Components> {
        self.apply_run_length_rows_without_label_image_online_with_filter(
            mask_rows, width, height, x_offset, y_offset, None,
        )
    }

    pub(in crate::components) fn apply_run_length_rows_without_label_image_online_with_filter<
        R: ComponentRowSource + ?Sized,
    >(
        &mut self,
        mask_rows: &R,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
        filter: Option<ComponentFilterConfig>,
    ) -> EidosResult<&Components> {
        self.prepare_run_length_state(width, height, x_offset, y_offset, false)?;
        self.compact_parent_labels.push(0);
        self.provisional_components.clear();
        self.provisional_components
            .push(ProvisionalComponent::default());
        let mut next_label = 1u32;
        let mut run_count = 0usize;
        let mut zero_overlap_run_count = 0usize;
        let mut single_overlap_run_count = 0usize;
        let mut multi_overlap_run_count = 0usize;
        let mut union_count = 0usize;
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let mut row_scan_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let row_scan_ns = 0u128;
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let mut run_emit_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let run_emit_ns = 0u128;
        let mut scan_timings = CclScanTimings::default();
        let mut scan_counters = CclScanCounters::default();
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let mut filter_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let filter_ns = 0u128;
        let scan_start = Instant::now();
        #[cfg(all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64"),
            not(all(
                feature = "neon",
                any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
            ))
        ))]
        let (next_run, scan_backend) = x86::best_next_foreground_run();
        #[cfg(not(all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64"),
            not(all(
                feature = "neon",
                any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
            ))
        )))]
        let scan_backend = next_foreground_run_backend();
        self.scan_backend = scan_backend;
        for y in 0..height {
            let row = mask_rows.row(y, "component RLE scan row is outside frame data")?;
            self.compact_current_runs.clear();
            let mut x = 0usize;
            let mut previous_index = 0usize;
            loop {
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                let row_scan_start = Instant::now();
                let next_run_result = selected_next_foreground_run!(row, x, width, next_run);
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                {
                    row_scan_ns = row_scan_ns.saturating_add(row_scan_start.elapsed().as_nanos());
                }
                let Some((start_x, end_exclusive)) = next_run_result else {
                    break;
                };
                x = end_exclusive;
                let end_x = end_exclusive - 1;
                if next_label > u16::MAX as u32 {
                    // Past 16-bit labels: the 32-bit route, then the filter,
                    // the kept components numbered from 1 as below.
                    self.apply_run_length_rows_with_label_policy(
                        mask_rows, width, height, x_offset, y_offset, false,
                    )?;
                    if let Some(filter) = filter {
                        let mut label = 0u32;
                        self.components.items.retain_mut(|component| {
                            let kept = component_matches_filter(*component, filter);
                            if kept {
                                label += 1;
                                component.label = label;
                            }
                            kept
                        });
                    }
                    return Ok(&self.components);
                }
                let mut run = CompactComponentRun {
                    start_x: start_x as u16,
                    end_x: end_x as u16,
                    label: 0,
                };
                let overlap = if self.connectivity == Connectivity::Four {
                    assign_compact_run_label_four_with_components(
                        &mut run,
                        y as u16,
                        &self.compact_previous_runs,
                        &mut previous_index,
                        &mut self.compact_parent_labels,
                        &mut self.provisional_components,
                        &mut next_label,
                        &mut scan_timings,
                        &mut scan_counters,
                    )
                } else {
                    assign_compact_run_label_with_components(
                        self.connectivity,
                        &mut run,
                        y as u16,
                        &self.compact_previous_runs,
                        &mut previous_index,
                        &mut self.compact_parent_labels,
                        &mut self.provisional_components,
                        &mut next_label,
                        &mut scan_timings,
                        &mut scan_counters,
                    )
                };
                match overlap {
                    CompactRunOverlap::Zero => {
                        increment_ccl_counter!(zero_overlap_run_count);
                    }
                    CompactRunOverlap::Single => {
                        increment_ccl_counter!(single_overlap_run_count);
                    }
                    CompactRunOverlap::Multi { unions } => {
                        increment_ccl_counter!(multi_overlap_run_count);
                        add_ccl_counter!(union_count, unions);
                    }
                }
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                let run_emit_start = Instant::now();
                self.compact_current_runs.push(run);
                run_count = run_count.saturating_add(1);
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                {
                    run_emit_ns = run_emit_ns.saturating_add(run_emit_start.elapsed().as_nanos());
                }
            }
            core::mem::swap(
                &mut self.compact_previous_runs,
                &mut self.compact_current_runs,
            );
        }
        let scan_ns = scan_start.elapsed().as_nanos();

        let finalize_start = Instant::now();
        self.components.items.clear();
        let mut next_final_label = 1u32;
        let mut total_component_count = 0usize;
        for provisional in self.provisional_components.iter().copied().skip(1) {
            if provisional.area == 0 {
                continue;
            }
            total_component_count = total_component_count.saturating_add(1);
            #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
            let filter_start = Instant::now();
            if filter.is_some_and(|filter| {
                !component_stats_match_filter(
                    provisional.area,
                    provisional.min_x as u32,
                    provisional.min_y as u32,
                    provisional.max_x as u32,
                    provisional.max_y as u32,
                    filter,
                )
            }) {
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                {
                    filter_ns = filter_ns.saturating_add(filter_start.elapsed().as_nanos());
                }
                continue;
            }
            #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
            {
                filter_ns = filter_ns.saturating_add(filter_start.elapsed().as_nanos());
            }
            next_final_label = next_final_label.saturating_add(1);
            self.components.items.push(Component {
                label: next_final_label.saturating_sub(1),
                area: provisional.area,
                min_x: x_offset.saturating_add(provisional.min_x as u32),
                min_y: y_offset.saturating_add(provisional.min_y as u32),
                max_x: x_offset.saturating_add(provisional.max_x as u32),
                max_y: y_offset.saturating_add(provisional.max_y as u32),
            });
        }
        let finalize_ns = finalize_start.elapsed().as_nanos();

        self.diagnostics = ConnectedComponentsDiagnostics {
            component_count: total_component_count,
            run_count,
            identical_row_count: 0,
            identical_row_run_count: 0,
            zero_overlap_run_count,
            single_overlap_run_count,
            multi_overlap_run_count,
            union_count,
            previous_index_advance_count: scan_counters.previous_index_advance_count,
            overlap_scan_iteration_count: scan_counters.overlap_scan_iteration_count,
            root_find_count: scan_counters.root_find_count,
            root_canonical_hit_count: scan_counters.root_canonical_hit_count,
            root_full_walk_count: scan_counters.root_full_walk_count,
            union_attempt_count: scan_counters.union_attempt_count,
            parent_rewrite_count: scan_counters.parent_rewrite_count,
            queue_high_water: 0,
            label_width_bits: 32,
            label_bytes: 0,
            scan_ns,
            finalize_ns,
            row_scan_ns,
            run_emit_ns,
            overlap_resolve_ns: scan_timings.overlap_resolve_ns,
            component_stat_update_ns: scan_timings.component_stat_update_ns,
            filter_ns,
            final_compact_ns: finalize_ns.saturating_sub(filter_ns),
        };
        Ok(&self.components)
    }

    pub(in crate::components) fn prepare_run_length_state(
        &mut self,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
        write_label_image: bool,
    ) -> EidosResult<()> {
        let pixels = width
            .checked_mul(height)
            .ok_or(EidosError::InvalidFrameDescriptor {
                reason: "component label buffer size overflowed",
            })?;
        if width > u32::MAX as usize || height > u32::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run coordinates exceed u32 capacity",
            });
        }
        if width > u16::MAX as usize || height > u16::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "component run coordinates exceed u16 compact run capacity",
            });
        }
        self.labels.clear();
        if write_label_image {
            self.labels.resize(pixels, 0);
        } else if self.labels.capacity() != 0 {
            self.labels.shrink_to(0);
        }
        self.components.items.clear();
        self.width = width;
        self.height = height;
        self.origin_x = x_offset;
        self.origin_y = y_offset;

        self.runs.clear();
        self.previous_runs.clear();
        self.current_runs.clear();
        self.compact_previous_runs.clear();
        self.compact_current_runs.clear();
        self.parent_labels.clear();
        self.compact_parent_labels.clear();
        Ok(())
    }

    // Clippy's lazy-evaluation lint assumes building the error is free, but
    // EidosError has drop glue: built eagerly, every call drops it again.
    #[allow(clippy::unnecessary_lazy_evaluations)]
    pub(in crate::components) fn finalize_run_components(
        &mut self,
        width: usize,
        next_label: u32,
        x_offset: u32,
        y_offset: u32,
        write_label_image: bool,
        scan_ns: u128,
    ) -> EidosResult<&Components> {
        let finalize_start = Instant::now();
        self.final_labels.clear();
        self.final_labels.resize(next_label as usize, 0);
        let mut next_final_label = 1u32;
        for run in self.runs.iter().copied() {
            let root = find_label(&mut self.parent_labels, run.label) as usize;
            let final_label = if self.final_labels[root] == 0 {
                let label = next_final_label;
                next_final_label = next_final_label.saturating_add(1);
                self.components.items.push(Component {
                    label,
                    area: 0,
                    min_x: x_offset.saturating_add(run.start_x as u32),
                    min_y: y_offset.saturating_add(run.y as u32),
                    max_x: x_offset.saturating_add(run.end_x as u32),
                    max_y: y_offset.saturating_add(run.y as u32),
                });
                self.final_labels[root] = label;
                label
            } else {
                self.final_labels[root]
            };
            let component = self
                .components
                .items
                .get_mut(final_label.saturating_sub(1) as usize)
                .ok_or_else(|| EidosError::InvalidFrameDescriptor {
                    reason: "component RLE label index is outside component table",
                })?;
            let run_area = (run.end_x as u32)
                .saturating_sub(run.start_x as u32)
                .saturating_add(1);
            component.area = component.area.saturating_add(run_area);
            component.min_x = component
                .min_x
                .min(x_offset.saturating_add(run.start_x as u32));
            component.min_y = component.min_y.min(y_offset.saturating_add(run.y as u32));
            component.max_x = component
                .max_x
                .max(x_offset.saturating_add(run.end_x as u32));
            component.max_y = component.max_y.max(y_offset.saturating_add(run.y as u32));
            if write_label_image {
                let y = run.y as usize;
                for x in run.start_x as usize..=run.end_x as usize {
                    self.labels[y * width + x] = final_label;
                }
            }
        }

        self.diagnostics = ConnectedComponentsDiagnostics {
            component_count: self.components.items.len(),
            run_count: self.runs.len(),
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
            queue_high_water: 0,
            label_width_bits: 32,
            label_bytes: if write_label_image {
                self.labels.capacity().saturating_mul(size_of::<u32>())
            } else {
                0
            },
            scan_ns,
            finalize_ns: finalize_start.elapsed().as_nanos(),
            row_scan_ns: 0,
            run_emit_ns: 0,
            overlap_resolve_ns: 0,
            component_stat_update_ns: 0,
            filter_ns: 0,
            final_compact_ns: 0,
        };
        Ok(&self.components)
    }

    pub(in crate::components) fn apply_block2x2_run_length_rows<R: ComponentRowSource + ?Sized>(
        &mut self,
        mask_rows: &R,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
    ) -> EidosResult<&Components> {
        self.apply_block2x2_run_length_rows_with_label_policy(
            mask_rows, width, height, x_offset, y_offset, true,
        )
    }

    pub(in crate::components) fn apply_block2x2_run_length_rows_with_label_policy<
        R: ComponentRowSource + ?Sized,
    >(
        &mut self,
        mask_rows: &R,
        width: usize,
        height: usize,
        x_offset: u32,
        y_offset: u32,
        write_label_image: bool,
    ) -> EidosResult<&Components> {
        self.prepare_run_length_state(width, height, x_offset, y_offset, write_label_image)?;
        self.parent_labels.push(0);
        let mut next_label = 1u32;
        let scan_start = Instant::now();
        // The x86 and AArch64 NEON run finders (the plain foreground run from
        // `x`, as the RVV lanes below), picked once.
        #[cfg(all(
            feature = "x86",
            any(target_arch = "x86", target_arch = "x86_64"),
            not(all(
                feature = "neon",
                any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
            ))
        ))]
        let (next_run, scan_backend) = x86::best_next_foreground_run();
        #[cfg(all(feature = "neon", target_arch = "aarch64"))]
        let (next_run, scan_backend) = (
            super::neon::next_foreground_run as fn(&[u8], usize, usize) -> Option<(usize, usize)>,
            eidos_frame::NEON_BACKEND,
        );
        #[cfg(any(
            all(
                feature = "x86",
                any(target_arch = "x86", target_arch = "x86_64"),
                not(all(
                    feature = "neon",
                    any(target_arch = "aarch64", all(target_arch = "arm", target_os = "linux"))
                ))
            ),
            all(feature = "neon", target_arch = "aarch64")
        ))]
        {
            self.scan_backend = scan_backend;
        }

        for y in 0..height {
            let row = mask_rows.row(y, "component block-RLE scan row is outside frame data")?;
            self.current_runs.clear();
            let mut x = 0usize;
            let mut previous_index = 0usize;
            while x < width {
                // The pair skip stops on the even step before the first set
                // byte and `start_x` lands on it, so the run is the plain
                // foreground run from `x`.
                #[cfg(all(feature = "rvv", target_arch = "riscv64"))]
                let lanes = super::rvv::pick()
                    .map(|scan| super::rvv::next_foreground_run(scan, row, x, width));
                #[cfg(not(all(feature = "rvv", target_arch = "riscv64")))]
                let lanes: Option<Option<(usize, usize)>> = None;
                #[cfg(any(
                    all(
                        feature = "x86",
                        any(target_arch = "x86", target_arch = "x86_64"),
                        not(all(
                            feature = "neon",
                            any(
                                target_arch = "aarch64",
                                all(target_arch = "arm", target_os = "linux")
                            )
                        ))
                    ),
                    all(feature = "neon", target_arch = "aarch64")
                ))]
                let lanes = lanes.or(Some(next_run(row, x, width)));
                let start_x;
                if let Some(run) = lanes {
                    let Some((start, end)) = run else {
                        break;
                    };
                    start_x = start;
                    x = end;
                } else {
                    while x < width && block_pair_is_background(row, x, width) {
                        x = x.saturating_add(2);
                    }
                    if x >= width {
                        break;
                    }
                    let mut start = x;
                    if row[start] == 0 && start + 1 < width && row[start + 1] != 0 {
                        start += 1;
                    }
                    x = start;
                    while x < width && row[x] != 0 {
                        x += 1;
                    }
                    start_x = start;
                }
                let end_x = x - 1;
                let label = next_label;
                next_label = next_label.saturating_add(1);
                self.parent_labels.push(label);
                let run = ComponentRun {
                    y: y as u16,
                    start_x: start_x as u16,
                    end_x: end_x as u16,
                    label,
                };
                union_touching_previous_runs(
                    self.connectivity,
                    run,
                    &self.previous_runs,
                    &mut previous_index,
                    &mut self.parent_labels,
                );
                self.current_runs.push(run);
                self.runs.push(run);
            }
            core::mem::swap(&mut self.previous_runs, &mut self.current_runs);
        }
        let scan_ns = scan_start.elapsed().as_nanos();

        self.finalize_run_components(
            width,
            next_label,
            x_offset,
            y_offset,
            write_label_image,
            scan_ns,
        )
    }
}
