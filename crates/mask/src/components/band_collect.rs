use super::*;
#[allow(unused_imports)]
use eidos_core::prelude::*;

impl ConnectedComponents {
    #[cfg(feature = "rayon")]
    pub(in crate::components) fn collect_compact_run_band_group_without_label_image(
        &mut self,
        bands: &[(usize, &CompactRunImage)],
        group_index: usize,
        frame_width: usize,
        frame_height: usize,
    ) -> EidosResult<CclBandOutput> {
        let Some((group_start, first_image)) = bands.first().copied() else {
            return Ok(CclBandOutput {
                component_offset: 0,
                components: Vec::new(),
                first_boundary_runs: Vec::new(),
                last_boundary_runs: Vec::new(),
                diagnostics: ConnectedComponentsDiagnostics::default(),
            });
        };
        let group_end = bands
            .last()
            .map(|(row_start, run_image)| row_start.saturating_add(run_image.height() as usize))
            .unwrap_or(group_start);
        if first_image.width() as usize != frame_width
            || group_start > group_end
            || group_end > frame_height
        {
            return Err(EidosError::InvalidFrameDescriptor {
                reason: "parallel compact run group dimensions are not compatible",
            });
        }

        let height = group_end.saturating_sub(group_start);
        self.prepare_run_length_state(frame_width, height, 0, group_start as u32, false)?;
        self.compact_parent_labels.push(0);
        let run_capacity = bands
            .iter()
            .map(|(_, run_image)| run_image.runs().len())
            .sum::<usize>();
        self.compact_parent_labels.reserve(run_capacity);
        self.provisional_components.clear();
        self.provisional_components.reserve(run_capacity.min(8192));
        self.provisional_components
            .push(ProvisionalComponent::default());
        let mut next_label = 1u32;
        let mut run_count = 0usize;
        let zero_overlap_run_count = 0usize;
        let single_overlap_run_count = 0usize;
        let multi_overlap_run_count = 0usize;
        let union_count = 0usize;
        let row_scan_ns = 0u128;
        let run_emit_ns = 0u128;
        let mut scan_timings = CclScanTimings::default();
        let mut scan_counters = CclScanCounters::default();
        let mut first_boundary_runs = Vec::new();
        let mut last_boundary_runs = Vec::new();
        let four_connected = self.connectivity == Connectivity::Four;
        let connectivity = self.connectivity;
        let scan_start = Instant::now();

        let mut expected_row = group_start;
        for (row_start, run_image) in bands.iter().copied() {
            if run_image.width() as usize != frame_width
                || row_start < expected_row
                || row_start.saturating_add(run_image.height() as usize) > group_end
            {
                return Err(EidosError::InvalidFrameDescriptor {
                    reason: "parallel compact run group dimensions are not compatible",
                });
            }
            if row_start > expected_row {
                self.compact_previous_runs.clear();
            }
            expected_row = row_start + run_image.height() as usize;
            let row_offsets = run_image.row_offsets();
            let row_runs = run_image.runs();
            for image_y in 0..run_image.height() as usize {
                let global_y = row_start + image_y;
                let local_y = global_y - group_start;
                self.compact_current_runs.clear();
                let mut previous_index = 0usize;
                for row_run in row_runs[row_offsets[image_y]..row_offsets[image_y + 1]]
                    .iter()
                    .copied()
                {
                    debug_assert!(u32::from(row_run.end_x) <= run_image.width());
                    debug_assert!(!row_run.is_empty());
                    if next_label > u16::MAX as u32 {
                        return Err(EidosError::InvalidFrameDescriptor {
                            reason: "parallel compact run group CCL exceeded u16 provisional label capacity",
                        });
                    }
                    let mut run = CompactComponentRun {
                        start_x: row_run.start_x,
                        end_x: row_run.end_x.saturating_sub(1),
                        label: 0,
                    };
                    if four_connected {
                        assign_compact_run_label_four_with_components_fast_no_count(
                            &mut run,
                            local_y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                        );
                    } else {
                        let _ = assign_compact_run_label_with_components(
                            connectivity,
                            &mut run,
                            local_y as u16,
                            &self.compact_previous_runs,
                            &mut previous_index,
                            &mut self.compact_parent_labels,
                            &mut self.provisional_components,
                            &mut next_label,
                            &mut scan_timings,
                            &mut scan_counters,
                        );
                    }
                    if global_y == group_start {
                        first_boundary_runs.push(CclBandBoundaryRun {
                            band_index: group_index,
                            local_label: run.label as u32,
                            y: group_start as u32,
                            start_x: run.start_x as u32,
                            end_x: run.end_x as u32,
                        });
                    }
                    if global_y + 1 == group_end {
                        last_boundary_runs.push(CclBandBoundaryRun {
                            band_index: group_index,
                            local_label: run.label as u32,
                            y: group_end.saturating_sub(1) as u32,
                            start_x: run.start_x as u32,
                            end_x: run.end_x as u32,
                        });
                    }
                    self.compact_current_runs.push(run);
                    run_count = run_count.saturating_add(1);
                }
                core::mem::swap(
                    &mut self.compact_previous_runs,
                    &mut self.compact_current_runs,
                );
            }
        }
        let scan_ns = scan_start.elapsed().as_nanos();

        let finalize_start = Instant::now();
        self.final_labels.clear();
        self.final_labels.resize(next_label as usize, 0);
        let mut components = Vec::new();
        let mut next_final_label = 1u32;
        let mut total_component_count = 0usize;
        for (raw_label, provisional) in self
            .provisional_components
            .iter()
            .copied()
            .enumerate()
            .skip(1)
        {
            if provisional.area == 0 {
                continue;
            }
            total_component_count = total_component_count.saturating_add(1);
            let root = find_label_u16(&mut self.compact_parent_labels, raw_label as u16) as usize;
            if self.final_labels[root] == 0 {
                self.final_labels[root] = next_final_label;
                next_final_label = next_final_label.saturating_add(1);
            }
            let local_label = self.final_labels[root];
            components.push(CclBandComponent {
                band_index: group_index,
                local_label,
                component: Component {
                    label: local_label,
                    area: provisional.area,
                    min_x: provisional.min_x as u32,
                    min_y: group_start.saturating_add(provisional.min_y as usize) as u32,
                    max_x: provisional.max_x as u32,
                    max_y: group_start.saturating_add(provisional.max_y as usize) as u32,
                },
            });
        }

        finalize_boundary_run_labels(
            &mut first_boundary_runs,
            &mut self.compact_parent_labels,
            &self.final_labels,
        );
        finalize_boundary_run_labels(
            &mut last_boundary_runs,
            &mut self.compact_parent_labels,
            &self.final_labels,
        );
        let finalize_ns = finalize_start.elapsed().as_nanos();

        Ok(CclBandOutput {
            component_offset: 0,
            components,
            first_boundary_runs,
            last_boundary_runs,
            diagnostics: ConnectedComponentsDiagnostics {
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
                filter_ns: 0,
                final_compact_ns: finalize_ns,
            },
        })
    }

    pub(in crate::components) fn collect_run_length_band_without_label_image<
        R: ComponentRowSource + ?Sized,
    >(
        &mut self,
        mask_rows: &R,
        width: usize,
        band: CclBandRange,
        x_offset: u32,
        y_offset: u32,
    ) -> EidosResult<CclBandOutput> {
        let height = band.height() as usize;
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
        let mut first_boundary_runs = Vec::new();
        let mut last_boundary_runs = Vec::new();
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

        for local_y in 0..height {
            let global_y = band.start_y as usize + local_y;
            let row = mask_rows.row(global_y, "component band row is outside frame data")?;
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
                    return Err(EidosError::InvalidFrameDescriptor {
                        reason: "banded component prototype exceeded compact local labels",
                    });
                }
                let mut run = CompactComponentRun {
                    start_x: start_x as u16,
                    end_x: end_x as u16,
                    label: 0,
                };
                let overlap = assign_compact_run_label_with_components(
                    self.connectivity,
                    &mut run,
                    local_y as u16,
                    &self.compact_previous_runs,
                    &mut previous_index,
                    &mut self.compact_parent_labels,
                    &mut self.provisional_components,
                    &mut next_label,
                    &mut scan_timings,
                    &mut scan_counters,
                );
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
                if local_y == 0 {
                    first_boundary_runs.push(CclBandBoundaryRun {
                        band_index: band.index,
                        local_label: run.label as u32,
                        y: band.start_y,
                        start_x: run.start_x as u32,
                        end_x: run.end_x as u32,
                    });
                }
                if local_y + 1 == height {
                    last_boundary_runs.push(CclBandBoundaryRun {
                        band_index: band.index,
                        local_label: run.label as u32,
                        y: band.end_y.saturating_sub(1),
                        start_x: run.start_x as u32,
                        end_x: run.end_x as u32,
                    });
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
        self.final_labels.clear();
        self.final_labels.resize(next_label as usize, 0);
        let mut components = Vec::new();
        let mut next_final_label = 1u32;
        let mut total_component_count = 0usize;
        for (raw_label, provisional) in self
            .provisional_components
            .iter()
            .copied()
            .enumerate()
            .skip(1)
        {
            if provisional.area == 0 {
                continue;
            }
            total_component_count = total_component_count.saturating_add(1);
            let root = find_label_u16(&mut self.compact_parent_labels, raw_label as u16) as usize;
            if self.final_labels[root] == 0 {
                self.final_labels[root] = next_final_label;
                next_final_label = next_final_label.saturating_add(1);
            }
            let local_label = self.final_labels[root];
            components.push(CclBandComponent {
                band_index: band.index,
                local_label,
                component: Component {
                    label: local_label,
                    area: provisional.area,
                    min_x: x_offset.saturating_add(provisional.min_x as u32),
                    min_y: y_offset.saturating_add(provisional.min_y as u32),
                    max_x: x_offset.saturating_add(provisional.max_x as u32),
                    max_y: y_offset.saturating_add(provisional.max_y as u32),
                },
            });
        }

        finalize_boundary_run_labels(
            &mut first_boundary_runs,
            &mut self.compact_parent_labels,
            &self.final_labels,
        );
        finalize_boundary_run_labels(
            &mut last_boundary_runs,
            &mut self.compact_parent_labels,
            &self.final_labels,
        );
        let finalize_ns = finalize_start.elapsed().as_nanos();

        Ok(CclBandOutput {
            component_offset: 0,
            components,
            first_boundary_runs,
            last_boundary_runs,
            diagnostics: ConnectedComponentsDiagnostics {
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
                filter_ns: 0,
                final_compact_ns: finalize_ns,
            },
        })
    }
}
