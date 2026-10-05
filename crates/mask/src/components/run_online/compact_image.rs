use super::super::*;

impl ConnectedComponents {
    pub(in crate::components) fn apply_compact_run_image_without_label_image_online_with_filter(
        &mut self,
        run_image: &CompactRunImage,
        filter: Option<ComponentFilterConfig>,
    ) -> EidosResult<&Components> {
        let width = run_image.width() as usize;
        let height = run_image.height() as usize;
        self.prepare_run_length_state(width, height, 0, 0, false)?;
        self.compact_parent_labels.push(0);
        self.compact_parent_labels.reserve(run_image.runs.len());
        self.provisional_components.clear();
        self.provisional_components
            .reserve(run_image.runs.len().min(8192));
        self.provisional_components
            .push(ProvisionalComponent::default());
        let mut next_label = 1u32;
        let mut run_count = 0usize;
        #[cfg(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        ))]
        let mut zero_overlap_run_count = 0usize;
        #[cfg(not(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        )))]
        let zero_overlap_run_count = 0usize;
        #[cfg(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        ))]
        let mut single_overlap_run_count = 0usize;
        #[cfg(not(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        )))]
        let single_overlap_run_count = 0usize;
        #[cfg(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        ))]
        let mut multi_overlap_run_count = 0usize;
        #[cfg(not(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        )))]
        let multi_overlap_run_count = 0usize;
        #[cfg(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        ))]
        let mut union_count = 0usize;
        #[cfg(not(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        )))]
        let union_count = 0usize;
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
            for row_run in run_image.row_runs(y as u32).iter().copied() {
                debug_assert!(u32::from(row_run.end_x) <= run_image.width());
                debug_assert!(!row_run.is_empty());
                if next_label > u16::MAX as u32 {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "compact run CCL exceeded u16 provisional label capacity",
                    });
                }
                let mut run = CompactComponentRun {
                    start_x: row_run.start_x,
                    end_x: row_run.end_x.saturating_sub(1),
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
                {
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
