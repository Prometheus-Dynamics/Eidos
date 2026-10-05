use super::super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl ConnectedComponents {
    pub(in crate::components) fn apply_compact_run_bands_without_label_image_online_with_filter<
        'a,
        I,
    >(
        &mut self,
        width: usize,
        height: usize,
        bands: I,
        run_count_hint: usize,
        filter: Option<ComponentFilterConfig>,
    ) -> EidosResult<&Components>
    where
        I: IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        #[cfg(not(any(
            feature = "ccl-run-counters",
            feature = "ccl-root-hit-diagnostics",
            all(feature = "metrics", feature = "ccl-substage-timing")
        )))]
        if self.connectivity == Connectivity::Four && run_count_hint < u16::MAX as usize {
            return self
                .apply_compact_run_bands_four_label_safe_fast_without_label_image_with_filter(
                    width,
                    height,
                    bands,
                    run_count_hint,
                    filter,
                );
        }

        self.prepare_run_length_state(width, height, 0, 0, false)?;
        self.compact_parent_labels.push(0);
        self.compact_parent_labels.reserve(run_count_hint);
        self.provisional_components.clear();
        self.provisional_components
            .reserve(run_count_hint.min(8192));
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
        let mut previous_row_end = 0usize;
        let connectivity = self.connectivity;
        let four_connected = connectivity == Connectivity::Four;
        let prepared_filter = filter.map(PreparedComponentFilter::new);
        self.compact_previous_runs.reserve(width.div_ceil(2));
        self.compact_current_runs.reserve(width.div_ceil(2));

        for (row_start, run_image) in bands {
            if run_image.width() as usize != width
                || row_start < previous_row_end
                || row_start.saturating_add(run_image.height() as usize) > height
            {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "compact run band dimensions are not compatible",
                });
            }
            if row_start > previous_row_end {
                self.compact_previous_runs.clear();
            }
            let row_offsets = run_image.row_offsets();
            let row_runs = run_image.runs();
            for local_y in 0..run_image.height() as usize {
                let y = row_start + local_y;
                self.compact_current_runs.clear();
                let mut previous_index = 0usize;
                let current_start = row_offsets[local_y];
                let current_end = row_offsets[local_y + 1];
                run_count += current_end - current_start;
                #[cfg(not(any(
                    feature = "ccl-run-counters",
                    feature = "ccl-root-hit-diagnostics",
                    all(feature = "metrics", feature = "ccl-substage-timing")
                )))]
                if four_connected && self.compact_previous_runs.is_empty() {
                    for row_run in row_runs[current_start..current_end].iter().copied() {
                        debug_assert!(u32::from(row_run.end_x) <= run_image.width());
                        debug_assert!(!row_run.is_empty());
                        if next_label > u16::MAX as u32 {
                            return Err(EidosError::InvalidFrameDescriptor {
                                reason: "compact run band CCL exceeded u16 provisional label capacity",
                            });
                        }
                        let start_x = row_run.start_x;
                        let end_x = row_run.end_x.saturating_sub(1);
                        let label = allocate_compact_component_label_fast(
                            start_x,
                            end_x,
                            y as u16,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                        );
                        push_compact_component_run_unchecked(
                            &mut self.compact_current_runs,
                            CompactComponentRun {
                                start_x,
                                end_x,
                                label,
                            },
                        );
                    }
                    core::mem::swap(
                        &mut self.compact_previous_runs,
                        &mut self.compact_current_runs,
                    );
                    continue;
                }
                for row_run in row_runs[current_start..current_end].iter().copied() {
                    debug_assert!(u32::from(row_run.end_x) <= run_image.width());
                    debug_assert!(!row_run.is_empty());
                    let start_x = row_run.start_x;
                    let end_x = row_run.end_x.saturating_sub(1);
                    if next_label > u16::MAX as u32 {
                        return Err(EidosError::InvalidFrameDescriptor {
                            reason: "compact run band CCL exceeded u16 provisional label capacity",
                        });
                    }
                    #[cfg(not(any(
                        feature = "ccl-run-counters",
                        feature = "ccl-root-hit-diagnostics",
                        all(feature = "metrics", feature = "ccl-substage-timing")
                    )))]
                    if four_connected {
                        let label = assign_compact_run_bounds_four_with_components_fast_no_count(
                            start_x,
                            end_x,
                            y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                        );
                        push_compact_component_run_unchecked(
                            &mut self.compact_current_runs,
                            CompactComponentRun {
                                start_x,
                                end_x,
                                label,
                            },
                        );
                        continue;
                    }
                    let mut run = CompactComponentRun {
                        start_x,
                        end_x,
                        label: 0,
                    };
                    #[cfg(not(any(
                        feature = "ccl-run-counters",
                        feature = "ccl-root-hit-diagnostics",
                        all(feature = "metrics", feature = "ccl-substage-timing")
                    )))]
                    {
                        let _ = assign_compact_run_label_with_components(
                            connectivity,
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
                    #[cfg(any(
                        feature = "ccl-run-counters",
                        feature = "ccl-root-hit-diagnostics",
                        all(feature = "metrics", feature = "ccl-substage-timing")
                    ))]
                    {
                        let overlap = if four_connected {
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
                                connectivity,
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
                    push_compact_component_run_unchecked(&mut self.compact_current_runs, run);
                    #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
                    {
                        run_emit_ns =
                            run_emit_ns.saturating_add(run_emit_start.elapsed().as_nanos());
                    }
                }
                core::mem::swap(
                    &mut self.compact_previous_runs,
                    &mut self.compact_current_runs,
                );
            }
            previous_row_end = row_start + run_image.height() as usize;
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
            if prepared_filter.is_some_and(|filter| {
                !filter.matches_stats(
                    provisional.area,
                    provisional.min_x as u32,
                    provisional.min_y as u32,
                    provisional.max_x as u32,
                    provisional.max_y as u32,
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

    #[cfg(not(any(
        feature = "ccl-run-counters",
        feature = "ccl-root-hit-diagnostics",
        all(feature = "metrics", feature = "ccl-substage-timing")
    )))]
    pub(in crate::components) fn apply_compact_run_bands_four_label_safe_fast_without_label_image_with_filter<
        'a,
        I,
    >(
        &mut self,
        width: usize,
        height: usize,
        bands: I,
        run_count_hint: usize,
        filter: Option<ComponentFilterConfig>,
    ) -> EidosResult<&Components>
    where
        I: IntoIterator<Item = (usize, &'a CompactRunImage)>,
    {
        debug_assert_eq!(self.connectivity, Connectivity::Four);
        debug_assert!(run_count_hint < u16::MAX as usize);
        self.prepare_run_length_state(width, height, 0, 0, false)?;
        self.compact_parent_labels.push(0);
        self.compact_parent_labels.reserve(run_count_hint);
        self.provisional_components.clear();
        self.provisional_components
            .reserve(run_count_hint.min(8192));
        self.provisional_components
            .push(ProvisionalComponent::default());

        self.compact_previous_runs.reserve(width.div_ceil(2));
        self.compact_current_runs.reserve(width.div_ceil(2));

        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let scan_start = Instant::now();
        let mut next_label = 1u32;
        let mut run_count = 0usize;
        let mut previous_row_end = 0usize;

        for (row_start, run_image) in bands {
            if run_image.width() as usize != width
                || row_start < previous_row_end
                || row_start.saturating_add(run_image.height() as usize) > height
            {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "compact run band dimensions are not compatible",
                });
            }
            if row_start > previous_row_end {
                self.compact_previous_runs.clear();
            }
            let row_offsets = run_image.row_offsets();
            let row_runs = run_image.runs();
            for local_y in 0..run_image.height() as usize {
                let y = row_start + local_y;
                self.compact_current_runs.clear();
                let current_start = row_offsets[local_y];
                let current_end = row_offsets[local_y + 1];
                run_count += current_end - current_start;
                if current_start == current_end {
                    self.compact_previous_runs.clear();
                    continue;
                }
                if self.compact_previous_runs.is_empty() {
                    for row_run in row_runs[current_start..current_end].iter().copied() {
                        debug_assert!(u32::from(row_run.end_x) <= run_image.width());
                        debug_assert!(!row_run.is_empty());
                        let start_x = row_run.start_x;
                        let end_x = row_run.end_x.saturating_sub(1);
                        let label = allocate_compact_component_label_fast(
                            start_x,
                            end_x,
                            y as u16,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                        );
                        push_compact_component_run_unchecked(
                            &mut self.compact_current_runs,
                            CompactComponentRun {
                                start_x,
                                end_x,
                                label,
                            },
                        );
                    }
                } else {
                    let mut previous_index = 0usize;
                    for row_run in row_runs[current_start..current_end].iter().copied() {
                        debug_assert!(u32::from(row_run.end_x) <= run_image.width());
                        debug_assert!(!row_run.is_empty());
                        let start_x = row_run.start_x;
                        let end_x = row_run.end_x.saturating_sub(1);
                        let label = assign_compact_run_bounds_four_with_components_fast_no_count(
                            start_x,
                            end_x,
                            y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                        );
                        push_compact_component_run_unchecked(
                            &mut self.compact_current_runs,
                            CompactComponentRun {
                                start_x,
                                end_x,
                                label,
                            },
                        );
                    }
                }
                core::mem::swap(
                    &mut self.compact_previous_runs,
                    &mut self.compact_current_runs,
                );
            }
            previous_row_end = row_start + run_image.height() as usize;
        }
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let scan_ns = scan_start.elapsed().as_nanos();
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let scan_ns = 0;

        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let finalize_start = Instant::now();
        let mut total_component_count = 0usize;
        self.components.items.clear();
        if let Some(filter) = filter {
            let mut next_final_label = 1u32;
            for provisional in self.provisional_components.iter().skip(1) {
                if provisional.area == 0 {
                    continue;
                }
                total_component_count = total_component_count.saturating_add(1);
                if !component_stats_match_filter(
                    provisional.area,
                    u32::from(provisional.min_x),
                    u32::from(provisional.min_y),
                    u32::from(provisional.max_x),
                    u32::from(provisional.max_y),
                    filter,
                ) {
                    continue;
                }
                self.components.items.push(Component {
                    label: next_final_label,
                    area: provisional.area,
                    min_x: provisional.min_x as u32,
                    min_y: provisional.min_y as u32,
                    max_x: provisional.max_x as u32,
                    max_y: provisional.max_y as u32,
                });
                next_final_label += 1;
            }
        } else {
            let mut next_final_label = 1u32;
            for provisional in self.provisional_components.iter().skip(1) {
                if provisional.area == 0 {
                    continue;
                }
                total_component_count = total_component_count.saturating_add(1);
                self.components.items.push(Component {
                    label: next_final_label,
                    area: provisional.area,
                    min_x: provisional.min_x as u32,
                    min_y: provisional.min_y as u32,
                    max_x: provisional.max_x as u32,
                    max_y: provisional.max_y as u32,
                });
                next_final_label += 1;
            }
        }
        #[cfg(all(feature = "metrics", feature = "ccl-substage-timing"))]
        let finalize_ns = finalize_start.elapsed().as_nanos();
        #[cfg(not(all(feature = "metrics", feature = "ccl-substage-timing")))]
        let finalize_ns = 0;

        self.diagnostics = ConnectedComponentsDiagnostics {
            component_count: total_component_count,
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
            label_width_bits: 32,
            label_bytes: 0,
            scan_ns,
            finalize_ns,
            row_scan_ns: 0,
            run_emit_ns: 0,
            overlap_resolve_ns: 0,
            component_stat_update_ns: 0,
            filter_ns: 0,
            final_compact_ns: finalize_ns,
        };
        Ok(&self.components)
    }

    pub fn apply_run_length_banded_without_label_image_with_component_filter(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
        requested_bands: usize,
        filter: Option<ComponentFilterConfig>,
    ) -> EidosResult<&Components> {
        self.measure_labeling(args.mask, None, |this| {
            this.label_run_length_bands(args, requested_bands, filter)
        })
    }

    /// Labels the mask band by band (serially) and merges the band seams.
    fn label_run_length_bands(
        &mut self,
        args: ConnectedComponentsArgs<'_>,
        requested_bands: usize,
        filter: Option<ComponentFilterConfig>,
    ) -> EidosResult<()> {
        let (rows, width, height) = full_mask_rows(args.mask)?;
        let plan = CclBandPlan::new(width as u32, height as u32, requested_bands);
        if plan.bands.len() <= 1 {
            self.apply_run_length_rows_without_label_image_online_with_filter(
                &rows, width, height, 0, 0, filter,
            )?;
            return Ok(());
        }

        let mut outputs = Vec::with_capacity(plan.bands.len());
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

        for band in plan.bands.iter().copied() {
            let mut output = self.collect_run_length_band_without_label_image(
                &rows,
                width,
                band,
                0,
                band.start_y,
            )?;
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
        Ok(())
    }
}
