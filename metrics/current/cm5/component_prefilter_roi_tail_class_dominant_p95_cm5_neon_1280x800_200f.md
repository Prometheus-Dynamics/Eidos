# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- size: 1280x800
- frames: 200
- prefilter: roi_ccl=run_length, mask_mode=box_local_high_pass, roi_contour_algorithm=suzuki_external, roi_report_mode=fast_no_report, roi_timing_diagnostics=true, min_width=20, min_height=20, min_area=300, max_area=4294967295, min_extent_percent=15, max_extent_percent=90, min_aspect_x100=0, max_aspect_x100=300, roi_pad=2, roi_pad_max=2, roi_pad_divisor=8, merge_gap=0, max_rois=18446744073709551615, mask_row_bands=1, ccl_bands=4

| Diagnostic Feature | Active |
| --- | ---: |
| ccl-substage-timing | false |
| ccl-root-hit-diagnostics | false |
| threshold-substage-timing | false |

| roi-timing-diagnostics | true |

> Diagnostic features are active; use these timings for attribution, not production gate comparison.

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| estimated_total | 2.78 ms | 2.77 ms | 3.33 ms | 4.19 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.00 ms | 986.28 us | 1.09 ms | 1.53 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.14 ms | 1.12 ms | 1.39 ms | 1.69 ms |
| run_length_ccl_scan | 1.11 ms | 1.10 ms | 1.35 ms | 1.64 ms |
| run_length_ccl_finalize | 27.13 us | 26.59 us | 36.56 us | 45.94 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 27.13 us | 26.59 us | 36.56 us | 45.94 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 640.74 us | 619.26 us | 1.07 ms | 2.12 ms |
| roi_decode | 10.49 us | 9.67 us | 19.63 us | 29.28 us |
| roi_prefilter_candidate_decode_total | 651.69 us | 629.30 us | 1.08 ms | 2.14 ms |
| bbox_direct_decode_total | 0 ns | 0 ns | 0 ns | 0 ns |

| Count | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| full_detector_candidate_quads | 0 | 0.00 | 0 |
| full_detector_detections | 0 | 0.00 | 0 |
| run_length_components | 2593 | 4355.54 | 7905 |
| block2x2_components | 0 | 0.00 | 0 |
| block_decision_tree_components | 0 | 0.00 | 0 |
| run_length_prefiltered | 3 | 7.54 | 14 |
| block2x2_prefiltered | 0 | 0.00 | 0 |
| block_decision_tree_prefiltered | 0 | 0.00 | 0 |
| merged_roi_count | 3 | 7.50 | 14 |
| merged_roi_area_pixels | 7817 | 20102.41 | 57681 |
| roi_candidate_quads | 0 | 2.21 | 6 |
| roi_detections | 0 | 0.94 | 2 |
| bbox_candidate_quads | 0 | 0.00 | 0 |
| bbox_detections | 0 | 0.00 | 0 |
| rejected_width | 2587 | 4348.00 | 7892 |
| rejected_height | 0 | 0.00 | 0 |
| rejected_area_low | 0 | 0.00 | 0 |
| rejected_area_high | 0 | 0.00 | 0 |
| rejected_extent_low | 0 | 0.00 | 0 |
| rejected_extent_high | 0 | 0.00 | 0 |
| rejected_aspect | 0 | 0.00 | 0 |
| run_length_runs | 13195 | 17559.20 | 25644 |
| run_length_zero_overlap_runs | 3042 | 4874.64 | 8456 |
| run_length_single_overlap_runs | 9384 | 12193.57 | 16653 |
| run_length_multi_overlap_runs | 364 | 491.00 | 604 |
| run_length_unions | 420 | 576.62 | 721 |
| run_length_previous_index_advances | 12393 | 16741.03 | 24793 |
| run_length_overlap_scan_iterations | 10290 | 13261.19 | 17796 |
| run_length_root_finds | 10290 | 13261.19 | 17796 |
| run_length_union_attempts | 420 | 576.62 | 721 |
| run_length_parent_rewrites | 385 | 519.10 | 660 |
| block2x2_runs | 0 | 0.00 | 0 |
| block_decision_tree_runs | 0 | 0.00 | 0 |
| run_length_scratch_bytes | 58496 | 204317.44 | 231296 |
| block2x2_scratch_bytes | 0 | 0.00 | 0 |
| block_decision_tree_scratch_bytes | 0 | 0.00 | 0 |

## Estimated Total Gate

| Gate | Frames Over |
| --- | ---: |
| > 2.50 ms | 163 |
| > 3.00 ms | 39 |
| > 3.50 ms | 3 |
| > 4.00 ms | 1 |
| real max | 4.19 ms |
| diagnostic max without single slowest frame | 3.92 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 4 |
| ccl_bound | 4 |
| roi_bound | 11 |
| mixed | 2 |
| aggregate_under_stage_targets | 18 |
| total | 39 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 4 |
| ccl | 4 |
| roi | 11 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 18 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 39 |
| avg_zero_quad_area_share | 76.58% |
| avg_zero_quad_time_share | 71.34% |
| frames_zero_quad_area_ge_75pct | 24 |
| frames_zero_quad_time_ge_75pct | 21 |
| avg_zero_quad_rois | 7.38 |

- ROI tail class thresholds: `high_zero_quad` means zero-quad ROI time >= 75.00%; `large_area` means merged ROI area >= 40000 px.

| ROI Tail Class | Over-3ms Frames |
| --- | ---: |
| high_zero_quad | 18 |
| large_area | 3 |
| mixed_high_zero_quad_large_area | 3 |
| mixed_or_moderate | 15 |

| ROI Tail Class | mask_bound | ccl_bound | roi_bound | mixed | aggregate_under_stage_targets |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 2 | 4 | 3 | 2 | 7 |
| large_area | 0 | 0 | 1 | 0 | 2 |
| mixed_high_zero_quad_large_area | 0 | 0 | 2 | 0 | 1 |
| mixed_or_moderate | 2 | 0 | 5 | 0 | 8 |

| ROI Tail Class | Frames | Avg Total | Avg Mask | Avg CCL | Avg ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 18 | 3.25 ms | 1.06 ms | 1.27 ms | 911.00 us |
| large_area | 3 | 3.24 ms | 999.00 us | 1.25 ms | 981.00 us |
| mixed_high_zero_quad_large_area | 3 | 3.41 ms | 1.01 ms | 1.17 ms | 1.24 ms |
| mixed_or_moderate | 15 | 3.17 ms | 1.02 ms | 1.20 ms | 942.00 us |

| ROI Tail Class | Frames | P95 Total | P95 Mask | P95 CCL | P95 ROI | Dominant P95 Stage |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| high_zero_quad | 18 | 4.19 ms | 1.53 ms | 1.69 ms | 2.12 ms | roi |
| large_area | 3 | 3.41 ms | 1.03 ms | 1.33 ms | 1.13 ms | ccl |
| mixed_high_zero_quad_large_area | 3 | 3.81 ms | 1.06 ms | 1.22 ms | 1.65 ms | roi |
| mixed_or_moderate | 15 | 3.41 ms | 1.24 ms | 1.35 ms | 1.28 ms | ccl |

| ROI Tail Class | Frames | Max Total | Total Frame | Max Mask | Mask Frame | Max CCL | CCL Frame | Max ROI | ROI Frame |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 18 | 4.19 ms | 108 | 1.53 ms | 4 | 1.69 ms | 38 | 2.12 ms | 108 |
| large_area | 3 | 3.41 ms | 121 | 1.03 ms | 126 | 1.33 ms | 124 | 1.13 ms | 121 |
| mixed_high_zero_quad_large_area | 3 | 3.81 ms | 3 | 1.06 ms | 3 | 1.22 ms | 116 | 1.65 ms | 3 |
| mixed_or_moderate | 15 | 3.41 ms | 20 | 1.24 ms | 0 | 1.35 ms | 34 | 1.28 ms | 199 |

| ROI Tail Class | Diagnostic Implementation Implication |
| --- | --- |
| high_zero_quad | Prioritize no-candidate ROI scan/setup reduction; preserve all ROIs and contour outputs. |
| large_area | Prioritize broad ROI row-scan cost and area-proportional work; do not cap or shrink valid ROI coverage. |
| mixed_high_zero_quad_large_area | Prioritize reusable ROI scratch/setup plus row-scan reduction before run-list input experiments. |
| mixed_or_moderate | Treat as distributed pressure; look for common overhead and mask/CCL/ROI shaving rather than class-specific shortcuts. |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 4 | 8.00 | 18694.00 | 21944 | 0 | 6.25 | 80.53% | 74.89% | 80.58% | 21 | 2 |
| ccl_bound | 4 | 9.75 | 19184.50 | 21632 | 36 | 8.50 | 91.95% | 81.24% | 88.47% | 30 | 4 |
| roi_bound | 11 | 9.91 | 37791.00 | 57681 | 121 | 7.45 | 71.32% | 68.70% | 87.07% | 108 | 5 |
| mixed | 2 | 13.50 | 29478.50 | 30351 | 38 | 11.50 | 92.04% | 82.46% | 83.38% | 38 | 2 |
| aggregate_under_stage_targets | 18 | 9.44 | 27838.11 | 44015 | 124 | 6.89 | 73.79% | 68.72% | 84.83% | 54 | 8 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound max_area | mixed_or_moderate | 0 | 3.22 ms | 1.24 ms | 1.19 ms | 791.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 73.83% | 3389 |
| mask_bound max_zero_quad_time | high_zero_quad | 21 | 3.41 ms | 1.51 ms | 1.15 ms | 752.00 us | 18320 | 24.45% | 72.78% | 2.75% | 9 | 20225 | 9 | 20225 | 3834 | 8 | 92.24% | 80.58% | 3923 |
| ccl_bound max_area | high_zero_quad | 36 | 3.16 ms | 999.00 us | 1.38 ms | 783.00 us | 21869 | 28.91% | 68.73% | 2.35% | 11 | 21632 | 11 | 21632 | 3081 | 10 | 93.55% | 80.97% | 5786 |
| ccl_bound max_zero_quad_time | high_zero_quad | 30 | 3.08 ms | 987.00 us | 1.39 ms | 703.00 us | 22296 | 30.74% | 66.91% | 2.34% | 8 | 17452 | 8 | 17452 | 3420 | 8 | 100.00% | 88.47% | 6244 |
| roi_bound max_area | large_area | 121 | 3.41 ms | 985.00 us | 1.29 ms | 1.13 ms | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 6 | 88.21% | 73.12% | 5549 |
| roi_bound max_zero_quad_time | high_zero_quad | 108 | 4.19 ms | 986.00 us | 1.08 ms | 2.12 ms | 16881 | 26.13% | 71.19% | 2.67% | 7 | 18933 | 7 | 18933 | 3599 | 4 | 50.21% | 87.07% | 3930 |
| mixed max_area | high_zero_quad | 38 | 3.92 ms | 1.03 ms | 1.69 ms | 1.20 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 83.38% | 7905 |
| aggregate_under_stage_targets max_area | large_area | 124 | 3.28 ms | 986.00 us | 1.33 ms | 962.00 us | 20882 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 2 | 11.90% | 18.91% | 6118 |
| aggregate_under_stage_targets max_zero_quad_time | high_zero_quad | 54 | 3.04 ms | 1.01 ms | 1.28 ms | 745.00 us | 19816 | 29.58% | 68.02% | 2.39% | 7 | 17320 | 7 | 17320 | 5047 | 7 | 100.00% | 84.83% | 5330 |

| Tail Shape | Diagnostic Guidance |
| --- | --- |
| `roi_bound` with high zero-quad share | Prioritize ROI no-candidate scan/setup reduction; preserve all ROIs and candidate outputs. |
| `ccl_bound` with high zero-quad share | Prioritize CCL scan/root work and ROI no-candidate cost; the frame has pressure in both full-frame and survivor-ROI work. |
| `mask_bound` with high zero-quad share | Keep mask row/write optimization separate; ROI work is secondary unless ROI time also approaches target. |
| `mixed` | Look for broad reductions across mask, CCL, and ROI; avoid single-stage shortcuts unless counts stay identical. |
| `aggregate_under_stage_targets` | Shave common overhead across stages; no single stage is solely responsible. |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 108 | 4.19 ms | 986.00 us | 1.08 ms | 2.12 ms | 16881 | 26.13% | 71.19% | 2.67% | 7 | 18933 | 7 | 18933 | 3599 | 4 | 50.21% | 87.07% | 3930 |
| ccl | 38 | 3.92 ms | 1.03 ms | 1.69 ms | 1.20 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 83.38% | 7905 |
| roi | 108 | 4.19 ms | 986.00 us | 1.08 ms | 2.12 ms | 16881 | 26.13% | 71.19% | 2.67% | 7 | 18933 | 7 | 18933 | 3599 | 4 | 50.21% | 87.07% | 3930 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 108 | 4.19 ms | 1.08 ms | 2.12 ms | 16881 | 4412 | 12018 | 451 | 26.13% | 71.19% | 2.67% | 7 | 18933 | 7 | 18933 | 3599 | 3 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | 1.69 ms | 1.20 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 108 | 4.19 ms | 1.08 ms | 2.12 ms | 16881 | 4412 | 12018 | 451 | 26.13% | 71.19% | 2.67% | 7 | 18933 | 7 | 18933 | 3599 | 3 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 108 | 4.19 ms | 986.00 us | 1.08 ms | 2.12 ms | 7 | 18933 | 7 | 18933 | 2704 | 3599 | 4 | 50.21% | 87.07% | 3 | 3930 | 16881 | 26.13% | 71.19% | 2.67% |
| 3 | 3.81 ms | 1.06 ms | 1.09 ms | 1.65 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 84.91% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 199 | 3.38 ms | 1.07 ms | 1.03 ms | 1.28 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 73.44% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 161 | 3.36 ms | 985.00 us | 1.14 ms | 1.23 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 41.63% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 13 | 3.15 ms | 997.00 us | 1.04 ms | 1.11 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 67.02% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 150 | 2.97 ms | 980.00 us | 992.00 us | 997.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 76.73% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |


## Worst ROI Frame Area Breakdown

- frame: 108
- roi_time: 2.12 ms
- merged_rois: 7
- merged_roi_area: 18933
- largest_roi_area: 3599

| Rank | ROI Area | Share |
| ---: | ---: | ---: |
| 1 | 3599 | 19.00% |
| 2 | 3192 | 16.85% |
| 3 | 2772 | 14.64% |
| 4 | 2655 | 14.02% |
| 5 | 2652 | 14.00% |
| 6 | 2635 | 13.91% |
| 7 | 1428 | 7.54% |


## Worst ROI Frame Timing Breakdown

- frame: 108
- roi_time: 2.12 ms
- merged_rois: 7
- merged_roi_area: 18933

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 1.64 ms | 2655 | 653 | 24.59% | 181 | 706 | 0 | 59 | 0 | 77.31% | 14.02% |
| 2 | 89.00 us | 2772 | 547 | 19.73% | 173 | 528 | 2 | 82 | 0 | 4.19% | 14.64% |
| 3 | 87.00 us | 2652 | 605 | 22.81% | 96 | 531 | 2 | 32 | 0 | 4.10% | 14.00% |
| 4 | 75.00 us | 2635 | 549 | 20.83% | 85 | 441 | 0 | 31 | 1 | 3.53% | 13.91% |
| 5 | 59.00 us | 3599 | 1243 | 34.53% | 191 | 731 | 0 | 59 | 1 | 2.78% | 19.00% |
| 6 | 49.00 us | 3192 | 1098 | 34.39% | 166 | 678 | 0 | 57 | 1 | 2.31% | 16.85% |
| 7 | 31.00 us | 1428 | 415 | 29.06% | 76 | 449 | 2 | 32 | 0 | 1.46% | 7.54% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 74.15 ms | 81.84% | 367 | 16.45 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 90.60 ms | 66.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.06 ms | 63.03% | 72 | 5.90 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 15.97 ms | 119.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.33 ms | 70.85% | 2 | 959.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.29 ms | 411.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 1.64 ms | 2655 | 653 | 24.59% | 181 | 706 | 0 | 59 | 1.89% | 1.89% |
| 2 | 489.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.56% | 2.45% |
| 3 | 430.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.49% | 2.95% |
| 4 | 418.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.48% | 3.43% |
| 5 | 397.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.45% | 3.89% |
| 6 | 362.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.41% | 4.31% |
| 7 | 359.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.41% | 4.73% |
| 8 | 345.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.39% | 5.12% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 108 | 4.19 ms | 2.12 ms | 1.85 ms | 87.07% | 9507 | 50.21% | 4 | 7 | 18933 | 3 |
| 2 | 3 | 3.81 ms | 1.65 ms | 1.40 ms | 84.91% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 3 | 38 | 3.92 ms | 1.20 ms | 999.00 us | 83.38% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 199 | 3.38 ms | 1.28 ms | 943.00 us | 73.44% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 5 | 49 | 3.33 ms | 1.06 ms | 884.00 us | 83.39% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 6 | 27 | 3.40 ms | 1.03 ms | 844.00 us | 81.54% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 20 | 3.41 ms | 1.16 ms | 840.00 us | 72.66% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 8 | 163 | 3.24 ms | 1.07 ms | 836.00 us | 77.98% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 9 | 121 | 3.41 ms | 1.13 ms | 827.00 us | 73.12% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 10 | 117 | 3.27 ms | 1.09 ms | 825.00 us | 75.68% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 11 | 116 | 3.17 ms | 966.00 us | 817.00 us | 84.57% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 12 | 9 | 2.95 ms | 895.00 us | 769.00 us | 85.92% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 108 | 1.85 ms | 4 | 9507 | 4 | 0 | 0 | small |
| 2 | 3 | 1.40 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 3 | 38 | 999.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 199 | 943.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 5 | 49 | 884.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 6 | 27 | 844.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 20 | 840.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 8 | 163 | 836.00 us | 9 | 26413 | 8 | 1 | 0 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.69 ms | 215.00 us | 84.00 us | 494.00 us |
| 4-7 | 125 | 672 | 1751330 | 55.72 ms | 445.00 us | 82.00 us | 1.85 ms |
| 8-11 | 29 | 259 | 639834 | 20.30 ms | 699.00 us | 78.00 us | 1.40 ms |
| 12+ | 1 | 12 | 26041 | 844.00 us | 844.00 us | 70.00 us | 844.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 41.71 us | 36.00 us | 69.00 us | 1.58 ms | 44.13 ms |
| background_clear | 1 ns | 0 ns | 0 ns | 1.00 us | 2.00 us |
| background_scan | 41.36 us | 36.00 us | 69.00 us | 1.58 ms | 43.76 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 33.56 us | 31.00 us | 56.00 us | 229.00 us | 35.51 ms |
| quad_filter | 2.92 us | 3.00 us | 5.00 us | 17.00 us | 3.09 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2162 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 3.28 ms | 277.00 us | 986.00 us | 1.33 ms | 962.00 us | 114.00 us | 22.00 us | 38.00 us | 20882 | 8 | 44015 |
| 169 | 3.25 ms | 251.00 us | 974.00 us | 1.33 ms | 947.00 us | 126.00 us | 22.00 us | 53.00 us | 20835 | 12 | 29067 |
| 116 | 3.17 ms | 167.00 us | 986.00 us | 1.22 ms | 966.00 us | 114.00 us | 135.00 us | 34.00 us | 18987 | 6 | 40701 |
| 153 | 3.16 ms | 157.00 us | 998.00 us | 1.20 ms | 954.00 us | 102.00 us | 146.00 us | 46.00 us | 18634 | 11 | 28666 |
| 34 | 3.13 ms | 132.00 us | 972.00 us | 1.35 ms | 813.00 us | 128.00 us | 3.00 us | 187.00 us | 21715 | 8 | 22403 |
| 168 | 3.12 ms | 120.00 us | 983.00 us | 1.30 ms | 839.00 us | 117.00 us | 53.00 us | 161.00 us | 20310 | 10 | 25278 |
| 45 | 3.10 ms | 102.00 us | 986.00 us | 1.26 ms | 860.00 us | 114.00 us | 94.00 us | 140.00 us | 19890 | 11 | 24303 |
| 171 | 3.06 ms | 57.00 us | 974.00 us | 1.25 ms | 828.00 us | 126.00 us | 96.00 us | 172.00 us | 19474 | 9 | 23900 |
| 155 | 3.05 ms | 54.00 us | 981.00 us | 1.22 ms | 851.00 us | 119.00 us | 128.00 us | 149.00 us | 18632 | 10 | 27279 |
| 19 | 3.05 ms | 50.00 us | 987.00 us | 1.20 ms | 862.00 us | 113.00 us | 149.00 us | 138.00 us | 19270 | 9 | 26825 |
| 54 | 3.04 ms | 39.00 us | 1.01 ms | 1.28 ms | 745.00 us | 86.00 us | 71.00 us | 255.00 us | 19816 | 7 | 17320 |
| 157 | 3.04 ms | 39.00 us | 984.00 us | 1.10 ms | 950.00 us | 116.00 us | 246.00 us | 50.00 us | 16723 | 12 | 34474 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 3 | 230.85 | 1187 |
| mask_excess_over_stage_target_us | 0 | 27.92 | 430 |
| ccl_excess_over_stage_target_us | 0 | 16.79 | 340 |
| roi_excess_over_stage_target_us | 0 | 81.56 | 1120 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 9 |
| ccl | 15 |
| roi | 15 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 108 | 4.19 ms | roi_bound | 986.00 us | 1.08 ms | 2.12 ms | -1.19 ms | 114.00 us | 270.00 us | -1.12 ms | 3930 | 7 | 7 | 18933 | 4 | 50.21% | 87.07% | 3 | 2 | 16881 | 4412 | 12018 | 451 | 16047 | 12990 | 12990 | 0 | 0 | 521 | 482 |
| 38 | 3.92 ms | mixed | 1.03 ms | 1.69 ms | 1.20 ms | -922.00 us | 67.00 us | -340.00 us | -198.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.38% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.81 ms | roi_bound | 1.06 ms | 1.09 ms | 1.65 ms | -810.00 us | 35.00 us | 257.00 us | -651.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 84.91% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 20 | 3.41 ms | roi_bound | 1.04 ms | 1.22 ms | 1.16 ms | -414.00 us | 59.00 us | 134.00 us | -156.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 72.66% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 21 | 3.41 ms | mask_bound | 1.51 ms | 1.15 ms | 752.00 us | -407.00 us | -408.00 us | 203.00 us | 248.00 us | 3923 | 9 | 9 | 20225 | 8 | 92.24% | 80.58% | 1 | 0 | 18320 | 4481 | 13335 | 504 | 17511 | 14438 | 14438 | 0 | 0 | 599 | 558 |
| 121 | 3.41 ms | roi_bound | 985.00 us | 1.29 ms | 1.13 ms | -407.00 us | 115.00 us | 60.00 us | -131.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.12% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 27 | 3.40 ms | mixed | 976.00 us | 1.39 ms | 1.03 ms | -400.00 us | 124.00 us | -38.00 us | -35.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.54% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 199 | 3.38 ms | roi_bound | 1.07 ms | 1.03 ms | 1.28 ms | -385.00 us | 34.00 us | 315.00 us | -284.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.44% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 161 | 3.36 ms | roi_bound | 985.00 us | 1.14 ms | 1.23 ms | -356.00 us | 115.00 us | 212.00 us | -232.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.63% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 49 | 3.33 ms | roi_bound | 987.00 us | 1.28 ms | 1.06 ms | -331.00 us | 113.00 us | 67.00 us | -60.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.39% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 986.00 us | 1.33 ms | 962.00 us | -277.00 us | 114.00 us | 22.00 us | 38.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.91% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 117 | 3.27 ms | roi_bound | 983.00 us | 1.19 ms | 1.09 ms | -266.00 us | 117.00 us | 157.00 us | -90.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 75.68% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 974.00 us | 1.33 ms | 947.00 us | -251.00 us | 126.00 us | 22.00 us | 53.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.23% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 163 | 3.24 ms | roi_bound | 1.05 ms | 1.11 ms | 1.07 ms | -238.00 us | 49.00 us | 236.00 us | -72.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 77.98% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 0 | 3.22 ms | mask_bound | 1.24 ms | 1.19 ms | 791.00 us | -223.00 us | -142.00 us | 162.00 us | 209.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.83% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 4 | 3.20 ms | mask_bound | 1.53 ms | 1.07 ms | 595.00 us | -198.00 us | -430.00 us | 278.00 us | 405.00 us | 2664 | 8 | 8 | 15958 | 6 | 88.60% | 80.33% | 2 | 0 | 17673 | 3174 | 14009 | 490 | 16826 | 15081 | 15081 | 0 | 0 | 582 | 510 |
| 28 | 3.20 ms | ccl_bound | 977.00 us | 1.46 ms | 762.00 us | -198.00 us | 123.00 us | -108.00 us | 238.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.31% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 160 | 3.19 ms | roi_bound | 992.00 us | 1.16 ms | 1.04 ms | -190.00 us | 108.00 us | 195.00 us | -42.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.90% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 116 | 3.17 ms | aggregate_under_stage_targets | 986.00 us | 1.22 ms | 966.00 us | -167.00 us | 114.00 us | 135.00 us | 34.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.57% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 36 | 3.16 ms | ccl_bound | 999.00 us | 1.38 ms | 783.00 us | -162.00 us | 101.00 us | -29.00 us | 217.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 80.97% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 4 | 3.20 ms | mask_bound | 1.53 ms | 1.07 ms | 595.00 us | -198.00 us | -430.00 us | 278.00 us | 405.00 us | 2664 | 8 | 8 | 15958 | 6 | 88.60% | 80.33% | 2 | 0 | 17673 | 3174 | 14009 | 490 | 16826 | 15081 | 15081 | 0 | 0 | 582 | 510 |
| 21 | 3.41 ms | mask_bound | 1.51 ms | 1.15 ms | 752.00 us | -407.00 us | -408.00 us | 203.00 us | 248.00 us | 3923 | 9 | 9 | 20225 | 8 | 92.24% | 80.58% | 1 | 0 | 18320 | 4481 | 13335 | 504 | 17511 | 14438 | 14438 | 0 | 0 | 599 | 558 |
| 127 | 2.77 ms | on_target | 1.24 ms | 1.13 ms | 393.00 us | 233.00 us | -143.00 us | 220.00 us | 607.00 us | 4076 | 5 | 5 | 13080 | 3 | 51.80% | 51.65% | 2 | 1 | 16233 | 4591 | 11156 | 486 | 15398 | 12215 | 12215 | 0 | 0 | 573 | 515 |
| 0 | 3.22 ms | mask_bound | 1.24 ms | 1.19 ms | 791.00 us | -223.00 us | -142.00 us | 162.00 us | 209.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.83% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 110 | 3.02 ms | mask_bound | 1.21 ms | 1.30 ms | 515.00 us | -24.00 us | -109.00 us | 50.00 us | 485.00 us | 5125 | 6 | 6 | 16649 | 4 | 59.91% | 64.85% | 2 | 1 | 19721 | 5619 | 13645 | 457 | 18884 | 14634 | 14634 | 0 | 0 | 532 | 494 |
| 181 | 2.72 ms | on_target | 1.20 ms | 1.16 ms | 365.00 us | 278.00 us | -95.00 us | 188.00 us | 635.00 us | 4253 | 5 | 5 | 13534 | 3 | 39.19% | 43.56% | 2 | 1 | 17880 | 4799 | 12527 | 554 | 17047 | 13712 | 13712 | 0 | 0 | 631 | 546 |
| 146 | 2.90 ms | on_target | 1.13 ms | 1.14 ms | 623.00 us | 103.00 us | -29.00 us | 207.00 us | 377.00 us | 4112 | 8 | 8 | 23667 | 5 | 61.92% | 53.45% | 3 | 2 | 15917 | 4678 | 10679 | 560 | 15100 | 11887 | 11887 | 0 | 0 | 648 | 566 |
| 162 | 2.91 ms | on_target | 1.10 ms | 1.11 ms | 698.00 us | 89.00 us | 0 ns | 237.00 us | 302.00 us | 4501 | 7 | 7 | 21590 | 6 | 93.70% | 80.37% | 1 | 0 | 16676 | 5072 | 11080 | 524 | 15866 | 12244 | 12244 | 0 | 0 | 640 | 571 |
| 90 | 2.83 ms | on_target | 1.10 ms | 1.03 ms | 706.00 us | 166.00 us | 1.00 us | 322.00 us | 294.00 us | 3868 | 6 | 6 | 21176 | 4 | 74.22% | 74.07% | 2 | 1 | 15696 | 4295 | 10975 | 426 | 14894 | 11883 | 11883 | 0 | 0 | 482 | 427 |
| 6 | 2.60 ms | on_target | 1.09 ms | 1.03 ms | 473.00 us | 404.00 us | 10.00 us | 317.00 us | 527.00 us | 2692 | 5 | 5 | 16160 | 4 | 55.81% | 58.13% | 1 | 0 | 16975 | 3163 | 13370 | 442 | 16154 | 14339 | 14339 | 0 | 0 | 527 | 471 |
| 198 | 2.88 ms | on_target | 1.07 ms | 1.05 ms | 753.00 us | 119.00 us | 29.00 us | 295.00 us | 247.00 us | 3541 | 7 | 7 | 24811 | 5 | 58.78% | 66.66% | 2 | 2 | 16095 | 4085 | 11481 | 529 | 15259 | 12639 | 12639 | 0 | 0 | 629 | 544 |
| 53 | 3.01 ms | aggregate_under_stage_targets | 1.07 ms | 1.32 ms | 619.00 us | -12.00 us | 32.00 us | 26.00 us | 381.00 us | 5421 | 8 | 8 | 16169 | 7 | 90.36% | 81.42% | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 199 | 3.38 ms | roi_bound | 1.07 ms | 1.03 ms | 1.28 ms | -385.00 us | 34.00 us | 315.00 us | -284.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.44% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 3 | 3.81 ms | roi_bound | 1.06 ms | 1.09 ms | 1.65 ms | -810.00 us | 35.00 us | 257.00 us | -651.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 84.91% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 71 | 2.79 ms | on_target | 1.06 ms | 1.07 ms | 658.00 us | 208.00 us | 39.00 us | 278.00 us | 342.00 us | 4170 | 8 | 8 | 18936 | 7 | 88.08% | 80.24% | 1 | 0 | 15944 | 4591 | 10960 | 393 | 15120 | 11809 | 11809 | 0 | 0 | 456 | 421 |
| 163 | 3.24 ms | roi_bound | 1.05 ms | 1.11 ms | 1.07 ms | -238.00 us | 49.00 us | 236.00 us | -72.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 77.98% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 109 | 2.67 ms | on_target | 1.05 ms | 1.19 ms | 426.00 us | 335.00 us | 53.00 us | 159.00 us | 574.00 us | 4625 | 5 | 5 | 13762 | 4 | 77.21% | 72.76% | 1 | 0 | 18573 | 5143 | 12939 | 491 | 17743 | 13981 | 13981 | 0 | 0 | 551 | 518 |
| 20 | 3.41 ms | roi_bound | 1.04 ms | 1.22 ms | 1.16 ms | -414.00 us | 59.00 us | 134.00 us | -156.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 72.66% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 164 | 3.02 ms | aggregate_under_stage_targets | 1.04 ms | 1.07 ms | 914.00 us | -23.00 us | 61.00 us | 281.00 us | 86.00 us | 4197 | 11 | 11 | 28866 | 9 | 81.06% | 75.05% | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |
| 5 | 2.87 ms | on_target | 1.04 ms | 1.09 ms | 745.00 us | 128.00 us | 62.00 us | 262.00 us | 255.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 63.75% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.03 ms | 1.69 ms | 1.20 ms | -922.00 us | 67.00 us | -340.00 us | -198.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.38% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.93 ms | on_target | 992.00 us | 1.51 ms | 421.00 us | 72.00 us | 108.00 us | -165.00 us | 579.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.27% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.20 ms | ccl_bound | 977.00 us | 1.46 ms | 762.00 us | -198.00 us | 123.00 us | -108.00 us | 238.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.31% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.11 ms | ccl_bound | 1.01 ms | 1.45 ms | 650.00 us | -106.00 us | 92.00 us | -97.00 us | 350.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.23% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.88 ms | on_target | 976.00 us | 1.42 ms | 480.00 us | 125.00 us | 124.00 us | -68.00 us | 520.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.25% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.94 ms | on_target | 996.00 us | 1.42 ms | 526.00 us | 62.00 us | 104.00 us | -65.00 us | 474.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.22% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.08 ms | ccl_bound | 987.00 us | 1.39 ms | 703.00 us | -84.00 us | 113.00 us | -43.00 us | 297.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.47% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 32 | 2.69 ms | on_target | 977.00 us | 1.39 ms | 326.00 us | 305.00 us | 123.00 us | -41.00 us | 674.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.73% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 40 | 2.96 ms | on_target | 986.00 us | 1.39 ms | 581.00 us | 43.00 us | 114.00 us | -39.00 us | 419.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.70% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 27 | 3.40 ms | mixed | 976.00 us | 1.39 ms | 1.03 ms | -400.00 us | 124.00 us | -38.00 us | -35.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.54% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.16 ms | ccl_bound | 999.00 us | 1.38 ms | 783.00 us | -162.00 us | 101.00 us | -29.00 us | 217.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 80.97% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 35 | 2.97 ms | on_target | 974.00 us | 1.37 ms | 625.00 us | 26.00 us | 126.00 us | -24.00 us | 375.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.72% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.89 ms | on_target | 986.00 us | 1.36 ms | 541.00 us | 110.00 us | 114.00 us | -13.00 us | 459.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.31% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 34 | 3.13 ms | aggregate_under_stage_targets | 972.00 us | 1.35 ms | 813.00 us | -132.00 us | 128.00 us | 3.00 us | 187.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 66.42% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 55 | 2.98 ms | on_target | 992.00 us | 1.33 ms | 650.00 us | 22.00 us | 108.00 us | 15.00 us | 350.00 us | 5482 | 9 | 9 | 18187 | 7 | 83.48% | 75.84% | 2 | 1 | 19908 | 6051 | 13352 | 505 | 19083 | 14469 | 14469 | 0 | 0 | 612 | 569 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 986.00 us | 1.33 ms | 962.00 us | -277.00 us | 114.00 us | 22.00 us | 38.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.91% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 974.00 us | 1.33 ms | 947.00 us | -251.00 us | 126.00 us | 22.00 us | 53.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.23% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 53 | 3.01 ms | aggregate_under_stage_targets | 1.07 ms | 1.32 ms | 619.00 us | -12.00 us | 32.00 us | 26.00 us | 381.00 us | 5421 | 8 | 8 | 16169 | 7 | 90.36% | 81.42% | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 123 | 2.90 ms | on_target | 986.00 us | 1.32 ms | 588.00 us | 102.00 us | 114.00 us | 27.00 us | 412.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 57.65% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 120 | 2.90 ms | on_target | 993.00 us | 1.30 ms | 597.00 us | 104.00 us | 107.00 us | 45.00 us | 403.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.59% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 108 | 4.19 ms | roi_bound | 986.00 us | 1.08 ms | 2.12 ms | -1.19 ms | 114.00 us | 270.00 us | -1.12 ms | 3930 | 7 | 7 | 18933 | 4 | 50.21% | 87.07% | 3 | 2 | 16881 | 4412 | 12018 | 451 | 16047 | 12990 | 12990 | 0 | 0 | 521 | 482 |
| 3 | 3.81 ms | roi_bound | 1.06 ms | 1.09 ms | 1.65 ms | -810.00 us | 35.00 us | 257.00 us | -651.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 84.91% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 199 | 3.38 ms | roi_bound | 1.07 ms | 1.03 ms | 1.28 ms | -385.00 us | 34.00 us | 315.00 us | -284.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.44% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 161 | 3.36 ms | roi_bound | 985.00 us | 1.14 ms | 1.23 ms | -356.00 us | 115.00 us | 212.00 us | -232.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.63% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 3.92 ms | mixed | 1.03 ms | 1.69 ms | 1.20 ms | -922.00 us | 67.00 us | -340.00 us | -198.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.38% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 3.41 ms | roi_bound | 1.04 ms | 1.22 ms | 1.16 ms | -414.00 us | 59.00 us | 134.00 us | -156.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 72.66% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 3.41 ms | roi_bound | 985.00 us | 1.29 ms | 1.13 ms | -407.00 us | 115.00 us | 60.00 us | -131.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.12% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 3.15 ms | roi_bound | 997.00 us | 1.04 ms | 1.11 ms | -149.00 us | 103.00 us | 309.00 us | -110.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 67.02% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.27 ms | roi_bound | 983.00 us | 1.19 ms | 1.09 ms | -266.00 us | 117.00 us | 157.00 us | -90.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 75.68% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 163 | 3.24 ms | roi_bound | 1.05 ms | 1.11 ms | 1.07 ms | -238.00 us | 49.00 us | 236.00 us | -72.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 77.98% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 49 | 3.33 ms | roi_bound | 987.00 us | 1.28 ms | 1.06 ms | -331.00 us | 113.00 us | 67.00 us | -60.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.39% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 3.19 ms | roi_bound | 992.00 us | 1.16 ms | 1.04 ms | -190.00 us | 108.00 us | 195.00 us | -42.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.90% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.40 ms | mixed | 976.00 us | 1.39 ms | 1.03 ms | -400.00 us | 124.00 us | -38.00 us | -35.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.54% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 2.97 ms | on_target | 980.00 us | 992.00 us | 997.00 us | 30.00 us | 120.00 us | 358.00 us | 3.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.73% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 116 | 3.17 ms | aggregate_under_stage_targets | 986.00 us | 1.22 ms | 966.00 us | -167.00 us | 114.00 us | 135.00 us | 34.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.57% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 986.00 us | 1.33 ms | 962.00 us | -277.00 us | 114.00 us | 22.00 us | 38.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.91% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 153 | 3.16 ms | aggregate_under_stage_targets | 998.00 us | 1.20 ms | 954.00 us | -157.00 us | 102.00 us | 146.00 us | 46.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.65% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 984.00 us | 1.10 ms | 950.00 us | -39.00 us | 116.00 us | 246.00 us | 50.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 58.73% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 974.00 us | 1.33 ms | 947.00 us | -251.00 us | 126.00 us | 22.00 us | 53.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.23% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 130 | 2.99 ms | on_target | 982.00 us | 1.08 ms | 924.00 us | 13.00 us | 118.00 us | 271.00 us | 76.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 64.82% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.41 ms | roi_bound | 985.00 us | 1.29 ms | 1.13 ms | -407.00 us | 115.00 us | 60.00 us | -131.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.12% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.81 ms | roi_bound | 1.06 ms | 1.09 ms | 1.65 ms | -810.00 us | 35.00 us | 257.00 us | -651.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 84.91% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.27 ms | roi_bound | 983.00 us | 1.19 ms | 1.09 ms | -266.00 us | 117.00 us | 157.00 us | -90.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 75.68% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 986.00 us | 1.33 ms | 962.00 us | -277.00 us | 114.00 us | 22.00 us | 38.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.91% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.99 ms | on_target | 982.00 us | 1.08 ms | 924.00 us | 13.00 us | 118.00 us | 271.00 us | 76.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 64.82% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 3.02 ms | aggregate_under_stage_targets | 1.03 ms | 1.15 ms | 851.00 us | -24.00 us | 73.00 us | 205.00 us | 149.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 56.87% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.17 ms | aggregate_under_stage_targets | 986.00 us | 1.22 ms | 966.00 us | -167.00 us | 114.00 us | 135.00 us | 34.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.57% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.36 ms | roi_bound | 985.00 us | 1.14 ms | 1.23 ms | -356.00 us | 115.00 us | 212.00 us | -232.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.63% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.80 ms | on_target | 987.00 us | 1.02 ms | 792.00 us | 196.00 us | 113.00 us | 326.00 us | 208.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 62.37% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.38 ms | roi_bound | 1.07 ms | 1.03 ms | 1.28 ms | -385.00 us | 34.00 us | 315.00 us | -284.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.44% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.19 ms | roi_bound | 992.00 us | 1.16 ms | 1.04 ms | -190.00 us | 108.00 us | 195.00 us | -42.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.90% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.15 ms | roi_bound | 997.00 us | 1.04 ms | 1.11 ms | -149.00 us | 103.00 us | 309.00 us | -110.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 67.02% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 984.00 us | 1.10 ms | 950.00 us | -39.00 us | 116.00 us | 246.00 us | 50.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 58.73% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.41 ms | roi_bound | 1.04 ms | 1.22 ms | 1.16 ms | -414.00 us | 59.00 us | 134.00 us | -156.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 72.66% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.33 ms | roi_bound | 987.00 us | 1.28 ms | 1.06 ms | -331.00 us | 113.00 us | 67.00 us | -60.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.39% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.92 ms | mixed | 1.03 ms | 1.69 ms | 1.20 ms | -922.00 us | 67.00 us | -340.00 us | -198.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.38% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.91 ms | on_target | 994.00 us | 1.04 ms | 875.00 us | 90.00 us | 106.00 us | 310.00 us | 125.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 86.40% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.97 ms | on_target | 980.00 us | 992.00 us | 997.00 us | 30.00 us | 120.00 us | 358.00 us | 3.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.73% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.74 ms | on_target | 976.00 us | 1.02 ms | 735.00 us | 264.00 us | 124.00 us | 327.00 us | 265.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 53.06% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 974.00 us | 1.33 ms | 947.00 us | -251.00 us | 126.00 us | 22.00 us | 53.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.23% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.03 ms | 1.69 ms | 1.20 ms | -922.00 us | 67.00 us | -340.00 us | -198.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.38% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.93 ms | on_target | 992.00 us | 1.51 ms | 421.00 us | 72.00 us | 108.00 us | -165.00 us | 579.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.27% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.20 ms | ccl_bound | 977.00 us | 1.46 ms | 762.00 us | -198.00 us | 123.00 us | -108.00 us | 238.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.31% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.88 ms | on_target | 976.00 us | 1.42 ms | 480.00 us | 125.00 us | 124.00 us | -68.00 us | 520.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.25% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.11 ms | ccl_bound | 1.01 ms | 1.45 ms | 650.00 us | -106.00 us | 92.00 us | -97.00 us | 350.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.23% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.94 ms | on_target | 996.00 us | 1.42 ms | 526.00 us | 62.00 us | 104.00 us | -65.00 us | 474.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.22% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 974.00 us | 1.33 ms | 947.00 us | -251.00 us | 126.00 us | 22.00 us | 53.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.23% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.08 ms | ccl_bound | 987.00 us | 1.39 ms | 703.00 us | -84.00 us | 113.00 us | -43.00 us | 297.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.47% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.96 ms | on_target | 986.00 us | 1.39 ms | 581.00 us | 43.00 us | 114.00 us | -39.00 us | 419.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.70% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 986.00 us | 1.33 ms | 962.00 us | -277.00 us | 114.00 us | 22.00 us | 38.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.91% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.12 ms | aggregate_under_stage_targets | 983.00 us | 1.30 ms | 839.00 us | -120.00 us | 117.00 us | 53.00 us | 161.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 65.79% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.69 ms | on_target | 977.00 us | 1.39 ms | 326.00 us | 305.00 us | 123.00 us | -41.00 us | 674.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.73% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.90 ms | on_target | 986.00 us | 1.32 ms | 588.00 us | 102.00 us | 114.00 us | 27.00 us | 412.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 57.65% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.87 ms | on_target | 979.00 us | 1.28 ms | 617.00 us | 127.00 us | 121.00 us | 73.00 us | 383.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 55.10% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.40 ms | mixed | 976.00 us | 1.39 ms | 1.03 ms | -400.00 us | 124.00 us | -38.00 us | -35.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.54% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.16 ms | ccl_bound | 999.00 us | 1.38 ms | 783.00 us | -162.00 us | 101.00 us | -29.00 us | 217.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 80.97% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.06 ms | aggregate_under_stage_targets | 974.00 us | 1.25 ms | 828.00 us | -57.00 us | 126.00 us | 96.00 us | 172.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.92% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.90 ms | on_target | 993.00 us | 1.30 ms | 597.00 us | 104.00 us | 107.00 us | 45.00 us | 403.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.59% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 2.97 ms | on_target | 974.00 us | 1.37 ms | 625.00 us | 26.00 us | 126.00 us | -24.00 us | 375.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.72% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.89 ms | on_target | 986.00 us | 1.36 ms | 541.00 us | 110.00 us | 114.00 us | -13.00 us | 459.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.31% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.03 ms | 1.69 ms | 1.20 ms | -922.00 us | 67.00 us | -340.00 us | -198.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.38% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.93 ms | on_target | 992.00 us | 1.51 ms | 421.00 us | 72.00 us | 108.00 us | -165.00 us | 579.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.27% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.20 ms | ccl_bound | 977.00 us | 1.46 ms | 762.00 us | -198.00 us | 123.00 us | -108.00 us | 238.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.31% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.11 ms | ccl_bound | 1.01 ms | 1.45 ms | 650.00 us | -106.00 us | 92.00 us | -97.00 us | 350.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.23% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.88 ms | on_target | 976.00 us | 1.42 ms | 480.00 us | 125.00 us | 124.00 us | -68.00 us | 520.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.25% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.94 ms | on_target | 996.00 us | 1.42 ms | 526.00 us | 62.00 us | 104.00 us | -65.00 us | 474.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.22% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.08 ms | ccl_bound | 987.00 us | 1.39 ms | 703.00 us | -84.00 us | 113.00 us | -43.00 us | 297.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.47% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.40 ms | mixed | 976.00 us | 1.39 ms | 1.03 ms | -400.00 us | 124.00 us | -38.00 us | -35.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.54% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 2.97 ms | on_target | 974.00 us | 1.37 ms | 625.00 us | 26.00 us | 126.00 us | -24.00 us | 375.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.72% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.69 ms | on_target | 977.00 us | 1.39 ms | 326.00 us | 305.00 us | 123.00 us | -41.00 us | 674.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.73% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.16 ms | ccl_bound | 999.00 us | 1.38 ms | 783.00 us | -162.00 us | 101.00 us | -29.00 us | 217.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 80.97% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.13 ms | aggregate_under_stage_targets | 972.00 us | 1.35 ms | 813.00 us | -132.00 us | 128.00 us | 3.00 us | 187.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 66.42% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.89 ms | on_target | 986.00 us | 1.36 ms | 541.00 us | 110.00 us | 114.00 us | -13.00 us | 459.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.31% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.96 ms | on_target | 986.00 us | 1.39 ms | 581.00 us | 43.00 us | 114.00 us | -39.00 us | 419.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.70% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 986.00 us | 1.33 ms | 962.00 us | -277.00 us | 114.00 us | 22.00 us | 38.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.91% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 974.00 us | 1.33 ms | 947.00 us | -251.00 us | 126.00 us | 22.00 us | 53.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.23% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.90 ms | on_target | 986.00 us | 1.32 ms | 588.00 us | 102.00 us | 114.00 us | 27.00 us | 412.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 57.65% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.80 ms | on_target | 1.00 ms | 1.30 ms | 504.00 us | 196.00 us | 98.00 us | 53.00 us | 496.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.20% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.90 ms | on_target | 993.00 us | 1.30 ms | 597.00 us | 104.00 us | 107.00 us | 45.00 us | 403.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.59% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.93 ms | on_target | 1.02 ms | 1.30 ms | 612.00 us | 71.00 us | 81.00 us | 53.00 us | 388.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 70.26% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

