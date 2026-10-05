use super::super::*;

impl ConnectedComponents {
    pub(in crate::components) fn apply_run_image_with_label_policy(
        &mut self,
        run_image: &RunImage,
        write_label_image: bool,
    ) -> EidosResult<&Components> {
        let width = run_image.width() as usize;
        let height = run_image.height() as usize;
        self.prepare_run_length_state(width, height, 0, 0, write_label_image)?;
        self.parent_labels.push(0);
        let mut next_label = 1u32;
        let scan_start = Instant::now();

        for y in 0..height {
            self.current_runs.clear();
            let mut previous_index = 0usize;
            for binary_run in run_image.row_runs(y as u32).iter().copied() {
                debug_assert!(binary_run.end_x <= run_image.width());
                debug_assert!(!binary_run.is_empty());
                let label = next_label;
                next_label = next_label.saturating_add(1);
                self.parent_labels.push(label);
                let run = ComponentRun {
                    y: y as u16,
                    start_x: binary_run.start_x as u16,
                    end_x: binary_run.end_x.saturating_sub(1) as u16,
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

        self.finalize_run_components(width, next_label, 0, 0, write_label_image, scan_ns)
    }

    pub(in crate::components) fn apply_run_image_without_label_image_online_with_filter(
        &mut self,
        run_image: &RunImage,
        filter: Option<ComponentFilterConfig>,
    ) -> EidosResult<&Components> {
        let width = run_image.width() as usize;
        let height = run_image.height() as usize;
        self.prepare_run_length_state(width, height, 0, 0, false)?;
        self.compact_parent_labels.push(0);
        self.compact_parent_labels.reserve(run_image.runs.len());
        self.compact_previous_runs.reserve(width.div_ceil(2));
        self.compact_current_runs.reserve(width.div_ceil(2));
        self.provisional_components.clear();
        self.provisional_components
            .reserve(run_image.runs.len().min(8192));
        self.provisional_components
            .push(ProvisionalComponent::default());
        let mut next_label = 1u32;
        let mut run_count = 0usize;
        #[cfg_attr(not(feature = "ccl-run-counters"), allow(unused_mut))]
        let mut zero_overlap_run_count = 0usize;
        #[cfg_attr(not(feature = "ccl-run-counters"), allow(unused_mut))]
        let mut single_overlap_run_count = 0usize;
        #[cfg_attr(not(feature = "ccl-run-counters"), allow(unused_mut))]
        let mut multi_overlap_run_count = 0usize;
        #[cfg_attr(not(feature = "ccl-run-counters"), allow(unused_mut))]
        let mut union_count = 0usize;
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let row_scan_ns = 0u128;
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
        for y in 0..height {
            self.compact_current_runs.clear();
            let mut previous_index = 0usize;
            for binary_run in run_image.row_runs(y as u32).iter().copied() {
                debug_assert!(binary_run.end_x <= run_image.width());
                debug_assert!(!binary_run.is_empty());
                if next_label > u16::MAX as u32 {
                    self.apply_run_image_with_label_policy(run_image, false)?;
                    if let Some(filter) = filter {
                        self.components
                            .items
                            .retain(|component| component_matches_filter(*component, filter));
                    }
                    return Ok(&self.components);
                }
                let mut run = CompactComponentRun {
                    start_x: binary_run.start_x as u16,
                    end_x: binary_run.end_x.saturating_sub(1) as u16,
                    label: 0,
                };
                #[cfg(not(any(
                    feature = "ccl-run-counters",
                    feature = "ccl-root-hit-diagnostics",
                    all(feature = "metrics", feature = "ccl-substage-timing")
                )))]
                {
                    if self.connectivity == Connectivity::Four {
                        assign_compact_run_label_four_with_components_fast_no_count(
                            &mut run,
                            y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                        );
                    } else {
                        let _ = assign_compact_run_label_with_components(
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
                        );
                    }
                }
                #[cfg(any(
                    feature = "ccl-run-counters",
                    feature = "ccl-root-hit-diagnostics",
                    all(feature = "metrics", feature = "ccl-substage-timing")
                ))]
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
                #[cfg(feature = "ccl-run-counters")]
                match overlap {
                    CompactRunOverlap::Zero => {
                        zero_overlap_run_count = zero_overlap_run_count.saturating_add(1);
                    }
                    CompactRunOverlap::Single => {
                        single_overlap_run_count = single_overlap_run_count.saturating_add(1);
                    }
                    CompactRunOverlap::Multi { unions } => {
                        multi_overlap_run_count = multi_overlap_run_count.saturating_add(1);
                        union_count = union_count.saturating_add(unions);
                    }
                }
                #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                let run_emit_start = Instant::now();
                push_compact_component_run_reserved(&mut self.compact_current_runs, run);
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
                min_x: provisional.min_x as u32,
                min_y: provisional.min_y as u32,
                max_x: provisional.max_x as u32,
                max_y: provisional.max_y as u32,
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

    pub(in crate::components) fn apply_sorted_binary_runs_without_label_image_online_with_filter<
        I,
    >(
        &mut self,
        width: usize,
        height: usize,
        runs: I,
        run_count_hint: usize,
        filter: Option<ComponentFilterConfig>,
    ) -> EidosResult<&Components>
    where
        I: IntoIterator<Item = BinaryRun>,
    {
        self.prepare_run_length_state(width, height, 0, 0, false)?;
        self.compact_parent_labels.push(0);
        self.compact_parent_labels.reserve(run_count_hint);
        self.compact_previous_runs.reserve(width.div_ceil(2));
        self.compact_current_runs.reserve(width.div_ceil(2));
        self.provisional_components.clear();
        self.provisional_components
            .reserve(run_count_hint.min(8192));
        self.provisional_components
            .push(ProvisionalComponent::default());
        let mut next_label = 1u32;
        let mut run_count = 0usize;
        #[cfg_attr(not(feature = "ccl-run-counters"), allow(unused_mut))]
        let mut zero_overlap_run_count = 0usize;
        #[cfg_attr(not(feature = "ccl-run-counters"), allow(unused_mut))]
        let mut single_overlap_run_count = 0usize;
        #[cfg_attr(not(feature = "ccl-run-counters"), allow(unused_mut))]
        let mut multi_overlap_run_count = 0usize;
        #[cfg_attr(not(feature = "ccl-run-counters"), allow(unused_mut))]
        let mut union_count = 0usize;
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let row_scan_ns = 0u128;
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
        let mut runs = runs.into_iter();
        let mut next_binary_run = runs.next();
        for y in 0..height {
            self.compact_current_runs.clear();
            let mut previous_index = 0usize;
            while let Some(binary_run) = next_binary_run {
                if binary_run.y as usize != y {
                    break;
                }
                debug_assert!(binary_run.end_x <= width as u32);
                debug_assert!(!binary_run.is_empty());
                if next_label > u16::MAX as u32 {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "sorted binary run CCL exceeded compact label capacity",
                    });
                }
                let mut run = CompactComponentRun {
                    start_x: binary_run.start_x as u16,
                    end_x: binary_run.end_x.saturating_sub(1) as u16,
                    label: 0,
                };
                #[cfg(not(any(
                    feature = "ccl-run-counters",
                    feature = "ccl-root-hit-diagnostics",
                    all(feature = "metrics", feature = "ccl-substage-timing")
                )))]
                {
                    if self.connectivity == Connectivity::Four {
                        assign_compact_run_label_four_with_components_fast_no_count(
                            &mut run,
                            y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                        );
                    } else {
                        let _ = assign_compact_run_label_with_components(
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
                        );
                    }
                }
                #[cfg(any(
                    feature = "ccl-run-counters",
                    feature = "ccl-root-hit-diagnostics",
                    all(feature = "metrics", feature = "ccl-substage-timing")
                ))]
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
                #[cfg(feature = "ccl-run-counters")]
                match overlap {
                    CompactRunOverlap::Zero => {
                        zero_overlap_run_count = zero_overlap_run_count.saturating_add(1);
                    }
                    CompactRunOverlap::Single => {
                        single_overlap_run_count = single_overlap_run_count.saturating_add(1);
                    }
                    CompactRunOverlap::Multi { unions } => {
                        multi_overlap_run_count = multi_overlap_run_count.saturating_add(1);
                        union_count = union_count.saturating_add(unions);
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
                next_binary_run = runs.next();
            }
            core::mem::swap(
                &mut self.compact_previous_runs,
                &mut self.compact_current_runs,
            );
        }
        debug_assert!(next_binary_run.is_none());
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
                min_x: provisional.min_x as u32,
                min_y: provisional.min_y as u32,
                max_x: provisional.max_x as u32,
                max_y: provisional.max_y as u32,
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
}
