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
| estimated_total | 2.80 ms | 2.79 ms | 3.34 ms | 3.92 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 996.50 us | 1.09 ms | 1.44 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.16 ms | 1.14 ms | 1.42 ms | 1.72 ms |
| run_length_ccl_scan | 1.12 ms | 1.11 ms | 1.37 ms | 1.66 ms |
| run_length_ccl_finalize | 36.56 us | 35.91 us | 49.94 us | 62.85 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 36.56 us | 35.91 us | 49.94 us | 62.85 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 631.88 us | 613.96 us | 1.05 ms | 1.61 ms |
| roi_decode | 10.89 us | 9.70 us | 24.52 us | 42.83 us |
| roi_prefilter_candidate_decode_total | 643.41 us | 627.11 us | 1.08 ms | 1.61 ms |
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
| > 2.50 ms | 169 |
| > 3.00 ms | 44 |
| > 3.50 ms | 2 |
| > 4.00 ms | 0 |
| real max | 3.92 ms |
| diagnostic max without single slowest frame | 3.74 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 2 |
| ccl_bound | 8 |
| roi_bound | 9 |
| mixed | 2 |
| aggregate_under_stage_targets | 23 |
| total | 44 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 2 |
| ccl | 8 |
| roi | 9 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 23 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 44 |
| avg_zero_quad_area_share | 75.80% |
| avg_zero_quad_time_share | 70.08% |
| frames_zero_quad_area_ge_75pct | 26 |
| frames_zero_quad_time_ge_75pct | 20 |
| avg_zero_quad_rois | 7.50 |

- ROI tail class thresholds: `high_zero_quad` means zero-quad ROI time >= 75.00%; `large_area` means merged ROI area >= 40000 px.

| ROI Tail Class | Over-3ms Frames |
| --- | ---: |
| high_zero_quad | 17 |
| large_area | 3 |
| mixed_high_zero_quad_large_area | 3 |
| mixed_or_moderate | 21 |

| ROI Tail Class | mask_bound | ccl_bound | roi_bound | mixed | aggregate_under_stage_targets |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 1 | 4 | 2 | 2 | 8 |
| large_area | 0 | 1 | 1 | 0 | 1 |
| mixed_high_zero_quad_large_area | 0 | 0 | 2 | 0 | 1 |
| mixed_or_moderate | 1 | 3 | 4 | 0 | 13 |

| ROI Tail Class | Frames | Avg Total | Avg Mask | Avg CCL | Avg ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 17 | 3.20 ms | 1.03 ms | 1.29 ms | 882.00 us |
| large_area | 3 | 3.25 ms | 989.00 us | 1.26 ms | 1.00 ms |
| mixed_high_zero_quad_large_area | 3 | 3.46 ms | 1.06 ms | 1.19 ms | 1.21 ms |
| mixed_or_moderate | 21 | 3.15 ms | 1.02 ms | 1.24 ms | 886.00 us |

| ROI Tail Class | Frames | P95 Total | P95 Mask | P95 CCL | P95 ROI | Dominant P95 Stage |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| high_zero_quad | 17 | 3.92 ms | 1.44 ms | 1.72 ms | 1.20 ms | ccl |
| large_area | 3 | 3.43 ms | 997.00 us | 1.35 ms | 1.13 ms | ccl |
| mixed_high_zero_quad_large_area | 3 | 3.74 ms | 1.08 ms | 1.25 ms | 1.60 ms | roi |
| mixed_or_moderate | 21 | 3.37 ms | 1.10 ms | 1.37 ms | 1.13 ms | ccl |

| ROI Tail Class | Frames | Max Total | Total Frame | Max Mask | Mask Frame | Max CCL | CCL Frame | Max ROI | ROI Frame | Dominant Max Stage |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| high_zero_quad | 17 | 3.92 ms | 38 | 1.44 ms | 9 | 1.72 ms | 38 | 1.20 ms | 199 | ccl |
| large_area | 3 | 3.43 ms | 121 | 997.00 us | 130 | 1.35 ms | 124 | 1.13 ms | 121 | ccl |
| mixed_high_zero_quad_large_area | 3 | 3.74 ms | 3 | 1.08 ms | 117 | 1.25 ms | 116 | 1.60 ms | 3 | roi |
| mixed_or_moderate | 21 | 3.43 ms | 161 | 1.26 ms | 0 | 1.50 ms | 37 | 1.23 ms | 161 | ccl |

| Stable Dominant Stage | Matching ROI Tail Classes |
| --- | --- |
| mask | none |
| ccl | high_zero_quad, large_area, mixed_or_moderate |
| roi | mixed_high_zero_quad_large_area |

| ROI Tail Class | Dominant P95 Stage | Dominant Max Stage | Mismatch |
| --- | --- | --- | --- |
| high_zero_quad | ccl | ccl | no |
| large_area | ccl | ccl | no |
| mixed_high_zero_quad_large_area | roi | roi | no |
| mixed_or_moderate | ccl | ccl | no |

| ROI Tail Class | Diagnostic Implementation Implication |
| --- | --- |
| high_zero_quad | Prioritize no-candidate ROI scan/setup reduction; preserve all ROIs and contour outputs. |
| large_area | Prioritize broad ROI row-scan cost and area-proportional work; do not cap or shrink valid ROI coverage. |
| mixed_high_zero_quad_large_area | Prioritize reusable ROI scratch/setup plus row-scan reduction before run-list input experiments. |
| mixed_or_moderate | Treat as distributed pressure; look for common overhead and mask/CCL/ROI shaving rather than class-specific shortcuts. |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 2 | 9.50 | 23104.00 | 24264 | 9 | 8.00 | 88.66% | 79.32% | 84.89% | 9 | 1 |
| ccl_bound | 8 | 9.62 | 23637.75 | 44015 | 124 | 7.12 | 73.98% | 67.74% | 88.30% | 30 | 4 |
| roi_bound | 9 | 10.22 | 40895.44 | 57681 | 121 | 7.67 | 71.37% | 66.07% | 85.35% | 3 | 4 |
| mixed | 2 | 13.50 | 29478.50 | 30351 | 38 | 11.50 | 92.04% | 82.11% | 83.29% | 38 | 2 |
| aggregate_under_stage_targets | 23 | 9.65 | 27095.30 | 43921 | 130 | 7.17 | 75.63% | 70.62% | 84.94% | 7 | 9 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound max_area | high_zero_quad | 9 | 3.44 ms | 1.44 ms | 1.09 ms | 907.00 us | 17250 | 20.67% | 76.50% | 2.82% | 10 | 24264 | 10 | 24264 | 3780 | 9 | 95.93% | 84.89% | 3014 |
| ccl_bound max_area | large_area | 124 | 3.29 ms | 983.00 us | 1.35 ms | 949.00 us | 20882 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 2 | 11.90% | 20.33% | 6118 |
| ccl_bound max_zero_quad_time | high_zero_quad | 30 | 3.11 ms | 981.00 us | 1.42 ms | 710.00 us | 22296 | 30.74% | 66.91% | 2.34% | 8 | 17452 | 8 | 17452 | 3420 | 8 | 100.00% | 88.30% | 6244 |
| roi_bound max_area | large_area | 121 | 3.43 ms | 987.00 us | 1.31 ms | 1.13 ms | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 6 | 88.21% | 72.83% | 5549 |
| roi_bound max_zero_quad_time | mixed_high_zero_quad_large_area | 3 | 3.74 ms | 1.04 ms | 1.09 ms | 1.60 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.35% | 2748 |
| mixed max_area | high_zero_quad | 38 | 3.92 ms | 1.01 ms | 1.72 ms | 1.19 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 83.29% | 7905 |
| aggregate_under_stage_targets max_area | large_area | 130 | 3.04 ms | 997.00 us | 1.12 ms | 925.00 us | 15991 | 27.62% | 68.76% | 3.61% | 9 | 43921 | 9 | 43921 | 26565 | 6 | 81.18% | 64.32% | 3807 |
| aggregate_under_stage_targets max_zero_quad_time | high_zero_quad | 7 | 3.01 ms | 1.04 ms | 1.08 ms | 890.00 us | 16830 | 19.76% | 77.62% | 2.60% | 10 | 30125 | 10 | 30125 | 13260 | 10 | 100.00% | 84.94% | 2854 |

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
| total | 38 | 3.92 ms | 1.01 ms | 1.72 ms | 1.19 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 83.29% | 7905 |
| ccl | 38 | 3.92 ms | 1.01 ms | 1.72 ms | 1.19 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 83.29% | 7905 |
| roi | 3 | 3.74 ms | 1.04 ms | 1.09 ms | 1.60 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.35% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | 1.72 ms | 1.19 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | 1.72 ms | 1.19 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.74 ms | 1.09 ms | 1.60 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.74 ms | 1.04 ms | 1.09 ms | 1.60 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.35% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.43 ms | 1.00 ms | 1.20 ms | 1.23 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 41.42% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.23 ms | 998.00 us | 1.04 ms | 1.20 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 76.19% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.15 ms | 986.00 us | 1.05 ms | 1.10 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 66.90% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.60 ms
- merged_rois: 13
- merged_roi_area: 51782
- largest_roi_area: 16368

| Rank | ROI Area | Share |
| ---: | ---: | ---: |
| 1 | 16368 | 31.60% |
| 2 | 13254 | 25.59% |
| 3 | 3690 | 7.12% |
| 4 | 2835 | 5.47% |
| 5 | 2700 | 5.21% |
| 6 | 2124 | 4.10% |
| 7 | 2100 | 4.05% |
| 8 | 2080 | 4.01% |


## Worst ROI Frame Timing Breakdown

- frame: 3
- roi_time: 1.60 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 392.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.42% | 31.60% |
| 2 | 342.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.30% | 25.59% |
| 3 | 113.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.04% | 7.12% |
| 4 | 90.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.60% | 5.47% |
| 5 | 86.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.35% | 5.21% |
| 6 | 65.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.04% | 4.01% |
| 7 | 61.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.80% | 4.05% |
| 8 | 59.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.67% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 72.37 ms | 81.56% | 367 | 16.36 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 88.73 ms | 65.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.05 ms | 63.06% | 72 | 5.89 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 15.94 ms | 118.00 us | 20 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.32 ms | 70.74% | 2 | 959.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.28 ms | 409.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 485.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 431.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 1.08% |
| 3 | 415.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.48% | 1.57% |
| 4 | 392.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.03% |
| 5 | 361.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.45% |
| 6 | 342.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 2.86% |
| 7 | 341.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.26% |
| 8 | 309.00 us | 8610 | 2480 | 28.80% | 519 | 2325 | 2 | 68 | 0.36% | 3.62% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.74 ms | 1.60 ms | 1.37 ms | 85.35% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 3.92 ms | 1.19 ms | 992.00 us | 83.29% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 3.23 ms | 1.20 ms | 912.00 us | 76.19% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 3.36 ms | 1.07 ms | 892.00 us | 83.36% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 27 | 3.48 ms | 1.05 ms | 849.00 us | 80.93% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 6 | 20 | 3.33 ms | 1.13 ms | 832.00 us | 73.56% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 7 | 121 | 3.43 ms | 1.13 ms | 823.00 us | 72.83% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 8 | 117 | 3.38 ms | 1.07 ms | 817.00 us | 76.14% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 116 | 3.26 ms | 951.00 us | 798.00 us | 83.91% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 9 | 3.44 ms | 907.00 us | 770.00 us | 84.89% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |
| 11 | 163 | 3.04 ms | 938.00 us | 765.00 us | 81.55% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 7 | 3.01 ms | 890.00 us | 756.00 us | 84.94% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.37 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 992.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 912.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 892.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 27 | 849.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 6 | 20 | 832.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 7 | 121 | 823.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 8 | 117 | 817.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.77 ms | 217.00 us | 84.00 us | 493.00 us |
| 4-7 | 125 | 672 | 1751330 | 53.95 ms | 431.00 us | 80.00 us | 823.00 us |
| 8-11 | 29 | 259 | 639834 | 20.16 ms | 695.00 us | 77.00 us | 1.37 ms |
| 12+ | 1 | 12 | 26041 | 849.00 us | 849.00 us | 70.00 us | 849.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 40.38 us | 36.00 us | 69.00 us | 245.00 us | 42.73 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 40.07 us | 36.00 us | 69.00 us | 245.00 us | 42.40 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 33.01 us | 30.00 us | 55.00 us | 226.00 us | 34.92 ms |
| quad_filter | 3.02 us | 3.00 us | 6.00 us | 21.00 us | 3.19 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2869 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 116 | 3.26 ms | 261.00 us | 1.06 ms | 1.25 ms | 951.00 us | 39.00 us | 102.00 us | 49.00 us | 18987 | 6 | 40701 |
| 173 | 3.16 ms | 159.00 us | 1.09 ms | 1.19 ms | 878.00 us | 6.00 us | 163.00 us | 122.00 us | 17435 | 12 | 27959 |
| 153 | 3.16 ms | 156.00 us | 977.00 us | 1.22 ms | 957.00 us | 123.00 us | 129.00 us | 43.00 us | 18634 | 11 | 28666 |
| 45 | 3.12 ms | 118.00 us | 999.00 us | 1.26 ms | 854.00 us | 101.00 us | 87.00 us | 146.00 us | 19890 | 11 | 24303 |
| 168 | 3.12 ms | 115.00 us | 977.00 us | 1.32 ms | 820.00 us | 123.00 us | 34.00 us | 180.00 us | 20310 | 10 | 25278 |
| 159 | 3.10 ms | 104.00 us | 1.05 ms | 1.18 ms | 873.00 us | 50.00 us | 169.00 us | 127.00 us | 17262 | 12 | 26828 |
| 171 | 3.08 ms | 82.00 us | 975.00 us | 1.28 ms | 821.00 us | 125.00 us | 66.00 us | 179.00 us | 19474 | 9 | 23900 |
| 145 | 3.08 ms | 80.00 us | 1.04 ms | 1.13 ms | 916.00 us | 63.00 us | 224.00 us | 84.00 us | 15901 | 10 | 27124 |
| 113 | 3.07 ms | 73.00 us | 986.00 us | 1.31 ms | 774.00 us | 114.00 us | 38.00 us | 226.00 us | 19526 | 8 | 23637 |
| 115 | 3.07 ms | 73.00 us | 1.10 ms | 1.30 ms | 671.00 us | 3.00 us | 46.00 us | 329.00 us | 19216 | 6 | 24125 |
| 157 | 3.07 ms | 68.00 us | 1.01 ms | 1.12 ms | 931.00 us | 86.00 us | 228.00 us | 69.00 us | 16723 | 12 | 34474 |
| 155 | 3.06 ms | 58.00 us | 978.00 us | 1.23 ms | 848.00 us | 122.00 us | 119.00 us | 152.00 us | 18632 | 10 | 27279 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 8 | 198.70 | 922 |
| mask_excess_over_stage_target_us | 0 | 11.55 | 343 |
| ccl_excess_over_stage_target_us | 0 | 22.52 | 371 |
| roi_excess_over_stage_target_us | 0 | 41.68 | 605 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 12 |
| ccl | 18 |
| roi | 14 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.01 ms | 1.72 ms | 1.19 ms | -922.00 us | 91.00 us | -371.00 us | -191.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.29% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.74 ms | roi_bound | 1.04 ms | 1.09 ms | 1.60 ms | -736.00 us | 63.00 us | 257.00 us | -605.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.35% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 27 | 3.48 ms | mixed | 991.00 us | 1.44 ms | 1.05 ms | -477.00 us | 109.00 us | -86.00 us | -49.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.93% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 9 | 3.44 ms | mask_bound | 1.44 ms | 1.09 ms | 907.00 us | -440.00 us | -343.00 us | 261.00 us | 93.00 us | 3014 | 10 | 10 | 24264 | 9 | 95.93% | 84.89% | 1 | 0 | 17250 | 3566 | 13197 | 487 | 16419 | 14290 | 14290 | 0 | 0 | 606 | 552 |
| 161 | 3.43 ms | roi_bound | 1.00 ms | 1.20 ms | 1.23 ms | -431.00 us | 96.00 us | 154.00 us | -231.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.42% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 121 | 3.43 ms | roi_bound | 987.00 us | 1.31 ms | 1.13 ms | -430.00 us | 113.00 us | 37.00 us | -130.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.83% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 117 | 3.38 ms | roi_bound | 1.08 ms | 1.22 ms | 1.07 ms | -377.00 us | 15.00 us | 132.00 us | -73.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.14% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 3.37 ms | roi_bound | 1.03 ms | 1.28 ms | 1.05 ms | -366.00 us | 66.00 us | 73.00 us | -54.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.88% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 49 | 3.36 ms | roi_bound | 974.00 us | 1.31 ms | 1.07 ms | -359.00 us | 126.00 us | 36.00 us | -70.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.36% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 20 | 3.33 ms | roi_bound | 981.00 us | 1.22 ms | 1.13 ms | -335.00 us | 119.00 us | 128.00 us | -131.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.56% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 124 | 3.29 ms | ccl_bound | 983.00 us | 1.35 ms | 949.00 us | -285.00 us | 117.00 us | -2.00 us | 51.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 20.33% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 36 | 3.28 ms | ccl_bound | 1.07 ms | 1.43 ms | 788.00 us | -283.00 us | 32.00 us | -75.00 us | 212.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.94% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 169 | 3.27 ms | ccl_bound | 988.00 us | 1.35 ms | 928.00 us | -269.00 us | 112.00 us | -1.00 us | 72.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.68% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 0 | 3.26 ms | mask_bound | 1.26 ms | 1.21 ms | 789.00 us | -264.00 us | -165.00 us | 140.00 us | 211.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.76% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 116 | 3.26 ms | aggregate_under_stage_targets | 1.06 ms | 1.25 ms | 951.00 us | -261.00 us | 39.00 us | 102.00 us | 49.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 83.91% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 28 | 3.25 ms | ccl_bound | 987.00 us | 1.50 ms | 762.00 us | -245.00 us | 113.00 us | -146.00 us | 238.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.18% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 199 | 3.23 ms | roi_bound | 998.00 us | 1.04 ms | 1.20 ms | -233.00 us | 102.00 us | 313.00 us | -197.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.19% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 37 | 3.22 ms | ccl_bound | 1.02 ms | 1.50 ms | 692.00 us | -216.00 us | 75.00 us | -149.00 us | 308.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 72.68% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 34 | 3.16 ms | ccl_bound | 996.00 us | 1.37 ms | 793.00 us | -161.00 us | 104.00 us | -21.00 us | 207.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.57% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 173 | 3.16 ms | aggregate_under_stage_targets | 1.09 ms | 1.19 ms | 878.00 us | -159.00 us | 6.00 us | 163.00 us | 122.00 us | 4671 | 12 | 12 | 27959 | 7 | 50.42% | 54.10% | 5 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 9 | 3.44 ms | mask_bound | 1.44 ms | 1.09 ms | 907.00 us | -440.00 us | -343.00 us | 261.00 us | 93.00 us | 3014 | 10 | 10 | 24264 | 9 | 95.93% | 84.89% | 1 | 0 | 17250 | 3566 | 13197 | 487 | 16419 | 14290 | 14290 | 0 | 0 | 606 | 552 |
| 0 | 3.26 ms | mask_bound | 1.26 ms | 1.21 ms | 789.00 us | -264.00 us | -165.00 us | 140.00 us | 211.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.76% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 133 | 2.65 ms | on_target | 1.16 ms | 973.00 us | 511.00 us | 351.00 us | -64.00 us | 377.00 us | 489.00 us | 2872 | 6 | 6 | 16734 | 4 | 59.42% | 63.99% | 2 | 2 | 13652 | 3371 | 9788 | 493 | 12862 | 10845 | 10845 | 0 | 0 | 564 | 499 |
| 100 | 2.79 ms | on_target | 1.15 ms | 922.00 us | 712.00 us | 214.00 us | -51.00 us | 428.00 us | 288.00 us | 2943 | 9 | 9 | 21929 | 7 | 72.91% | 73.03% | 2 | 2 | 13495 | 3361 | 9750 | 384 | 12675 | 10599 | 10599 | 0 | 0 | 465 | 418 |
| 22 | 2.85 ms | on_target | 1.12 ms | 1.13 ms | 601.00 us | 148.00 us | -24.00 us | 224.00 us | 399.00 us | 3582 | 7 | 7 | 16498 | 7 | 100.00% | 87.68% | 0 | 0 | 17497 | 4163 | 12820 | 514 | 16695 | 13967 | 13967 | 0 | 0 | 633 | 581 |
| 144 | 2.97 ms | on_target | 1.12 ms | 1.08 ms | 772.00 us | 27.00 us | -18.00 us | 269.00 us | 228.00 us | 3877 | 10 | 10 | 27380 | 6 | 43.34% | 48.70% | 4 | 2 | 15473 | 4353 | 10644 | 476 | 14654 | 11657 | 11657 | 0 | 0 | 537 | 476 |
| 98 | 2.48 ms | on_target | 1.11 ms | 960.00 us | 405.00 us | 524.00 us | -10.00 us | 390.00 us | 595.00 us | 3295 | 6 | 6 | 14131 | 4 | 59.50% | 60.74% | 2 | 2 | 13814 | 3707 | 9708 | 399 | 12999 | 10563 | 10563 | 0 | 0 | 456 | 412 |
| 128 | 2.68 ms | on_target | 1.11 ms | 1.11 ms | 463.00 us | 318.00 us | -9.00 us | 240.00 us | 537.00 us | 4123 | 5 | 5 | 14079 | 4 | 73.15% | 72.57% | 1 | 1 | 16119 | 4606 | 11055 | 458 | 15301 | 12055 | 12055 | 0 | 0 | 542 | 483 |
| 115 | 3.07 ms | aggregate_under_stage_targets | 1.10 ms | 1.30 ms | 671.00 us | -73.00 us | 3.00 us | 46.00 us | 329.00 us | 5110 | 6 | 6 | 24125 | 4 | 73.28% | 70.64% | 2 | 2 | 19216 | 5677 | 13005 | 534 | 18392 | 14145 | 14145 | 0 | 0 | 606 | 567 |
| 173 | 3.16 ms | aggregate_under_stage_targets | 1.09 ms | 1.19 ms | 878.00 us | -159.00 us | 6.00 us | 163.00 us | 122.00 us | 4671 | 12 | 12 | 27959 | 7 | 50.42% | 54.10% | 5 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |
| 117 | 3.38 ms | roi_bound | 1.08 ms | 1.22 ms | 1.07 ms | -377.00 us | 15.00 us | 132.00 us | -73.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.14% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 189 | 2.59 ms | on_target | 1.08 ms | 1.06 ms | 447.00 us | 408.00 us | 21.00 us | 285.00 us | 553.00 us | 3553 | 4 | 4 | 17083 | 2 | 51.22% | 58.61% | 2 | 2 | 15741 | 4130 | 11068 | 543 | 14932 | 12272 | 12272 | 0 | 0 | 661 | 577 |
| 52 | 2.83 ms | on_target | 1.07 ms | 1.34 ms | 408.00 us | 174.00 us | 25.00 us | 8.00 us | 592.00 us | 5111 | 6 | 6 | 10659 | 3 | 57.51% | 57.84% | 3 | 0 | 19970 | 5638 | 13860 | 472 | 19176 | 14902 | 14902 | 0 | 0 | 570 | 527 |
| 36 | 3.28 ms | ccl_bound | 1.07 ms | 1.43 ms | 788.00 us | -283.00 us | 32.00 us | -75.00 us | 212.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.94% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 4 | 2.76 ms | on_target | 1.07 ms | 1.08 ms | 613.00 us | 241.00 us | 34.00 us | 271.00 us | 387.00 us | 2664 | 8 | 8 | 15958 | 6 | 88.60% | 81.56% | 2 | 0 | 17673 | 3174 | 14009 | 490 | 16826 | 15081 | 15081 | 0 | 0 | 582 | 510 |
| 23 | 2.81 ms | on_target | 1.07 ms | 1.11 ms | 631.00 us | 187.00 us | 34.00 us | 235.00 us | 369.00 us | 3466 | 8 | 8 | 14866 | 8 | 100.00% | 81.61% | 0 | 0 | 17400 | 4059 | 12826 | 515 | 16577 | 13980 | 13980 | 0 | 0 | 639 | 593 |
| 39 | 2.99 ms | on_target | 1.06 ms | 1.51 ms | 416.00 us | 9.00 us | 37.00 us | -161.00 us | 584.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.34% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 116 | 3.26 ms | aggregate_under_stage_targets | 1.06 ms | 1.25 ms | 951.00 us | -261.00 us | 39.00 us | 102.00 us | 49.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 83.91% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 66 | 2.67 ms | on_target | 1.06 ms | 1.22 ms | 396.00 us | 328.00 us | 43.00 us | 133.00 us | 604.00 us | 5093 | 6 | 6 | 11299 | 4 | 69.86% | 66.41% | 2 | 0 | 18283 | 5530 | 12323 | 430 | 17466 | 13238 | 13238 | 0 | 0 | 485 | 437 |
| 24 | 2.96 ms | on_target | 1.05 ms | 1.14 ms | 770.00 us | 42.00 us | 50.00 us | 213.00 us | 230.00 us | 3558 | 10 | 10 | 20976 | 9 | 92.79% | 81.29% | 1 | 0 | 17815 | 4144 | 13150 | 521 | 16993 | 14310 | 14310 | 0 | 0 | 639 | 586 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.01 ms | 1.72 ms | 1.19 ms | -922.00 us | 91.00 us | -371.00 us | -191.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.29% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.99 ms | on_target | 1.06 ms | 1.51 ms | 416.00 us | 9.00 us | 37.00 us | -161.00 us | 584.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.34% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 37 | 3.22 ms | ccl_bound | 1.02 ms | 1.50 ms | 692.00 us | -216.00 us | 75.00 us | -149.00 us | 308.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 72.68% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 28 | 3.25 ms | ccl_bound | 987.00 us | 1.50 ms | 762.00 us | -245.00 us | 113.00 us | -146.00 us | 238.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.18% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.92 ms | on_target | 982.00 us | 1.46 ms | 480.00 us | 81.00 us | 118.00 us | -105.00 us | 520.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 80.83% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.95 ms | on_target | 983.00 us | 1.44 ms | 522.00 us | 52.00 us | 117.00 us | -92.00 us | 478.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.26% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 27 | 3.48 ms | mixed | 991.00 us | 1.44 ms | 1.05 ms | -477.00 us | 109.00 us | -86.00 us | -49.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.93% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.28 ms | ccl_bound | 1.07 ms | 1.43 ms | 788.00 us | -283.00 us | 32.00 us | -75.00 us | 212.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.94% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 35 | 3.03 ms | ccl_bound | 985.00 us | 1.42 ms | 625.00 us | -34.00 us | 115.00 us | -73.00 us | 375.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.24% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 30 | 3.11 ms | ccl_bound | 981.00 us | 1.42 ms | 710.00 us | -109.00 us | 119.00 us | -67.00 us | 290.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.30% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 32 | 2.71 ms | on_target | 985.00 us | 1.40 ms | 325.00 us | 287.00 us | 115.00 us | -52.00 us | 675.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.69% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 40 | 2.98 ms | on_target | 1.01 ms | 1.40 ms | 574.00 us | 17.00 us | 89.00 us | -47.00 us | 426.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.03% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 34 | 3.16 ms | ccl_bound | 996.00 us | 1.37 ms | 793.00 us | -161.00 us | 104.00 us | -21.00 us | 207.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.57% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.91 ms | on_target | 1.00 ms | 1.37 ms | 536.00 us | 88.00 us | 95.00 us | -19.00 us | 464.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.58% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 50 | 2.91 ms | on_target | 1.01 ms | 1.36 ms | 538.00 us | 86.00 us | 86.00 us | -10.00 us | 462.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 73.79% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 124 | 3.29 ms | ccl_bound | 983.00 us | 1.35 ms | 949.00 us | -285.00 us | 117.00 us | -2.00 us | 51.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 20.33% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.27 ms | ccl_bound | 988.00 us | 1.35 ms | 928.00 us | -269.00 us | 112.00 us | -1.00 us | 72.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.68% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 111 | 3.00 ms | on_target | 1.03 ms | 1.35 ms | 620.00 us | 0 ns | 67.00 us | 4.00 us | 380.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 71.61% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |
| 123 | 2.92 ms | on_target | 985.00 us | 1.35 ms | 590.00 us | 78.00 us | 115.00 us | 4.00 us | 410.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 60.33% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 52 | 2.83 ms | on_target | 1.07 ms | 1.34 ms | 408.00 us | 174.00 us | 25.00 us | 8.00 us | 592.00 us | 5111 | 6 | 6 | 10659 | 3 | 57.51% | 57.84% | 3 | 0 | 19970 | 5638 | 13860 | 472 | 19176 | 14902 | 14902 | 0 | 0 | 570 | 527 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.74 ms | roi_bound | 1.04 ms | 1.09 ms | 1.60 ms | -736.00 us | 63.00 us | 257.00 us | -605.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.35% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.43 ms | roi_bound | 1.00 ms | 1.20 ms | 1.23 ms | -431.00 us | 96.00 us | 154.00 us | -231.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.42% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.23 ms | roi_bound | 998.00 us | 1.04 ms | 1.20 ms | -233.00 us | 102.00 us | 313.00 us | -197.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.19% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.92 ms | mixed | 1.01 ms | 1.72 ms | 1.19 ms | -922.00 us | 91.00 us | -371.00 us | -191.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.29% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 3.33 ms | roi_bound | 981.00 us | 1.22 ms | 1.13 ms | -335.00 us | 119.00 us | 128.00 us | -131.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.56% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 3.43 ms | roi_bound | 987.00 us | 1.31 ms | 1.13 ms | -430.00 us | 113.00 us | 37.00 us | -130.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.83% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 3.15 ms | roi_bound | 986.00 us | 1.05 ms | 1.10 ms | -146.00 us | 114.00 us | 295.00 us | -103.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.90% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.38 ms | roi_bound | 1.08 ms | 1.22 ms | 1.07 ms | -377.00 us | 15.00 us | 132.00 us | -73.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.14% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 3.36 ms | roi_bound | 974.00 us | 1.31 ms | 1.07 ms | -359.00 us | 126.00 us | 36.00 us | -70.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.36% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 3.37 ms | roi_bound | 1.03 ms | 1.28 ms | 1.05 ms | -366.00 us | 66.00 us | 73.00 us | -54.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.88% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.48 ms | mixed | 991.00 us | 1.44 ms | 1.05 ms | -477.00 us | 109.00 us | -86.00 us | -49.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.93% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 2.98 ms | on_target | 996.00 us | 1.01 ms | 975.00 us | 16.00 us | 104.00 us | 338.00 us | 25.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.71% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 3.16 ms | aggregate_under_stage_targets | 977.00 us | 1.22 ms | 957.00 us | -156.00 us | 123.00 us | 129.00 us | 43.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 69.07% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 3.26 ms | aggregate_under_stage_targets | 1.06 ms | 1.25 ms | 951.00 us | -261.00 us | 39.00 us | 102.00 us | 49.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 83.91% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 124 | 3.29 ms | ccl_bound | 983.00 us | 1.35 ms | 949.00 us | -285.00 us | 117.00 us | -2.00 us | 51.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 20.33% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 163 | 3.04 ms | aggregate_under_stage_targets | 987.00 us | 1.12 ms | 938.00 us | -45.00 us | 113.00 us | 231.00 us | 62.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 81.55% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 157 | 3.07 ms | aggregate_under_stage_targets | 1.01 ms | 1.12 ms | 931.00 us | -68.00 us | 86.00 us | 228.00 us | 69.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.61% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 77 | 2.90 ms | on_target | 984.00 us | 986.00 us | 930.00 us | 100.00 us | 116.00 us | 364.00 us | 70.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 78.92% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 169 | 3.27 ms | ccl_bound | 988.00 us | 1.35 ms | 928.00 us | -269.00 us | 112.00 us | -1.00 us | 72.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.68% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 130 | 3.04 ms | aggregate_under_stage_targets | 997.00 us | 1.12 ms | 925.00 us | -39.00 us | 103.00 us | 234.00 us | 75.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 64.32% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.43 ms | roi_bound | 987.00 us | 1.31 ms | 1.13 ms | -430.00 us | 113.00 us | 37.00 us | -130.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.83% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.74 ms | roi_bound | 1.04 ms | 1.09 ms | 1.60 ms | -736.00 us | 63.00 us | 257.00 us | -605.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.35% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.38 ms | roi_bound | 1.08 ms | 1.22 ms | 1.07 ms | -377.00 us | 15.00 us | 132.00 us | -73.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.14% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.29 ms | ccl_bound | 983.00 us | 1.35 ms | 949.00 us | -285.00 us | 117.00 us | -2.00 us | 51.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 20.33% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 3.04 ms | aggregate_under_stage_targets | 997.00 us | 1.12 ms | 925.00 us | -39.00 us | 103.00 us | 234.00 us | 75.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 64.32% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.98 ms | on_target | 998.00 us | 1.15 ms | 833.00 us | 20.00 us | 102.00 us | 202.00 us | 167.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 57.50% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.26 ms | aggregate_under_stage_targets | 1.06 ms | 1.25 ms | 951.00 us | -261.00 us | 39.00 us | 102.00 us | 49.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 83.91% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.43 ms | roi_bound | 1.00 ms | 1.20 ms | 1.23 ms | -431.00 us | 96.00 us | 154.00 us | -231.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.42% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.85 ms | on_target | 1.00 ms | 1.05 ms | 797.00 us | 146.00 us | 95.00 us | 299.00 us | 203.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 61.85% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.23 ms | roi_bound | 998.00 us | 1.04 ms | 1.20 ms | -233.00 us | 102.00 us | 313.00 us | -197.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.19% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.37 ms | roi_bound | 1.03 ms | 1.28 ms | 1.05 ms | -366.00 us | 66.00 us | 73.00 us | -54.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.88% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.15 ms | roi_bound | 986.00 us | 1.05 ms | 1.10 ms | -146.00 us | 114.00 us | 295.00 us | -103.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.90% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.07 ms | aggregate_under_stage_targets | 1.01 ms | 1.12 ms | 931.00 us | -68.00 us | 86.00 us | 228.00 us | 69.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.61% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.33 ms | roi_bound | 981.00 us | 1.22 ms | 1.13 ms | -335.00 us | 119.00 us | 128.00 us | -131.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.56% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.36 ms | roi_bound | 974.00 us | 1.31 ms | 1.07 ms | -359.00 us | 126.00 us | 36.00 us | -70.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.36% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.92 ms | mixed | 1.01 ms | 1.72 ms | 1.19 ms | -922.00 us | 91.00 us | -371.00 us | -191.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.29% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 3.01 ms | aggregate_under_stage_targets | 1.04 ms | 1.08 ms | 890.00 us | -12.00 us | 56.00 us | 273.00 us | 110.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 84.94% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.98 ms | on_target | 996.00 us | 1.01 ms | 975.00 us | 16.00 us | 104.00 us | 338.00 us | 25.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.71% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.82 ms | on_target | 1.00 ms | 1.05 ms | 765.00 us | 183.00 us | 96.00 us | 303.00 us | 235.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 53.72% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.27 ms | ccl_bound | 988.00 us | 1.35 ms | 928.00 us | -269.00 us | 112.00 us | -1.00 us | 72.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.68% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.01 ms | 1.72 ms | 1.19 ms | -922.00 us | 91.00 us | -371.00 us | -191.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.29% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.99 ms | on_target | 1.06 ms | 1.51 ms | 416.00 us | 9.00 us | 37.00 us | -161.00 us | 584.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.34% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.25 ms | ccl_bound | 987.00 us | 1.50 ms | 762.00 us | -245.00 us | 113.00 us | -146.00 us | 238.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.18% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.92 ms | on_target | 982.00 us | 1.46 ms | 480.00 us | 81.00 us | 118.00 us | -105.00 us | 520.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 80.83% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.22 ms | ccl_bound | 1.02 ms | 1.50 ms | 692.00 us | -216.00 us | 75.00 us | -149.00 us | 308.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 72.68% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.95 ms | on_target | 983.00 us | 1.44 ms | 522.00 us | 52.00 us | 117.00 us | -92.00 us | 478.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.26% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.27 ms | ccl_bound | 988.00 us | 1.35 ms | 928.00 us | -269.00 us | 112.00 us | -1.00 us | 72.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.68% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.11 ms | ccl_bound | 981.00 us | 1.42 ms | 710.00 us | -109.00 us | 119.00 us | -67.00 us | 290.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.30% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.98 ms | on_target | 1.01 ms | 1.40 ms | 574.00 us | 17.00 us | 89.00 us | -47.00 us | 426.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.03% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.29 ms | ccl_bound | 983.00 us | 1.35 ms | 949.00 us | -285.00 us | 117.00 us | -2.00 us | 51.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 20.33% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.12 ms | aggregate_under_stage_targets | 977.00 us | 1.32 ms | 820.00 us | -115.00 us | 123.00 us | 34.00 us | 180.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.58% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.71 ms | on_target | 985.00 us | 1.40 ms | 325.00 us | 287.00 us | 115.00 us | -52.00 us | 675.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.69% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.92 ms | on_target | 985.00 us | 1.35 ms | 590.00 us | 78.00 us | 115.00 us | 4.00 us | 410.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 60.33% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.94 ms | on_target | 1.00 ms | 1.32 ms | 617.00 us | 58.00 us | 100.00 us | 26.00 us | 383.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 54.61% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.48 ms | mixed | 991.00 us | 1.44 ms | 1.05 ms | -477.00 us | 109.00 us | -86.00 us | -49.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.93% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.28 ms | ccl_bound | 1.07 ms | 1.43 ms | 788.00 us | -283.00 us | 32.00 us | -75.00 us | 212.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.94% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.08 ms | aggregate_under_stage_targets | 975.00 us | 1.28 ms | 821.00 us | -82.00 us | 125.00 us | 66.00 us | 179.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 70.03% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.92 ms | on_target | 979.00 us | 1.34 ms | 597.00 us | 85.00 us | 121.00 us | 13.00 us | 403.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.59% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.03 ms | ccl_bound | 985.00 us | 1.42 ms | 625.00 us | -34.00 us | 115.00 us | -73.00 us | 375.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.24% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.91 ms | on_target | 1.00 ms | 1.37 ms | 536.00 us | 88.00 us | 95.00 us | -19.00 us | 464.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.58% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.01 ms | 1.72 ms | 1.19 ms | -922.00 us | 91.00 us | -371.00 us | -191.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.29% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.99 ms | on_target | 1.06 ms | 1.51 ms | 416.00 us | 9.00 us | 37.00 us | -161.00 us | 584.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.34% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.25 ms | ccl_bound | 987.00 us | 1.50 ms | 762.00 us | -245.00 us | 113.00 us | -146.00 us | 238.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.18% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.22 ms | ccl_bound | 1.02 ms | 1.50 ms | 692.00 us | -216.00 us | 75.00 us | -149.00 us | 308.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 72.68% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.92 ms | on_target | 982.00 us | 1.46 ms | 480.00 us | 81.00 us | 118.00 us | -105.00 us | 520.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 80.83% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.95 ms | on_target | 983.00 us | 1.44 ms | 522.00 us | 52.00 us | 117.00 us | -92.00 us | 478.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.26% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.11 ms | ccl_bound | 981.00 us | 1.42 ms | 710.00 us | -109.00 us | 119.00 us | -67.00 us | 290.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.30% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.48 ms | mixed | 991.00 us | 1.44 ms | 1.05 ms | -477.00 us | 109.00 us | -86.00 us | -49.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.93% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.03 ms | ccl_bound | 985.00 us | 1.42 ms | 625.00 us | -34.00 us | 115.00 us | -73.00 us | 375.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.24% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.71 ms | on_target | 985.00 us | 1.40 ms | 325.00 us | 287.00 us | 115.00 us | -52.00 us | 675.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.69% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.28 ms | ccl_bound | 1.07 ms | 1.43 ms | 788.00 us | -283.00 us | 32.00 us | -75.00 us | 212.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.94% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.16 ms | ccl_bound | 996.00 us | 1.37 ms | 793.00 us | -161.00 us | 104.00 us | -21.00 us | 207.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.57% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.91 ms | on_target | 1.00 ms | 1.37 ms | 536.00 us | 88.00 us | 95.00 us | -19.00 us | 464.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.58% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.98 ms | on_target | 1.01 ms | 1.40 ms | 574.00 us | 17.00 us | 89.00 us | -47.00 us | 426.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.03% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.29 ms | ccl_bound | 983.00 us | 1.35 ms | 949.00 us | -285.00 us | 117.00 us | -2.00 us | 51.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 20.33% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.27 ms | ccl_bound | 988.00 us | 1.35 ms | 928.00 us | -269.00 us | 112.00 us | -1.00 us | 72.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.68% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.92 ms | on_target | 985.00 us | 1.35 ms | 590.00 us | 78.00 us | 115.00 us | 4.00 us | 410.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 60.33% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.91 ms | on_target | 1.01 ms | 1.36 ms | 538.00 us | 86.00 us | 86.00 us | -10.00 us | 462.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 73.79% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.92 ms | on_target | 979.00 us | 1.34 ms | 597.00 us | 85.00 us | 121.00 us | 13.00 us | 403.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.59% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 3.00 ms | on_target | 1.03 ms | 1.35 ms | 620.00 us | 0 ns | 67.00 us | 4.00 us | 380.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 71.61% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

