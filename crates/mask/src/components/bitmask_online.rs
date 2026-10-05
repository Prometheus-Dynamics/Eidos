use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl ConnectedComponents {
    pub(in crate::components) fn apply_bitmask_without_label_image_online_with_filter<
        const RETAIN_RUNS: bool,
        const TRACK_COMPONENTS: bool,
        const TRACK_ROOT_AREAS: bool,
        const UNION_AWARE_ROOT_AREAS: bool,
        const BIRTH_AREA_SLOTS: bool,
    >(
        &mut self,
        bitmask: &BitMaskImage,
        filter: Option<ComponentFilterConfig>,
        run_merge_gap: usize,
        output_y_offset: usize,
        mut retained_runs: Option<&mut Vec<crate::ComponentRunRecord>>,
        mut retained_row_offsets: Option<&mut Vec<usize>>,
        mut retained_parent: Option<&mut Vec<usize>>,
        mut retained_root_areas: Option<&mut Vec<usize>>,
    ) -> EidosResult<&Components> {
        if run_merge_gap > 2 {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "bitmask CCL run merge gap exceeds the supported production gap",
            });
        }
        let width = bitmask.width() as usize;
        let height = bitmask.height() as usize;
        if output_y_offset.saturating_add(height) > u16::MAX as usize {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "bitmask CCL output rows exceed u16 coordinates",
            });
        }
        self.prepare_run_length_state(width, height, 0, 0, false)?;
        self.compact_parent_labels.push(0);
        let estimated_runs = width.saturating_mul(height).saturating_div(64).min(8192);
        self.compact_parent_labels.reserve(estimated_runs);
        self.compact_previous_runs.reserve(width.div_ceil(2));
        self.compact_current_runs.reserve(width.div_ceil(2));
        self.provisional_components.clear();
        if TRACK_COMPONENTS {
            self.provisional_components.reserve(estimated_runs);
            self.provisional_components
                .push(ProvisionalComponent::default());
        }
        if RETAIN_RUNS {
            let runs = retained_runs
                .as_deref_mut()
                .expect("retained bitmask CCL runs are required");
            runs.clear();
            runs.reserve(estimated_runs);
            let row_offsets = retained_row_offsets
                .as_deref_mut()
                .expect("retained bitmask CCL row offsets are required");
            row_offsets.clear();
            row_offsets.resize(height.saturating_add(1), 0);
            retained_parent
                .as_deref_mut()
                .expect("retained bitmask CCL parent labels are required")
                .clear();
        }
        if TRACK_ROOT_AREAS {
            let root_areas = retained_root_areas
                .as_deref_mut()
                .expect("retained bitmask CCL root areas are required");
            root_areas.clear();
            if !UNION_AWARE_ROOT_AREAS {
                root_areas.push(0);
            }
        }
        let mut next_label = 1u32;
        let mut run_count = 0usize;
        #[allow(unused_mut)]
        let mut identical_row_count = 0usize;
        #[allow(unused_mut)]
        let mut identical_row_run_count = 0usize;
        let mut zero_overlap_run_count = 0usize;
        let mut single_overlap_run_count = 0usize;
        let mut multi_overlap_run_count = 0usize;
        let mut union_count = 0usize;
        #[allow(unused_mut)]
        let mut scan_timings = CclScanTimings::default();
        #[allow(unused_mut)]
        let mut scan_counters = CclScanCounters::default();
        let row_scan_ns = 0u128;
        let run_emit_ns = 0u128;
        let filter_ns = 0u128;
        let scan_start = Instant::now();
        let full_word_rows = (width & 63) == 0;

        for y in 0..height {
            if RETAIN_RUNS {
                retained_row_offsets
                    .as_deref_mut()
                    .expect("retained bitmask CCL row offsets are required")[y] = retained_runs
                    .as_deref()
                    .expect("retained bitmask CCL runs are required")
                    .len();
            }
            self.compact_current_runs.clear();
            let mut previous_index = 0usize;
            let mut x = 0usize;
            let words = bitmask.row_words(y as u32);
            while let Some((start_x, mut end_exclusive)) = if full_word_rows {
                next_bitmask_foreground_run_full_words(words, width, x)
            } else {
                next_bitmask_foreground_run(words, width, x)
            } {
                if run_merge_gap != 0 {
                    loop {
                        let next_start = (1..=run_merge_gap)
                            .map(|offset| end_exclusive.saturating_add(offset))
                            .find(|next| {
                                *next < width && ((words[*next >> 6] >> (*next & 63)) & 1) != 0
                            });
                        let Some(next_start) = next_start else {
                            break;
                        };
                        end_exclusive = if full_word_rows {
                            next_bitmask_foreground_run_full_words(words, width, next_start)
                        } else {
                            next_bitmask_foreground_run(words, width, next_start)
                        }
                        .expect("set bridge target must begin a foreground run")
                        .1;
                    }
                }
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
                let overlap = if UNION_AWARE_ROOT_AREAS {
                    debug_assert!(!TRACK_COMPONENTS && TRACK_ROOT_AREAS);
                    assign_compact_run_label_eight_fast_with_root_areas(
                        &mut run,
                        &self.compact_previous_runs,
                        &mut previous_index,
                        &mut self.compact_parent_labels,
                        retained_root_areas
                            .as_deref_mut()
                            .expect("retained bitmask CCL root areas are required"),
                        &mut next_label,
                    )
                } else if !TRACK_COMPONENTS {
                    debug_assert_eq!(self.connectivity, Connectivity::Eight);
                    #[cfg(feature = "ccl-run-counters")]
                    {
                        assign_compact_run_label_eight_fast_no_components_counted(
                            &mut run,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut next_label,
                            &mut scan_counters,
                        )
                    }
                    #[cfg(not(feature = "ccl-run-counters"))]
                    {
                        assign_compact_run_label_eight_fast_no_components(
                            &mut run,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut next_label,
                        )
                    }
                } else if self.connectivity == Connectivity::Four {
                    #[cfg(not(any(
                        feature = "ccl-run-counters",
                        feature = "ccl-root-hit-diagnostics",
                        all(feature = "metrics", feature = "ccl-substage-timing")
                    )))]
                    {
                        assign_compact_run_label_four_with_components_fast(
                            &mut run,
                            y.saturating_add(output_y_offset) as u16,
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
                        y.saturating_add(output_y_offset) as u16,
                        &self.compact_previous_runs,
                        &mut previous_index,
                        &mut self.compact_parent_labels,
                        &mut self.provisional_components,
                        &mut next_label,
                        &mut scan_timings,
                        &mut scan_counters,
                    )
                } else {
                    #[cfg(not(any(
                        feature = "ccl-run-counters",
                        feature = "ccl-root-hit-diagnostics",
                        all(feature = "metrics", feature = "ccl-substage-timing")
                    )))]
                    {
                        assign_compact_run_label_eight_with_components_fast(
                            &mut run,
                            y.saturating_add(output_y_offset) as u16,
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
                    assign_compact_run_label_with_components(
                        self.connectivity,
                        &mut run,
                        y.saturating_add(output_y_offset) as u16,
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
                        if TRACK_ROOT_AREAS && !UNION_AWARE_ROOT_AREAS && BIRTH_AREA_SLOTS {
                            retained_root_areas
                                .as_deref_mut()
                                .expect("retained bitmask CCL root areas are required")
                                .push(0);
                        }
                    }
                    CompactRunOverlap::Single => increment_ccl_counter!(single_overlap_run_count),
                    CompactRunOverlap::Multi { unions } => {
                        increment_ccl_counter!(multi_overlap_run_count);
                        add_ccl_counter!(union_count, unions);
                    }
                }
                if UNION_AWARE_ROOT_AREAS {
                    let root_areas = retained_root_areas
                        .as_deref_mut()
                        .expect("retained bitmask CCL root areas are required");
                    let root_index = run.label as usize - 1;
                    root_areas[root_index] = root_areas[root_index]
                        .saturating_add(end_exclusive.saturating_sub(start_x));
                } else if TRACK_ROOT_AREAS {
                    let root_areas = retained_root_areas
                        .as_deref_mut()
                        .expect("retained bitmask CCL root areas are required");
                    if !BIRTH_AREA_SLOTS {
                        root_areas.resize(self.compact_parent_labels.len(), 0);
                    }
                    debug_assert_eq!(root_areas.len(), self.compact_parent_labels.len());
                    root_areas[run.label as usize] = root_areas[run.label as usize]
                        .saturating_add(end_exclusive.saturating_sub(start_x));
                }
                if RETAIN_RUNS {
                    retained_runs
                        .as_deref_mut()
                        .expect("retained bitmask CCL runs are required")
                        .push(crate::ComponentRunRecord {
                            label: run.label.saturating_sub(1),
                            y: y.saturating_add(output_y_offset) as u16,
                            x0: run.start_x,
                            x1: run.end_x.saturating_add(1),
                        });
                }
                self.compact_current_runs.push(run);
                run_count = run_count.saturating_add(1);
            }
            #[cfg(feature = "ccl-run-counters")]
            if y != 0
                && !self.compact_current_runs.is_empty()
                && self.compact_current_runs.len() == self.compact_previous_runs.len()
                && self
                    .compact_current_runs
                    .iter()
                    .zip(&self.compact_previous_runs)
                    .all(|(current, previous)| {
                        current.start_x == previous.start_x && current.end_x == previous.end_x
                    })
            {
                identical_row_count += 1;
                identical_row_run_count += self.compact_current_runs.len();
            }
            core::mem::swap(
                &mut self.compact_previous_runs,
                &mut self.compact_current_runs,
            );
        }
        if RETAIN_RUNS {
            retained_row_offsets.expect("retained bitmask CCL row offsets are required")[height] =
                retained_runs
                    .as_deref()
                    .expect("retained bitmask CCL runs are required")
                    .len();
            let parent = retained_parent.expect("retained bitmask CCL parent labels are required");
            parent.reserve(self.compact_parent_labels.len().saturating_sub(1));
            for label in 1..self.compact_parent_labels.len() {
                #[cfg(feature = "ccl-run-counters")]
                let root = {
                    scan_counters.root_find_count += 1;
                    find_label_u16_counted(
                        self.compact_parent_labels.as_mut_slice(),
                        label as u16,
                        &mut scan_counters,
                    )
                };
                #[cfg(not(feature = "ccl-run-counters"))]
                let root = find_label_u16_fast_canonical(
                    self.compact_parent_labels.as_mut_slice(),
                    label as u16,
                );
                parent.push(usize::from(root.saturating_sub(1)));
                if TRACK_ROOT_AREAS && !UNION_AWARE_ROOT_AREAS && root as usize != label {
                    let root_areas = retained_root_areas
                        .as_deref_mut()
                        .expect("retained bitmask CCL root areas are required");
                    let area = core::mem::take(&mut root_areas[label]);
                    root_areas[root as usize] = root_areas[root as usize].saturating_add(area);
                }
            }
            if TRACK_ROOT_AREAS && !UNION_AWARE_ROOT_AREAS {
                let root_areas =
                    retained_root_areas.expect("retained bitmask CCL root areas are required");
                root_areas.copy_within(1..self.compact_parent_labels.len(), 0);
                root_areas.truncate(self.compact_parent_labels.len().saturating_sub(1));
            }
        }
        let scan_ns = scan_start.elapsed().as_nanos();

        let finalize_start = Instant::now();
        self.components.items.clear();
        let mut next_final_label = 1u32;
        let mut total_component_count = 0usize;
        for provisional in self
            .provisional_components
            .iter()
            .copied()
            .skip(1)
            .filter(|_| TRACK_COMPONENTS)
        {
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
            identical_row_count,
            identical_row_run_count,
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

#[allow(clippy::ptr_arg)]
pub(super) fn compact_early_retired_bitmask_band_export(
    runs: &mut Vec<crate::ComponentRunRecord>,
    row_offsets: &mut Vec<usize>,
    parent: &mut Vec<usize>,
    root_areas: &mut Vec<usize>,
    min_area: usize,
    pinned_boundary: BitmaskCclRetireBoundary,
) {
    debug_assert_eq!(parent.len(), root_areas.len());
    let row_count = row_offsets.len().saturating_sub(1);
    let mut pinned_roots = vec![false; parent.len()];
    if row_count != 0 {
        let row = match pinned_boundary {
            BitmaskCclRetireBoundary::FirstRow => 0,
            BitmaskCclRetireBoundary::LastRow => row_count - 1,
        };
        for run in &runs[row_offsets[row]..row_offsets[row + 1]] {
            let root = parent[run.label as usize];
            pinned_roots[root] = true;
        }
    }

    let mut root_to_export = vec![usize::MAX; parent.len()];
    let mut exported_areas = Vec::new();
    for root in 0..parent.len() {
        if parent[root] == root && (root_areas[root] >= min_area || pinned_roots[root]) {
            root_to_export[root] = exported_areas.len();
            exported_areas.push(root_areas[root]);
        }
    }

    let source_offsets = row_offsets.clone();
    let mut write = 0usize;
    for row in 0..row_count {
        row_offsets[row] = write;
        for read in source_offsets[row]..source_offsets[row + 1] {
            let mut run = runs[read];
            let root = parent[run.label as usize];
            let export = root_to_export[root];
            if export == usize::MAX {
                continue;
            }
            run.label = export as u16;
            runs[write] = run;
            write += 1;
        }
    }
    row_offsets[row_count] = write;
    runs.truncate(write);
    parent.clear();
    parent.extend(0..exported_areas.len());
    *root_areas = exported_areas;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn copy_band(image: &BitMaskImage, y0: usize, y1: usize) -> BitMaskImage {
        let words_per_row = (image.width() as usize).div_ceil(64);
        let mut band = BitMaskImage::new(image.width(), (y1 - y0) as u32);
        band.words
            .copy_from_slice(&image.words[y0 * words_per_row..y1 * words_per_row]);
        band
    }

    #[allow(clippy::type_complexity)]
    fn survivor_components(
        runs: &[crate::ComponentRunRecord],
        parent: &[usize],
        root_areas: &[usize],
    ) -> Vec<(usize, Vec<(u16, u16, u16)>)> {
        let mut by_root = vec![Vec::new(); parent.len()];
        for run in runs {
            let root = parent[run.label as usize];
            by_root[root].push((run.y, run.x0, run.x1));
        }
        let mut components = by_root
            .into_iter()
            .enumerate()
            .filter_map(|(root, spans)| (!spans.is_empty()).then_some((root_areas[root], spans)))
            .collect::<Vec<_>>();
        components.sort();
        components
    }

    fn assert_early_split_matches_unretired(
        image: &BitMaskImage,
        split_y: usize,
        gap: usize,
        min_area: usize,
    ) -> (usize, usize) {
        let mut baseline_runs = Vec::new();
        let mut baseline_offsets = Vec::new();
        let mut baseline_parent = Vec::new();
        let mut baseline_areas = Vec::new();
        ConnectedComponents::with_connectivity(Connectivity::Eight)
            .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_union_aware_root_areas(
                image,
                gap,
                &mut baseline_runs,
                &mut baseline_offsets,
                &mut baseline_parent,
                &mut baseline_areas,
            )
            .unwrap();
        crate::TraceLabeledRowrunTwoRangeJoinCleaner::compact_runs_by_root_area_rows(
            &mut baseline_runs,
            &mut baseline_offsets,
            &baseline_parent,
            &baseline_areas,
            min_area,
        );

        let top = copy_band(image, 0, split_y);
        let bottom = copy_band(image, split_y, image.height() as usize);
        let mut top_runs = Vec::new();
        let mut top_offsets = Vec::new();
        let mut top_parent = Vec::new();
        let mut top_areas = Vec::new();
        let mut bottom_runs = Vec::new();
        let mut bottom_offsets = Vec::new();
        let mut bottom_parent = Vec::new();
        let mut bottom_areas = Vec::new();
        ConnectedComponents::with_connectivity(Connectivity::Eight)
            .apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only_with_early_retirement(
                &top,
                0,
                gap,
                min_area,
                BitmaskCclRetireBoundary::LastRow,
                &mut top_runs,
                &mut top_offsets,
                &mut top_parent,
                &mut top_areas,
            )
            .unwrap();
        ConnectedComponents::with_connectivity(Connectivity::Eight)
            .apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only_with_early_retirement(
                &bottom,
                split_y,
                gap,
                min_area,
                BitmaskCclRetireBoundary::FirstRow,
                &mut bottom_runs,
                &mut bottom_offsets,
                &mut bottom_parent,
                &mut bottom_areas,
            )
            .unwrap();
        let exported_runs = top_runs.len() + bottom_runs.len();
        let mut empty = Vec::new();
        crate::TraceLabeledRowrunTwoRangeJoinCleaner::default()
            .join_with_root_areas(
                crate::TraceLabeledRowrunTwoRangeJoinCleanArgs {
                    split_y,
                    height: image.height() as usize,
                    defer_bottom_label_offset: false,
                    build_bounds: false,
                    compress_labels: true,
                    top_runs: &mut top_runs,
                    top_parent: &mut top_parent,
                    top_row_offsets: &mut top_offsets,
                    top_x0: &mut empty,
                    top_y0: &mut Vec::new(),
                    top_x1: &mut Vec::new(),
                    top_y1: &mut Vec::new(),
                    top_pixels: &mut Vec::new(),
                    bottom_runs: &mut bottom_runs,
                    bottom_parent: &mut bottom_parent,
                    bottom_row_offsets: &mut bottom_offsets,
                    bottom_x0: &mut Vec::new(),
                    bottom_y0: &mut Vec::new(),
                    bottom_x1: &mut Vec::new(),
                    bottom_y1: &mut Vec::new(),
                    bottom_pixels: &mut Vec::new(),
                },
                &mut top_areas,
                &mut bottom_areas,
                &mut crate::TraceLabeledRowrunTwoRangeJoinCleanScratch::default(),
            )
            .unwrap();
        crate::TraceLabeledRowrunTwoRangeJoinCleaner::compact_runs_by_root_area_rows(
            &mut top_runs,
            &mut top_offsets,
            &top_parent,
            &top_areas,
            min_area,
        );

        assert_eq!(
            survivor_components(&top_runs, &top_parent, &top_areas),
            survivor_components(&baseline_runs, &baseline_parent, &baseline_areas)
        );
        (exported_runs, baseline_runs.len())
    }

    fn assert_union_aware_matches_existing(image: &BitMaskImage, gap: usize, y_offset: usize) {
        let mut expected_runs = Vec::new();
        let mut expected_offsets = Vec::new();
        let mut expected_parent = Vec::new();
        let mut expected_areas = Vec::new();
        let mut actual_runs = Vec::new();
        let mut actual_offsets = Vec::new();
        let mut actual_parent = Vec::new();
        let mut actual_areas = Vec::new();

        let mut expected = ConnectedComponents::with_connectivity(Connectivity::Eight);
        let mut actual = ConnectedComponents::with_connectivity(Connectivity::Eight);
        if y_offset == 0 {
            expected
                .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_root_areas(
                    image, gap, &mut expected_runs, &mut expected_offsets, &mut expected_parent,
                    &mut expected_areas,
                )
                .unwrap();
            actual
                .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_union_aware_root_areas(
                    image, gap, &mut actual_runs, &mut actual_offsets, &mut actual_parent,
                    &mut actual_areas,
                )
                .unwrap();
        } else {
            expected
                .apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only_with_root_areas(
                    image,
                    y_offset,
                    gap,
                    &mut expected_runs,
                    &mut expected_offsets,
                    &mut expected_parent,
                    &mut expected_areas,
                )
                .unwrap();
            actual
                .apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only_with_union_aware_root_areas(
                    image, y_offset, gap, &mut actual_runs, &mut actual_offsets,
                    &mut actual_parent, &mut actual_areas,
                )
                .unwrap();
        }
        assert_eq!(actual_runs, expected_runs);
        assert_eq!(actual_offsets, expected_offsets);
        assert_eq!(actual_parent, expected_parent);
        assert_eq!(actual_areas, expected_areas);
    }

    fn bitmask(width: u32, bits: u64) -> BitMaskImage {
        let mut image = BitMaskImage::new(width, 1);
        image.words[0] = bits;
        image
    }

    #[test]
    fn gap_one_merges_runs_and_counts_the_bridged_pixel() {
        let image = bitmask(7, 0b111_0111);
        let filter = ComponentFilterConfig::default();

        let separate = ConnectedComponents::new()
            .apply_bitmask_without_label_image_with_component_filter(&image, filter)
            .unwrap()
            .items
            .clone();
        assert_eq!(separate.len(), 2);
        assert_eq!(
            separate.iter().map(|component| component.area).sum::<u32>(),
            6
        );

        let merged = ConnectedComponents::new()
            .apply_bitmask_without_label_image_with_component_filter_and_run_merge_gap(
                &image, filter, 1,
            )
            .unwrap()
            .items
            .clone();
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].area, 7);
        assert_eq!((merged[0].min_x, merged[0].max_x), (0, 6));
    }

    #[test]
    fn gap_one_does_not_bridge_two_background_pixels() {
        let image = bitmask(8, 0b111_00111);
        let components = ConnectedComponents::new()
            .apply_bitmask_without_label_image_with_component_filter_and_run_merge_gap(
                &image,
                ComponentFilterConfig::default(),
                1,
            )
            .unwrap()
            .items
            .clone();
        assert_eq!(components.len(), 2);
        assert_eq!(
            components
                .iter()
                .map(|component| component.area)
                .sum::<u32>(),
            6
        );

        let gap_two = ConnectedComponents::new()
            .apply_bitmask_without_label_image_with_component_filter_and_run_merge_gap(
                &image,
                ComponentFilterConfig::default(),
                2,
            )
            .unwrap()
            .items
            .clone();
        assert_eq!(gap_two.len(), 1);
        assert_eq!(gap_two[0].area, 8);
    }

    #[test]
    fn labels_only_y_offset_matches_full_scan_with_global_rows() {
        const WIDTH: usize = 64;
        const HEIGHT: usize = 12;
        const Y_START: usize = 3;
        const Y_END: usize = 9;
        let mut image = BitMaskImage::new(WIDTH as u32, HEIGHT as u32);
        for y in Y_START..Y_END {
            image.words[y] = (0x00ff_0f0f_f000_003fu64).rotate_left(y as u32 * 3);
        }
        let mut band = BitMaskImage::new(WIDTH as u32, (Y_END - Y_START) as u32);
        band.words.copy_from_slice(&image.words[Y_START..Y_END]);

        let mut full_runs = Vec::new();
        let mut full_offsets = Vec::new();
        let mut full_parent = Vec::new();
        ConnectedComponents::with_connectivity(Connectivity::Eight)
            .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only(
                &image,
                2,
                &mut full_runs,
                &mut full_offsets,
                &mut full_parent,
            )
            .unwrap();

        let mut range_runs = Vec::new();
        let mut range_offsets = Vec::new();
        let mut range_parent = Vec::new();
        ConnectedComponents::with_connectivity(Connectivity::Eight)
            .apply_bitmask_with_y_offset_run_merge_gap_and_runs_labels_only(
                &band,
                Y_START,
                2,
                &mut range_runs,
                &mut range_offsets,
                &mut range_parent,
            )
            .unwrap();

        assert_eq!(range_runs, full_runs);
        assert_eq!(range_parent, full_parent);
        assert_eq!(range_offsets, full_offsets[Y_START..=Y_END]);
        assert!(
            range_runs
                .iter()
                .all(|run| (Y_START..Y_END).contains(&(run.y as usize)))
        );
    }

    #[test]
    fn labels_only_fused_root_areas_consolidate_local_unions() {
        let mut image = BitMaskImage::new(64, 2);
        image.words[0] = 0b11_0011;
        image.words[1] = 0b01_1110;
        let mut runs = Vec::new();
        let mut offsets = Vec::new();
        let mut parent = Vec::new();
        let mut root_areas = Vec::new();

        ConnectedComponents::with_connectivity(Connectivity::Eight)
            .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_root_areas(
                &image,
                0,
                &mut runs,
                &mut offsets,
                &mut parent,
                &mut root_areas,
            )
            .unwrap();

        assert_eq!(runs.len(), 3);
        assert_eq!(parent, [0, 0]);
        assert_eq!(root_areas, [8, 0]);
    }

    #[test]
    fn labels_only_fused_root_area_counts_gap_bridge_once() {
        let image = bitmask(7, 0b111_0111);
        let mut runs = Vec::new();
        let mut offsets = Vec::new();
        let mut parent = Vec::new();
        let mut root_areas = Vec::new();

        ConnectedComponents::with_connectivity(Connectivity::Eight)
            .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_root_areas(
                &image,
                1,
                &mut runs,
                &mut offsets,
                &mut parent,
                &mut root_areas,
            )
            .unwrap();

        assert_eq!(runs.len(), 1);
        assert_eq!(root_areas, [7]);
    }

    #[test]
    fn union_aware_root_areas_match_existing_exhaustively() {
        let fixtures = [
            (64, vec![0b11_0011, 0b01_1110]),
            (64, vec![0b1_0001_0001, 0b0_1010_1010, 0b0_0111_1100]),
            (130, vec![u64::MAX, 1, 2, u64::MAX, 3, 0]),
        ];
        for (width, words) in fixtures {
            let words_per_row = (width as usize).div_ceil(64);
            let height = words.len().div_ceil(words_per_row);
            let mut image = BitMaskImage::new(width, height as u32);
            image.words[..words.len()].copy_from_slice(&words);
            for gap in 0..=2 {
                assert_union_aware_matches_existing(&image, gap, 0);
                assert_union_aware_matches_existing(&image, gap, 17);
            }
        }

        let mut state = 0x593d_588c_1a2b_3c4du64;
        for width in [1u32, 7, 63, 64, 65, 127, 130] {
            for height in 1..=8u32 {
                for case in 0..24 {
                    let mut image = BitMaskImage::new(width, height);
                    for word in &mut image.words {
                        state ^= state << 13;
                        state ^= state >> 7;
                        state ^= state << 17;
                        *word = match case % 4 {
                            0 => state,
                            1 => state & state.rotate_left(1),
                            2 => state | state.rotate_left(1),
                            _ => state ^ state.rotate_left(3),
                        };
                    }
                    for gap in 0..=2 {
                        assert_union_aware_matches_existing(&image, gap, 0);
                        assert_union_aware_matches_existing(&image, gap, 9);
                    }
                }
            }
        }
    }

    #[test]
    fn birth_area_slots_match_per_run_resize_exactly() {
        let mut state = 0x599c_0ffe_e123_4567u64;
        for width in [1u32, 63, 64, 65, 130] {
            for height in 1..=8u32 {
                let mut image = BitMaskImage::new(width, height);
                for word in &mut image.words {
                    state ^= state << 13;
                    state ^= state >> 7;
                    state ^= state << 17;
                    *word = state ^ state.rotate_left(5);
                }
                for gap in 0..=2 {
                    let mut baseline = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
                    let mut candidate = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
                    ConnectedComponents::with_connectivity(Connectivity::Eight)
                        .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_root_areas(
                            &image,
                            gap,
                            &mut baseline.0,
                            &mut baseline.1,
                            &mut baseline.2,
                            &mut baseline.3,
                        )
                        .unwrap();
                    ConnectedComponents::with_connectivity(Connectivity::Eight)
                        .apply_bitmask_without_label_image_run_merge_gap_and_runs_labels_only_with_birth_area_slots(
                            &image,
                            gap,
                            &mut candidate.0,
                            &mut candidate.1,
                            &mut candidate.2,
                            &mut candidate.3,
                        )
                        .unwrap();
                    assert_eq!(
                        candidate, baseline,
                        "width={width} height={height} gap={gap}"
                    );
                }
            }
        }
    }

    #[test]
    fn early_retirement_matches_unretired_across_empty_rows_unions_and_partial_words() {
        let mut image = BitMaskImage::new(70, 9);
        let words_per_row = 2;
        let rows = [
            [0b11_0011, 0],
            [0b01_1110, 0],
            [0, 0],
            [1 << 62, 0b11],
            [1 << 63, 0b1],
            [0, 0],
            [0b111_0111, 0],
            [0b001_1110, 0],
            [0, 0],
        ];
        for (y, row) in rows.into_iter().enumerate() {
            image.words[y * words_per_row..(y + 1) * words_per_row].copy_from_slice(&row);
        }
        for gap in 0..=2 {
            assert_early_split_matches_unretired(&image, 4, gap, 7);
        }
    }

    #[test]
    fn split_boundary_pins_subthreshold_halves_until_their_combined_area_survives() {
        let mut image = BitMaskImage::new(65, 6);
        image.words[2 * 2] = 0b111;
        image.words[3 * 2] = 0b111;
        image.words[0] = 1 << 20;
        image.words[5 * 2 + 1] = 1;

        let (exported_runs, final_runs) = assert_early_split_matches_unretired(&image, 3, 0, 6);
        assert_eq!(exported_runs, 2);
        assert_eq!(final_runs, 2);
    }
}
