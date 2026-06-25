use super::*;

impl ConnectedComponents {
    pub(in crate::components) fn apply_bitmask_without_label_image_online_with_filter(
        &mut self,
        bitmask: &BitMaskImage,
        filter: Option<ComponentFilterConfig>,
    ) -> EidosResult<&Components> {
        let width = bitmask.width() as usize;
        let height = bitmask.height() as usize;
        self.prepare_run_length_state(width, height, 0, 0, false)?;
        self.compact_parent_labels.push(0);
        let estimated_runs = width.saturating_mul(height).saturating_div(64).min(8192);
        self.compact_parent_labels.reserve(estimated_runs);
        self.compact_previous_runs.reserve(width.div_ceil(2));
        self.compact_current_runs.reserve(width.div_ceil(2));
        self.provisional_components.clear();
        self.provisional_components.reserve(estimated_runs);
        self.provisional_components
            .push(ProvisionalComponent::default());
        let mut next_label = 1u32;
        let mut run_count = 0usize;
        let mut zero_overlap_run_count = 0usize;
        let mut single_overlap_run_count = 0usize;
        let mut multi_overlap_run_count = 0usize;
        let mut union_count = 0usize;
        let mut scan_timings = CclScanTimings::default();
        let mut scan_counters = CclScanCounters::default();
        let row_scan_ns = 0u128;
        let run_emit_ns = 0u128;
        let filter_ns = 0u128;
        let scan_start = Instant::now();
        let full_word_rows = (width & 63) == 0;

        for y in 0..height {
            self.compact_current_runs.clear();
            let mut previous_index = 0usize;
            let mut x = 0usize;
            let words = bitmask.row_words(y as u32);
            while let Some((start_x, end_exclusive)) = if full_word_rows {
                next_bitmask_foreground_run_full_words(words, width, x)
            } else {
                next_bitmask_foreground_run(words, width, x)
            } {
                x = end_exclusive;
                if next_label > u16::MAX as u32 {
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "bitmask CCL exceeded u16 provisional label capacity",
                    });
                }
                let mut run = CompactComponentRun {
                    start_x: start_x as u16,
                    end_x: end_exclusive.saturating_sub(1) as u16,
                    label: 0,
                };
                let overlap = if self.connectivity == Connectivity::Four {
                    #[cfg(not(any(
                        feature = "ccl-run-counters",
                        feature = "ccl-root-hit-diagnostics",
                        all(feature = "metrics", feature = "ccl-substage-timing")
                    )))]
                    {
                        assign_compact_run_label_four_with_components_fast(
                            &mut run,
                            y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                        )
                    }
                    #[cfg(any(
                        feature = "ccl-run-counters",
                        feature = "ccl-root-hit-diagnostics",
                        all(feature = "metrics", feature = "ccl-substage-timing")
                    ))]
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
                    CompactRunOverlap::Zero => increment_ccl_counter!(zero_overlap_run_count),
                    CompactRunOverlap::Single => increment_ccl_counter!(single_overlap_run_count),
                    CompactRunOverlap::Multi { unions } => {
                        increment_ccl_counter!(multi_overlap_run_count);
                        add_ccl_counter!(union_count, unions);
                    }
                }
                self.compact_current_runs.push(run);
                run_count = run_count.saturating_add(1);
            }
            std::mem::swap(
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
                continue;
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
