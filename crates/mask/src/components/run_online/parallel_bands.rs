use super::super::*;

impl ConnectedComponents {
    pub(in crate::components) fn apply_compact_run_bands_parallel_without_label_image_online_with_filter<
        'a,
        I,
    >(
        &mut self,
        width: usize,
        height: usize,
        bands: I,
        run_count_hint: usize,
        filter: Option<ComponentFilterConfig>,
        workers: &mut [ConnectedComponents],
    ) -> EidosResult<&Components>
    where
        I: IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        let band_specs = bands.into_iter().collect::<Vec<_>>();
        let group_count = workers.len().min(band_specs.len());
        if band_specs.len() <= 1 || group_count <= 1 {
            return self.apply_compact_run_bands_without_label_image_online_with_filter(
                width,
                height,
                band_specs.iter().copied(),
                run_count_hint,
                filter,
            );
        }

        let mut previous_row_end = 0usize;
        for (row_start, run_image) in band_specs.iter().copied() {
            if run_image.width() as usize != width
                || row_start < previous_row_end
                || row_start.saturating_add(run_image.height() as usize) > height
            {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "parallel compact run band dimensions are not compatible",
                });
            }
            previous_row_end = row_start + run_image.height() as usize;
        }

        let connectivity = self.connectivity;
        let algorithm = self.algorithm;
        let group_size = band_specs.len().div_ceil(group_count);
        let group_ranges = (0..group_count)
            .filter_map(|group_index| {
                let start = group_index.saturating_mul(group_size);
                let end = start.saturating_add(group_size).min(band_specs.len());
                (start < end).then_some((start, end))
            })
            .collect::<Vec<_>>();
        let output_results = workers[..group_ranges.len()]
            .par_iter_mut()
            .zip(group_ranges.par_iter().enumerate())
            .map(|(worker, (group_index, &(start, end)))| {
                worker.connectivity = connectivity;
                worker.algorithm = algorithm;
                worker.collect_compact_run_band_group_without_label_image(
                    &band_specs[start..end],
                    group_index,
                    width,
                    height,
                )
            })
            .collect::<Vec<_>>();

        let mut outputs = Vec::with_capacity(output_results.len());
        let mut total_scan_ns = 0u128;
        let mut total_finalize_ns = 0u128;
        let mut run_count = 0usize;
        let mut zero_overlap_run_count = 0usize;
        let mut single_overlap_run_count = 0usize;
        let mut multi_overlap_run_count = 0usize;
        let mut union_count = 0usize;
        let mut scan_counters = CclScanCounters::default();
        let mut row_scan_ns = 0u128;
        let mut run_emit_ns = 0u128;
        let mut overlap_resolve_ns = 0u128;
        let mut component_stat_update_ns = 0u128;
        let mut component_offset = 0u32;

        for result in output_results {
            let mut output = result?;
            output.component_offset = component_offset;
            component_offset = component_offset.saturating_add(output.components.len() as u32);
            let diagnostics = output.diagnostics;
            total_scan_ns = total_scan_ns.saturating_add(diagnostics.scan_ns);
            total_finalize_ns = total_finalize_ns.saturating_add(diagnostics.finalize_ns);
            run_count = run_count.saturating_add(diagnostics.run_count);
            zero_overlap_run_count =
                zero_overlap_run_count.saturating_add(diagnostics.zero_overlap_run_count);
            single_overlap_run_count =
                single_overlap_run_count.saturating_add(diagnostics.single_overlap_run_count);
            multi_overlap_run_count =
                multi_overlap_run_count.saturating_add(diagnostics.multi_overlap_run_count);
            union_count = union_count.saturating_add(diagnostics.union_count);
            scan_counters.previous_index_advance_count = scan_counters
                .previous_index_advance_count
                .saturating_add(diagnostics.previous_index_advance_count);
            scan_counters.overlap_scan_iteration_count = scan_counters
                .overlap_scan_iteration_count
                .saturating_add(diagnostics.overlap_scan_iteration_count);
            scan_counters.root_find_count = scan_counters
                .root_find_count
                .saturating_add(diagnostics.root_find_count);
            scan_counters.root_canonical_hit_count = scan_counters
                .root_canonical_hit_count
                .saturating_add(diagnostics.root_canonical_hit_count);
            scan_counters.root_full_walk_count = scan_counters
                .root_full_walk_count
                .saturating_add(diagnostics.root_full_walk_count);
            scan_counters.union_attempt_count = scan_counters
                .union_attempt_count
                .saturating_add(diagnostics.union_attempt_count);
            scan_counters.parent_rewrite_count = scan_counters
                .parent_rewrite_count
                .saturating_add(diagnostics.parent_rewrite_count);
            row_scan_ns = row_scan_ns.saturating_add(diagnostics.row_scan_ns);
            run_emit_ns = run_emit_ns.saturating_add(diagnostics.run_emit_ns);
            overlap_resolve_ns = overlap_resolve_ns.saturating_add(diagnostics.overlap_resolve_ns);
            component_stat_update_ns =
                component_stat_update_ns.saturating_add(diagnostics.component_stat_update_ns);
            outputs.push(output);
        }

        let merge_start = Instant::now();
        self.components.items.clear();
        let component_count: usize = outputs.iter().map(|output| output.components.len()).sum();
        self.parent_labels.clear();
        self.parent_labels
            .resize(component_count.saturating_add(1), 0);
        for (label, parent) in self.parent_labels.iter_mut().enumerate() {
            *parent = label as u32;
        }

        for pair in outputs.windows(2) {
            let upper = &pair[0];
            let lower = &pair[1];
            if upper
                .last_boundary_runs
                .first()
                .zip(lower.first_boundary_runs.first())
                .is_some_and(|(upper_run, lower_run)| upper_run.y.saturating_add(1) != lower_run.y)
            {
                continue;
            }
            let upper_offset = upper.component_offset;
            let lower_offset = lower.component_offset;
            let mut lower_index = 0usize;
            for upper_run in &upper.last_boundary_runs {
                let skip_before_x = match self.connectivity {
                    Connectivity::Four => upper_run.start_x,
                    Connectivity::Eight => upper_run.start_x.saturating_sub(1),
                };
                let break_after_x = match self.connectivity {
                    Connectivity::Four => upper_run.end_x,
                    Connectivity::Eight => upper_run.end_x.saturating_add(1),
                };
                while lower
                    .first_boundary_runs
                    .get(lower_index)
                    .is_some_and(|lower_run| lower_run.end_x < skip_before_x)
                {
                    lower_index += 1;
                }
                let mut scan = lower_index;
                while let Some(lower_run) = lower.first_boundary_runs.get(scan).copied() {
                    if lower_run.start_x > break_after_x {
                        break;
                    }
                    if upper_run.overlaps_or_touches(lower_run, self.connectivity) {
                        union_labels(
                            &mut self.parent_labels,
                            upper_offset.saturating_add(upper_run.local_label),
                            lower_offset.saturating_add(lower_run.local_label),
                        );
                        union_count = union_count.saturating_add(1);
                    }
                    scan += 1;
                }
            }
        }

        self.final_labels.clear();
        self.final_labels
            .resize(component_count.saturating_add(1), 0);
        let mut next_final_label = 1u32;
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let mut filter_ns = 0u128;
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let filter_ns = 0u128;
        for output in outputs {
            for local in output.components {
                let flat_label = output.component_offset.saturating_add(local.local_label);
                let root = find_label(&mut self.parent_labels, flat_label) as usize;
                let final_label = if self.final_labels[root] == 0 {
                    let label = next_final_label;
                    next_final_label = next_final_label.saturating_add(1);
                    self.final_labels[root] = label;
                    self.components.items.push(Component {
                        label,
                        area: 0,
                        min_x: u32::MAX,
                        min_y: u32::MAX,
                        max_x: 0,
                        max_y: 0,
                    });
                    label
                } else {
                    self.final_labels[root]
                };
                let output_index = final_label.saturating_sub(1) as usize;
                let component = &mut self.components.items[output_index];
                component.label = final_label;
                component.area = component.area.saturating_add(local.component.area);
                component.min_x = component.min_x.min(local.component.min_x);
                component.min_y = component.min_y.min(local.component.min_y);
                component.max_x = component.max_x.max(local.component.max_x);
                component.max_y = component.max_y.max(local.component.max_y);
            }
        }
        let merged_component_count = self.components.items.len();

        if let Some(filter) = filter {
            #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
            let filter_start = Instant::now();
            self.components
                .items
                .retain(|component| component_matches_filter(*component, filter));
            #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
            {
                filter_ns = filter_start.elapsed().as_nanos();
            }
        }
        let merge_ns = merge_start.elapsed().as_nanos();

        self.width = width;
        self.height = height;
        self.origin_x = 0;
        self.origin_y = 0;
        self.labels.clear();
        self.diagnostics = ConnectedComponentsDiagnostics {
            component_count: merged_component_count,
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
            scan_ns: total_scan_ns,
            finalize_ns: total_finalize_ns.saturating_add(merge_ns),
            row_scan_ns,
            run_emit_ns,
            overlap_resolve_ns,
            component_stat_update_ns,
            filter_ns,
            final_compact_ns: total_finalize_ns
                .saturating_add(merge_ns)
                .saturating_sub(filter_ns),
        };
        Ok(&self.components)
    }
}
