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
| estimated_total | 2.78 ms | 2.78 ms | 3.27 ms | 3.83 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.00 ms | 987.89 us | 1.07 ms | 1.47 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.15 ms | 1.14 ms | 1.40 ms | 1.67 ms |
| run_length_ccl_scan | 1.12 ms | 1.10 ms | 1.36 ms | 1.63 ms |
| run_length_ccl_finalize | 28.06 us | 27.83 us | 37.65 us | 45.56 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 28.06 us | 27.83 us | 37.65 us | 45.56 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 631.22 us | 608.96 us | 1.04 ms | 1.65 ms |
| roi_decode | 10.86 us | 9.95 us | 18.78 us | 43.06 us |
| roi_prefilter_candidate_decode_total | 642.71 us | 621.35 us | 1.06 ms | 1.66 ms |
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
| > 3.00 ms | 38 |
| > 3.50 ms | 2 |
| > 4.00 ms | 0 |
| real max | 3.83 ms |
| diagnostic max without single slowest frame | 3.75 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 3 |
| ccl_bound | 7 |
| roi_bound | 9 |
| mixed | 2 |
| aggregate_under_stage_targets | 17 |
| total | 38 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 3 |
| ccl | 7 |
| roi | 9 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 17 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 38 |
| avg_zero_quad_area_share | 77.04% |
| avg_zero_quad_time_share | 71.16% |
| frames_zero_quad_area_ge_75pct | 24 |
| frames_zero_quad_time_ge_75pct | 21 |
| avg_zero_quad_rois | 7.79 |

- ROI tail class thresholds: `high_zero_quad` means zero-quad ROI time >= 75.00%; `large_area` means merged ROI area >= 40000 px.

| ROI Tail Class | Over-3ms Frames |
| --- | ---: |
| high_zero_quad | 18 |
| large_area | 2 |
| mixed_high_zero_quad_large_area | 3 |
| mixed_or_moderate | 15 |

| ROI Tail Class | mask_bound | ccl_bound | roi_bound | mixed | aggregate_under_stage_targets |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 2 | 6 | 2 | 2 | 6 |
| large_area | 0 | 0 | 1 | 0 | 1 |
| mixed_high_zero_quad_large_area | 0 | 0 | 2 | 0 | 1 |
| mixed_or_moderate | 1 | 1 | 4 | 0 | 9 |

| ROI Tail Class | Frames | Avg Total | Avg Mask | Avg CCL | Avg ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 18 | 3.19 ms | 1.05 ms | 1.29 ms | 843.00 us |
| large_area | 2 | 3.36 ms | 984.00 us | 1.33 ms | 1.05 ms |
| mixed_high_zero_quad_large_area | 3 | 3.40 ms | 1.00 ms | 1.17 ms | 1.22 ms |
| mixed_or_moderate | 15 | 3.18 ms | 1.03 ms | 1.20 ms | 952.00 us |

| ROI Tail Class | Frames | P95 Total | P95 Mask | P95 CCL | P95 ROI | Dominant P95 Stage |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| high_zero_quad | 18 | 3.83 ms | 1.47 ms | 1.67 ms | 1.21 ms | ccl |
| large_area | 2 | 3.45 ms | 991.00 us | 1.34 ms | 1.14 ms | ccl |
| mixed_high_zero_quad_large_area | 3 | 3.75 ms | 1.02 ms | 1.23 ms | 1.65 ms | roi |
| mixed_or_moderate | 15 | 3.41 ms | 1.33 ms | 1.36 ms | 1.22 ms | ccl |

| ROI Tail Class | Frames | Max Total | Total Frame | Max Mask | Mask Frame | Max CCL | CCL Frame | Max ROI | ROI Frame | Dominant Max Stage |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| high_zero_quad | 18 | 3.83 ms | 38 | 1.47 ms | 44 | 1.67 ms | 38 | 1.21 ms | 199 | ccl |
| large_area | 2 | 3.45 ms | 121 | 991.00 us | 121 | 1.34 ms | 124 | 1.14 ms | 121 | ccl |
| mixed_high_zero_quad_large_area | 3 | 3.75 ms | 3 | 1.02 ms | 3 | 1.23 ms | 116 | 1.65 ms | 3 | roi |
| mixed_or_moderate | 15 | 3.41 ms | 0 | 1.33 ms | 0 | 1.36 ms | 34 | 1.22 ms | 161 | ccl |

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
| mask_bound | 3 | 8.00 | 19226.00 | 21944 | 0 | 7.33 | 93.79% | 82.67% | 87.73% | 44 | 2 |
| ccl_bound | 7 | 9.29 | 19172.86 | 22403 | 34 | 8.00 | 89.79% | 79.14% | 87.02% | 30 | 6 |
| roi_bound | 9 | 10.22 | 40895.44 | 57681 | 121 | 7.67 | 71.37% | 66.05% | 85.37% | 3 | 4 |
| mixed | 2 | 13.50 | 29478.50 | 30351 | 38 | 11.50 | 92.04% | 83.05% | 84.46% | 38 | 2 |
| aggregate_under_stage_targets | 17 | 10.29 | 28825.35 | 44015 | 124 | 7.41 | 70.06% | 67.14% | 84.12% | 116 | 7 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound max_area | mixed_or_moderate | 0 | 3.41 ms | 1.33 ms | 1.23 ms | 851.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 73.56% | 3389 |
| mask_bound max_zero_quad_time | high_zero_quad | 44 | 3.34 ms | 1.47 ms | 1.19 ms | 685.00 us | 18720 | 25.73% | 71.81% | 2.45% | 7 | 18036 | 7 | 18036 | 4794 | 7 | 100.00% | 87.73% | 4328 |
| ccl_bound max_area | mixed_or_moderate | 34 | 3.21 ms | 1.05 ms | 1.36 ms | 799.00 us | 21715 | 28.39% | 69.18% | 2.42% | 8 | 22403 | 8 | 22403 | 4980 | 6 | 73.21% | 65.08% | 5598 |
| ccl_bound max_zero_quad_time | high_zero_quad | 30 | 3.23 ms | 1.02 ms | 1.49 ms | 717.00 us | 22296 | 30.74% | 66.91% | 2.34% | 8 | 17452 | 8 | 17452 | 3420 | 8 | 100.00% | 87.02% | 6244 |
| roi_bound max_area | large_area | 121 | 3.45 ms | 991.00 us | 1.32 ms | 1.14 ms | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 6 | 88.21% | 72.50% | 5549 |
| roi_bound max_zero_quad_time | mixed_high_zero_quad_large_area | 3 | 3.75 ms | 1.02 ms | 1.09 ms | 1.65 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.37% | 2748 |
| mixed max_area | high_zero_quad | 38 | 3.83 ms | 981.00 us | 1.67 ms | 1.18 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.46% | 7905 |
| aggregate_under_stage_targets max_area | large_area | 124 | 3.27 ms | 978.00 us | 1.34 ms | 958.00 us | 20882 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 2 | 11.90% | 18.78% | 6118 |
| aggregate_under_stage_targets max_zero_quad_time | mixed_high_zero_quad_large_area | 116 | 3.17 ms | 998.00 us | 1.23 ms | 945.00 us | 18987 | 29.55% | 67.74% | 2.70% | 6 | 40701 | 6 | 40701 | 28270 | 6 | 100.00% | 84.12% | 5045 |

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
| total | 38 | 3.83 ms | 981.00 us | 1.67 ms | 1.18 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.46% | 7905 |
| ccl | 38 | 3.83 ms | 981.00 us | 1.67 ms | 1.18 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.46% | 7905 |
| roi | 3 | 3.75 ms | 1.02 ms | 1.09 ms | 1.65 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.37% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | 1.67 ms | 1.18 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | 1.67 ms | 1.18 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.75 ms | 1.09 ms | 1.65 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.75 ms | 1.02 ms | 1.09 ms | 1.65 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.37% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.37 ms | 1.00 ms | 1.15 ms | 1.22 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 41.65% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.26 ms | 1.03 ms | 1.03 ms | 1.21 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 75.87% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.17 ms | 1.01 ms | 1.04 ms | 1.11 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 66.84% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.65 ms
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
- roi_time: 1.65 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 392.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 23.78% | 31.60% |
| 2 | 349.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.17% | 25.59% |
| 3 | 116.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.03% | 7.12% |
| 4 | 112.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 6.79% | 5.21% |
| 5 | 90.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.46% | 5.47% |
| 6 | 65.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.94% | 4.01% |
| 7 | 61.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.70% | 4.05% |
| 8 | 59.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.58% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 72.40 ms | 81.58% | 367 | 16.34 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 88.75 ms | 65.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.04 ms | 62.75% | 72 | 5.96 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 16.00 ms | 119.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.32 ms | 70.99% | 2 | 949.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.27 ms | 409.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 487.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 428.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 1.07% |
| 3 | 418.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 1.57% |
| 4 | 392.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.03% |
| 5 | 362.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.46% |
| 6 | 349.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.41% | 2.87% |
| 7 | 342.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.27% |
| 8 | 305.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.35% | 3.63% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.75 ms | 1.65 ms | 1.41 ms | 85.37% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 3.83 ms | 1.18 ms | 995.00 us | 84.46% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 3.26 ms | 1.21 ms | 915.00 us | 75.87% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 3.35 ms | 1.06 ms | 880.00 us | 83.01% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 20 | 3.35 ms | 1.15 ms | 848.00 us | 73.80% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 6 | 27 | 3.41 ms | 1.03 ms | 841.00 us | 81.65% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 121 | 3.45 ms | 1.14 ms | 828.00 us | 72.50% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 8 | 117 | 3.27 ms | 1.07 ms | 818.00 us | 76.37% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 116 | 3.17 ms | 945.00 us | 795.00 us | 84.12% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 9 | 2.96 ms | 921.00 us | 793.00 us | 86.10% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |
| 11 | 163 | 3.01 ms | 940.00 us | 770.00 us | 81.91% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 150 | 3.08 ms | 986.00 us | 753.00 us | 76.36% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.41 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 995.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 915.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 880.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 20 | 848.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 6 | 27 | 841.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 121 | 828.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 8 | 117 | 818.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.66 ms | 214.00 us | 84.00 us | 494.00 us |
| 4-7 | 125 | 672 | 1751330 | 54.03 ms | 432.00 us | 80.00 us | 828.00 us |
| 8-11 | 29 | 259 | 639834 | 20.23 ms | 697.00 us | 78.00 us | 1.41 ms |
| 12+ | 1 | 12 | 26041 | 841.00 us | 841.00 us | 70.00 us | 841.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 40.56 us | 36.00 us | 69.00 us | 247.00 us | 42.92 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 40.21 us | 36.00 us | 69.00 us | 246.00 us | 42.54 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 32.74 us | 30.00 us | 54.00 us | 226.00 us | 34.64 ms |
| quad_filter | 3.00 us | 3.00 us | 6.00 us | 16.00 us | 3.18 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2857 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 3.27 ms | 274.00 us | 978.00 us | 1.34 ms | 958.00 us | 122.00 us | 13.00 us | 42.00 us | 20882 | 8 | 44015 |
| 169 | 3.27 ms | 272.00 us | 987.00 us | 1.34 ms | 947.00 us | 113.00 us | 13.00 us | 53.00 us | 20835 | 12 | 29067 |
| 153 | 3.21 ms | 210.00 us | 1.04 ms | 1.22 ms | 952.00 us | 64.00 us | 129.00 us | 48.00 us | 18634 | 11 | 28666 |
| 116 | 3.17 ms | 173.00 us | 998.00 us | 1.23 ms | 945.00 us | 102.00 us | 121.00 us | 55.00 us | 18987 | 6 | 40701 |
| 45 | 3.15 ms | 146.00 us | 1.02 ms | 1.26 ms | 869.00 us | 81.00 us | 93.00 us | 131.00 us | 19890 | 11 | 24303 |
| 165 | 3.14 ms | 136.00 us | 1.03 ms | 1.11 ms | 987.00 us | 65.00 us | 237.00 us | 13.00 us | 15847 | 11 | 27423 |
| 168 | 3.13 ms | 133.00 us | 985.00 us | 1.30 ms | 842.00 us | 115.00 us | 46.00 us | 158.00 us | 20310 | 10 | 25278 |
| 164 | 3.09 ms | 86.00 us | 1.08 ms | 1.09 ms | 914.00 us | 18.00 us | 261.00 us | 86.00 us | 16042 | 11 | 28866 |
| 150 | 3.08 ms | 76.00 us | 1.08 ms | 1.01 ms | 986.00 us | 19.00 us | 343.00 us | 14.00 us | 15059 | 12 | 29676 |
| 167 | 3.07 ms | 73.00 us | 1.01 ms | 1.23 ms | 834.00 us | 87.00 us | 124.00 us | 166.00 us | 18612 | 11 | 23963 |
| 171 | 3.07 ms | 71.00 us | 987.00 us | 1.26 ms | 822.00 us | 113.00 us | 89.00 us | 178.00 us | 19474 | 9 | 23900 |
| 155 | 3.07 ms | 70.00 us | 975.00 us | 1.24 ms | 854.00 us | 125.00 us | 110.00 us | 146.00 us | 18632 | 10 | 27279 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 13 | 210.63 | 832 |
| mask_excess_over_stage_target_us | 0 | 23.00 | 367 |
| ccl_excess_over_stage_target_us | 0 | 23.47 | 323 |
| roi_excess_over_stage_target_us | 0 | 48.66 | 648 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 8 |
| ccl | 15 |
| roi | 15 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 981.00 us | 1.67 ms | 1.18 ms | -832.00 us | 119.00 us | -323.00 us | -178.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.46% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.75 ms | roi_bound | 1.02 ms | 1.09 ms | 1.65 ms | -754.00 us | 82.00 us | 263.00 us | -648.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.37% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 121 | 3.45 ms | roi_bound | 991.00 us | 1.32 ms | 1.14 ms | -450.00 us | 109.00 us | 33.00 us | -142.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.50% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 27 | 3.41 ms | mixed | 985.00 us | 1.40 ms | 1.03 ms | -412.00 us | 115.00 us | -46.00 us | -30.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.65% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 0 | 3.41 ms | mask_bound | 1.33 ms | 1.23 ms | 851.00 us | -407.00 us | -228.00 us | 124.00 us | 149.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.56% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 161 | 3.37 ms | roi_bound | 1.00 ms | 1.15 ms | 1.22 ms | -367.00 us | 96.00 us | 204.00 us | -217.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.65% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 3.35 ms | roi_bound | 993.00 us | 1.21 ms | 1.15 ms | -354.00 us | 107.00 us | 139.00 us | -149.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.80% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.35 ms | roi_bound | 990.00 us | 1.30 ms | 1.06 ms | -347.00 us | 110.00 us | 54.00 us | -60.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.01% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 44 | 3.34 ms | mask_bound | 1.47 ms | 1.19 ms | 685.00 us | -343.00 us | -367.00 us | 160.00 us | 315.00 us | 4328 | 7 | 7 | 18036 | 7 | 100.00% | 87.73% | 0 | 0 | 18720 | 4818 | 13443 | 459 | 17903 | 14431 | 14431 | 0 | 0 | 529 | 490 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 978.00 us | 1.34 ms | 958.00 us | -274.00 us | 122.00 us | 13.00 us | 42.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.78% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 117 | 3.27 ms | roi_bound | 998.00 us | 1.20 ms | 1.07 ms | -272.00 us | 102.00 us | 148.00 us | -71.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.37% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 987.00 us | 1.34 ms | 947.00 us | -272.00 us | 113.00 us | 13.00 us | 53.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.02% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 199 | 3.26 ms | roi_bound | 1.03 ms | 1.03 ms | 1.21 ms | -262.00 us | 74.00 us | 321.00 us | -206.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 75.87% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 28 | 3.23 ms | ccl_bound | 979.00 us | 1.47 ms | 775.00 us | -225.00 us | 121.00 us | -121.00 us | 225.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 79.61% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 30 | 3.23 ms | ccl_bound | 1.02 ms | 1.49 ms | 717.00 us | -225.00 us | 81.00 us | -138.00 us | 283.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 87.02% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 34 | 3.21 ms | ccl_bound | 1.05 ms | 1.36 ms | 799.00 us | -214.00 us | 50.00 us | -14.00 us | 201.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.08% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 153 | 3.21 ms | aggregate_under_stage_targets | 1.04 ms | 1.22 ms | 952.00 us | -210.00 us | 64.00 us | 129.00 us | 48.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.48% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 160 | 3.19 ms | roi_bound | 988.00 us | 1.16 ms | 1.04 ms | -189.00 us | 112.00 us | 189.00 us | -38.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.07% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 116 | 3.17 ms | aggregate_under_stage_targets | 998.00 us | 1.23 ms | 945.00 us | -173.00 us | 102.00 us | 121.00 us | 55.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.12% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 13 | 3.17 ms | roi_bound | 1.01 ms | 1.04 ms | 1.11 ms | -166.00 us | 88.00 us | 307.00 us | -110.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.84% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 44 | 3.34 ms | mask_bound | 1.47 ms | 1.19 ms | 685.00 us | -343.00 us | -367.00 us | 160.00 us | 315.00 us | 4328 | 7 | 7 | 18036 | 7 | 100.00% | 87.73% | 0 | 0 | 18720 | 4818 | 13443 | 459 | 17903 | 14431 | 14431 | 0 | 0 | 529 | 490 |
| 16 | 3.07 ms | mask_bound | 1.38 ms | 1.09 ms | 596.00 us | -70.00 us | -279.00 us | 256.00 us | 404.00 us | 3090 | 8 | 8 | 17698 | 8 | 100.00% | 86.74% | 0 | 0 | 16747 | 3600 | 12711 | 436 | 15931 | 13683 | 13683 | 0 | 0 | 536 | 510 |
| 0 | 3.41 ms | mask_bound | 1.33 ms | 1.23 ms | 851.00 us | -407.00 us | -228.00 us | 124.00 us | 149.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.56% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 2 | 2.94 ms | on_target | 1.33 ms | 1.16 ms | 451.00 us | 65.00 us | -227.00 us | 194.00 us | 549.00 us | 2968 | 6 | 6 | 12247 | 4 | 85.60% | 78.49% | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |
| 58 | 2.87 ms | on_target | 1.19 ms | 1.21 ms | 463.00 us | 135.00 us | -88.00 us | 137.00 us | 537.00 us | 4394 | 6 | 6 | 11564 | 4 | 71.28% | 65.87% | 2 | 1 | 17710 | 4902 | 12327 | 481 | 16913 | 13370 | 13370 | 0 | 0 | 562 | 508 |
| 32 | 2.94 ms | on_target | 1.17 ms | 1.44 ms | 334.00 us | 55.00 us | -68.00 us | -92.00 us | 666.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.62% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 180 | 2.90 ms | on_target | 1.12 ms | 1.29 ms | 495.00 us | 96.00 us | -20.00 us | 62.00 us | 505.00 us | 4521 | 7 | 7 | 16894 | 5 | 50.16% | 53.93% | 2 | 2 | 18469 | 5159 | 12707 | 603 | 17646 | 14023 | 14023 | 0 | 0 | 713 | 638 |
| 164 | 3.09 ms | aggregate_under_stage_targets | 1.08 ms | 1.09 ms | 914.00 us | -86.00 us | 18.00 us | 261.00 us | 86.00 us | 4197 | 11 | 11 | 28866 | 9 | 81.06% | 75.27% | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |
| 150 | 3.08 ms | aggregate_under_stage_targets | 1.08 ms | 1.01 ms | 986.00 us | -76.00 us | 19.00 us | 343.00 us | 14.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.36% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 104 | 2.56 ms | on_target | 1.07 ms | 992.00 us | 490.00 us | 444.00 us | 27.00 us | 358.00 us | 510.00 us | 3583 | 6 | 6 | 16331 | 3 | 43.04% | 49.59% | 3 | 1 | 14762 | 3981 | 10401 | 380 | 13942 | 11217 | 11217 | 0 | 0 | 436 | 398 |
| 151 | 3.04 ms | aggregate_under_stage_targets | 1.07 ms | 1.03 ms | 935.00 us | -43.00 us | 27.00 us | 316.00 us | 65.00 us | 3166 | 12 | 12 | 26367 | 8 | 55.85% | 55.29% | 4 | 1 | 14787 | 3689 | 10583 | 515 | 13977 | 11698 | 11698 | 0 | 0 | 600 | 523 |
| 72 | 2.57 ms | on_target | 1.07 ms | 1.02 ms | 477.00 us | 433.00 us | 32.00 us | 329.00 us | 523.00 us | 3794 | 7 | 7 | 13922 | 5 | 70.20% | 67.92% | 2 | 1 | 15065 | 4215 | 10437 | 413 | 14234 | 11316 | 11316 | 0 | 0 | 466 | 421 |
| 34 | 3.21 ms | ccl_bound | 1.05 ms | 1.36 ms | 799.00 us | -214.00 us | 50.00 us | -14.00 us | 201.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.08% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.96 ms | on_target | 1.05 ms | 1.37 ms | 548.00 us | 35.00 us | 52.00 us | -18.00 us | 452.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.79% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 46 | 2.89 ms | on_target | 1.04 ms | 1.25 ms | 591.00 us | 114.00 us | 57.00 us | 99.00 us | 409.00 us | 4640 | 7 | 7 | 16349 | 5 | 85.69% | 79.18% | 2 | 0 | 19906 | 5183 | 14196 | 527 | 19106 | 15316 | 15316 | 0 | 0 | 593 | 543 |
| 106 | 2.71 ms | on_target | 1.04 ms | 1.06 ms | 606.00 us | 290.00 us | 58.00 us | 289.00 us | 394.00 us | 3997 | 8 | 8 | 20583 | 4 | 47.12% | 50.16% | 4 | 0 | 15893 | 4487 | 10938 | 468 | 15056 | 11943 | 11943 | 0 | 0 | 537 | 490 |
| 88 | 2.60 ms | on_target | 1.04 ms | 959.00 us | 599.00 us | 402.00 us | 61.00 us | 391.00 us | 401.00 us | 3313 | 7 | 7 | 18019 | 5 | 71.14% | 72.28% | 2 | 1 | 14476 | 3749 | 10331 | 396 | 13683 | 11207 | 11207 | 0 | 0 | 480 | 436 |
| 1 | 2.83 ms | on_target | 1.04 ms | 1.16 ms | 637.00 us | 165.00 us | 64.00 us | 189.00 us | 363.00 us | 3159 | 8 | 8 | 17073 | 5 | 72.22% | 66.09% | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |
| 153 | 3.21 ms | aggregate_under_stage_targets | 1.04 ms | 1.22 ms | 952.00 us | -210.00 us | 64.00 us | 129.00 us | 48.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.48% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 165 | 3.14 ms | aggregate_under_stage_targets | 1.03 ms | 1.11 ms | 987.00 us | -136.00 us | 65.00 us | 237.00 us | 13.00 us | 4035 | 11 | 11 | 27423 | 7 | 65.87% | 63.12% | 4 | 2 | 15847 | 4556 | 10787 | 504 | 15028 | 11882 | 11882 | 0 | 0 | 591 | 521 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 981.00 us | 1.67 ms | 1.18 ms | -832.00 us | 119.00 us | -323.00 us | -178.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.46% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.89 ms | on_target | 975.00 us | 1.50 ms | 415.00 us | 107.00 us | 125.00 us | -153.00 us | 585.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.98% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 30 | 3.23 ms | ccl_bound | 1.02 ms | 1.49 ms | 717.00 us | -225.00 us | 81.00 us | -138.00 us | 283.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 87.02% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 28 | 3.23 ms | ccl_bound | 979.00 us | 1.47 ms | 775.00 us | -225.00 us | 121.00 us | -121.00 us | 225.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 79.61% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.07 ms | ccl_bound | 985.00 us | 1.46 ms | 626.00 us | -69.00 us | 115.00 us | -107.00 us | 374.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.83% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.95 ms | on_target | 1.01 ms | 1.44 ms | 494.00 us | 48.00 us | 85.00 us | -92.00 us | 506.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 79.95% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 32 | 2.94 ms | on_target | 1.17 ms | 1.44 ms | 334.00 us | 55.00 us | -68.00 us | -92.00 us | 666.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.62% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 120 | 3.06 ms | ccl_bound | 1.01 ms | 1.43 ms | 608.00 us | -56.00 us | 88.00 us | -84.00 us | 392.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 85.19% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 31 | 2.96 ms | on_target | 997.00 us | 1.43 ms | 533.00 us | 36.00 us | 103.00 us | -83.00 us | 467.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 79.36% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 27 | 3.41 ms | mixed | 985.00 us | 1.40 ms | 1.03 ms | -412.00 us | 115.00 us | -46.00 us | -30.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.65% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 40 | 2.94 ms | on_target | 982.00 us | 1.39 ms | 572.00 us | 56.00 us | 118.00 us | -39.00 us | 428.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.27% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 35 | 3.01 ms | ccl_bound | 1.00 ms | 1.38 ms | 627.00 us | -14.00 us | 95.00 us | -31.00 us | 373.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.30% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 36 | 3.13 ms | ccl_bound | 990.00 us | 1.38 ms | 761.00 us | -130.00 us | 110.00 us | -28.00 us | 239.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.99% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 33 | 2.96 ms | on_target | 1.05 ms | 1.37 ms | 548.00 us | 35.00 us | 52.00 us | -18.00 us | 452.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.79% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 34 | 3.21 ms | ccl_bound | 1.05 ms | 1.36 ms | 799.00 us | -214.00 us | 50.00 us | -14.00 us | 201.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.08% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 123 | 2.90 ms | on_target | 982.00 us | 1.34 ms | 575.00 us | 97.00 us | 118.00 us | 5.00 us | 425.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.13% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 978.00 us | 1.34 ms | 958.00 us | -274.00 us | 122.00 us | 13.00 us | 42.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.78% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 987.00 us | 1.34 ms | 947.00 us | -272.00 us | 113.00 us | 13.00 us | 53.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.02% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 50 | 2.80 ms | on_target | 978.00 us | 1.32 ms | 503.00 us | 201.00 us | 122.00 us | 32.00 us | 497.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 73.95% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 121 | 3.45 ms | roi_bound | 991.00 us | 1.32 ms | 1.14 ms | -450.00 us | 109.00 us | 33.00 us | -142.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.50% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.75 ms | roi_bound | 1.02 ms | 1.09 ms | 1.65 ms | -754.00 us | 82.00 us | 263.00 us | -648.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.37% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.37 ms | roi_bound | 1.00 ms | 1.15 ms | 1.22 ms | -367.00 us | 96.00 us | 204.00 us | -217.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.65% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.26 ms | roi_bound | 1.03 ms | 1.03 ms | 1.21 ms | -262.00 us | 74.00 us | 321.00 us | -206.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 75.87% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.83 ms | mixed | 981.00 us | 1.67 ms | 1.18 ms | -832.00 us | 119.00 us | -323.00 us | -178.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.46% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 3.35 ms | roi_bound | 993.00 us | 1.21 ms | 1.15 ms | -354.00 us | 107.00 us | 139.00 us | -149.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.80% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 3.45 ms | roi_bound | 991.00 us | 1.32 ms | 1.14 ms | -450.00 us | 109.00 us | 33.00 us | -142.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.50% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 3.17 ms | roi_bound | 1.01 ms | 1.04 ms | 1.11 ms | -166.00 us | 88.00 us | 307.00 us | -110.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.84% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.27 ms | roi_bound | 998.00 us | 1.20 ms | 1.07 ms | -272.00 us | 102.00 us | 148.00 us | -71.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.37% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 3.35 ms | roi_bound | 990.00 us | 1.30 ms | 1.06 ms | -347.00 us | 110.00 us | 54.00 us | -60.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.01% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 3.19 ms | roi_bound | 988.00 us | 1.16 ms | 1.04 ms | -189.00 us | 112.00 us | 189.00 us | -38.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.07% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.41 ms | mixed | 985.00 us | 1.40 ms | 1.03 ms | -412.00 us | 115.00 us | -46.00 us | -30.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.65% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 165 | 3.14 ms | aggregate_under_stage_targets | 1.03 ms | 1.11 ms | 987.00 us | -136.00 us | 65.00 us | 237.00 us | 13.00 us | 4035 | 11 | 11 | 27423 | 7 | 65.87% | 63.12% | 4 | 2 | 15847 | 4556 | 10787 | 504 | 15028 | 11882 | 11882 | 0 | 0 | 591 | 521 |
| 150 | 3.08 ms | aggregate_under_stage_targets | 1.08 ms | 1.01 ms | 986.00 us | -76.00 us | 19.00 us | 343.00 us | 14.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.36% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 978.00 us | 1.34 ms | 958.00 us | -274.00 us | 122.00 us | 13.00 us | 42.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.78% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 153 | 3.21 ms | aggregate_under_stage_targets | 1.04 ms | 1.22 ms | 952.00 us | -210.00 us | 64.00 us | 129.00 us | 48.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.48% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 979.00 us | 1.11 ms | 952.00 us | -38.00 us | 121.00 us | 244.00 us | 48.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 60.39% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 987.00 us | 1.34 ms | 947.00 us | -272.00 us | 113.00 us | 13.00 us | 53.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.02% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 116 | 3.17 ms | aggregate_under_stage_targets | 998.00 us | 1.23 ms | 945.00 us | -173.00 us | 102.00 us | 121.00 us | 55.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.12% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 163 | 3.01 ms | aggregate_under_stage_targets | 972.00 us | 1.10 ms | 940.00 us | -13.00 us | 128.00 us | 249.00 us | 60.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 81.91% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 151 | 3.04 ms | aggregate_under_stage_targets | 1.07 ms | 1.03 ms | 935.00 us | -43.00 us | 27.00 us | 316.00 us | 65.00 us | 3166 | 12 | 12 | 26367 | 8 | 55.85% | 55.29% | 4 | 1 | 14787 | 3689 | 10583 | 515 | 13977 | 11698 | 11698 | 0 | 0 | 600 | 523 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.45 ms | roi_bound | 991.00 us | 1.32 ms | 1.14 ms | -450.00 us | 109.00 us | 33.00 us | -142.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.50% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.75 ms | roi_bound | 1.02 ms | 1.09 ms | 1.65 ms | -754.00 us | 82.00 us | 263.00 us | -648.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.37% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.27 ms | roi_bound | 998.00 us | 1.20 ms | 1.07 ms | -272.00 us | 102.00 us | 148.00 us | -71.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.37% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 978.00 us | 1.34 ms | 958.00 us | -274.00 us | 122.00 us | 13.00 us | 42.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.78% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.95 ms | on_target | 975.00 us | 1.06 ms | 916.00 us | 48.00 us | 125.00 us | 289.00 us | 84.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 64.84% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.95 ms | on_target | 982.00 us | 1.14 ms | 835.00 us | 46.00 us | 118.00 us | 214.00 us | 165.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 57.48% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.17 ms | aggregate_under_stage_targets | 998.00 us | 1.23 ms | 945.00 us | -173.00 us | 102.00 us | 121.00 us | 55.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.12% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.37 ms | roi_bound | 1.00 ms | 1.15 ms | 1.22 ms | -367.00 us | 96.00 us | 204.00 us | -217.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.65% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.77 ms | on_target | 971.00 us | 1.01 ms | 790.00 us | 226.00 us | 129.00 us | 338.00 us | 210.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 62.53% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.26 ms | roi_bound | 1.03 ms | 1.03 ms | 1.21 ms | -262.00 us | 74.00 us | 321.00 us | -206.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 75.87% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.19 ms | roi_bound | 988.00 us | 1.16 ms | 1.04 ms | -189.00 us | 112.00 us | 189.00 us | -38.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.07% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.17 ms | roi_bound | 1.01 ms | 1.04 ms | 1.11 ms | -166.00 us | 88.00 us | 307.00 us | -110.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.84% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 979.00 us | 1.11 ms | 952.00 us | -38.00 us | 121.00 us | 244.00 us | 48.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 60.39% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.35 ms | roi_bound | 993.00 us | 1.21 ms | 1.15 ms | -354.00 us | 107.00 us | 139.00 us | -149.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.80% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.35 ms | roi_bound | 990.00 us | 1.30 ms | 1.06 ms | -347.00 us | 110.00 us | 54.00 us | -60.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.01% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.83 ms | mixed | 981.00 us | 1.67 ms | 1.18 ms | -832.00 us | 119.00 us | -323.00 us | -178.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.46% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.90 ms | on_target | 1.00 ms | 1.03 ms | 871.00 us | 96.00 us | 100.00 us | 318.00 us | 129.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 86.22% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 3.08 ms | aggregate_under_stage_targets | 1.08 ms | 1.01 ms | 986.00 us | -76.00 us | 19.00 us | 343.00 us | 14.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.36% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.74 ms | on_target | 980.00 us | 1.03 ms | 734.00 us | 257.00 us | 120.00 us | 322.00 us | 266.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 52.99% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 987.00 us | 1.34 ms | 947.00 us | -272.00 us | 113.00 us | 13.00 us | 53.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.02% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 981.00 us | 1.67 ms | 1.18 ms | -832.00 us | 119.00 us | -323.00 us | -178.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.46% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.89 ms | on_target | 975.00 us | 1.50 ms | 415.00 us | 107.00 us | 125.00 us | -153.00 us | 585.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.98% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 979.00 us | 1.47 ms | 775.00 us | -225.00 us | 121.00 us | -121.00 us | 225.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 79.61% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.95 ms | on_target | 1.01 ms | 1.44 ms | 494.00 us | 48.00 us | 85.00 us | -92.00 us | 506.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 79.95% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.07 ms | ccl_bound | 985.00 us | 1.46 ms | 626.00 us | -69.00 us | 115.00 us | -107.00 us | 374.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.83% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.96 ms | on_target | 997.00 us | 1.43 ms | 533.00 us | 36.00 us | 103.00 us | -83.00 us | 467.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 79.36% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 987.00 us | 1.34 ms | 947.00 us | -272.00 us | 113.00 us | 13.00 us | 53.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.02% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.23 ms | ccl_bound | 1.02 ms | 1.49 ms | 717.00 us | -225.00 us | 81.00 us | -138.00 us | 283.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 87.02% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.94 ms | on_target | 982.00 us | 1.39 ms | 572.00 us | 56.00 us | 118.00 us | -39.00 us | 428.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.27% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 978.00 us | 1.34 ms | 958.00 us | -274.00 us | 122.00 us | 13.00 us | 42.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.78% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.13 ms | aggregate_under_stage_targets | 985.00 us | 1.30 ms | 842.00 us | -133.00 us | 115.00 us | 46.00 us | 158.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 64.96% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.94 ms | on_target | 1.17 ms | 1.44 ms | 334.00 us | 55.00 us | -68.00 us | -92.00 us | 666.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.62% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.90 ms | on_target | 982.00 us | 1.34 ms | 575.00 us | 97.00 us | 118.00 us | 5.00 us | 425.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.13% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.88 ms | on_target | 979.00 us | 1.29 ms | 613.00 us | 120.00 us | 121.00 us | 63.00 us | 387.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 54.81% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.41 ms | mixed | 985.00 us | 1.40 ms | 1.03 ms | -412.00 us | 115.00 us | -46.00 us | -30.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.65% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.13 ms | ccl_bound | 990.00 us | 1.38 ms | 761.00 us | -130.00 us | 110.00 us | -28.00 us | 239.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.99% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.07 ms | aggregate_under_stage_targets | 987.00 us | 1.26 ms | 822.00 us | -71.00 us | 113.00 us | 89.00 us | 178.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.82% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 3.06 ms | ccl_bound | 1.01 ms | 1.43 ms | 608.00 us | -56.00 us | 88.00 us | -84.00 us | 392.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 85.19% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.01 ms | ccl_bound | 1.00 ms | 1.38 ms | 627.00 us | -14.00 us | 95.00 us | -31.00 us | 373.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.30% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.96 ms | on_target | 1.05 ms | 1.37 ms | 548.00 us | 35.00 us | 52.00 us | -18.00 us | 452.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.79% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 981.00 us | 1.67 ms | 1.18 ms | -832.00 us | 119.00 us | -323.00 us | -178.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.46% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.89 ms | on_target | 975.00 us | 1.50 ms | 415.00 us | 107.00 us | 125.00 us | -153.00 us | 585.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.98% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 979.00 us | 1.47 ms | 775.00 us | -225.00 us | 121.00 us | -121.00 us | 225.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 79.61% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.07 ms | ccl_bound | 985.00 us | 1.46 ms | 626.00 us | -69.00 us | 115.00 us | -107.00 us | 374.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.83% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.95 ms | on_target | 1.01 ms | 1.44 ms | 494.00 us | 48.00 us | 85.00 us | -92.00 us | 506.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 79.95% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.96 ms | on_target | 997.00 us | 1.43 ms | 533.00 us | 36.00 us | 103.00 us | -83.00 us | 467.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 79.36% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.23 ms | ccl_bound | 1.02 ms | 1.49 ms | 717.00 us | -225.00 us | 81.00 us | -138.00 us | 283.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 87.02% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.41 ms | mixed | 985.00 us | 1.40 ms | 1.03 ms | -412.00 us | 115.00 us | -46.00 us | -30.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.65% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.01 ms | ccl_bound | 1.00 ms | 1.38 ms | 627.00 us | -14.00 us | 95.00 us | -31.00 us | 373.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.30% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.94 ms | on_target | 1.17 ms | 1.44 ms | 334.00 us | 55.00 us | -68.00 us | -92.00 us | 666.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.62% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.13 ms | ccl_bound | 990.00 us | 1.38 ms | 761.00 us | -130.00 us | 110.00 us | -28.00 us | 239.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.99% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.21 ms | ccl_bound | 1.05 ms | 1.36 ms | 799.00 us | -214.00 us | 50.00 us | -14.00 us | 201.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.08% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.96 ms | on_target | 1.05 ms | 1.37 ms | 548.00 us | 35.00 us | 52.00 us | -18.00 us | 452.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.79% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.94 ms | on_target | 982.00 us | 1.39 ms | 572.00 us | 56.00 us | 118.00 us | -39.00 us | 428.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.27% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 978.00 us | 1.34 ms | 958.00 us | -274.00 us | 122.00 us | 13.00 us | 42.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.78% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 987.00 us | 1.34 ms | 947.00 us | -272.00 us | 113.00 us | 13.00 us | 53.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.02% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.90 ms | on_target | 982.00 us | 1.34 ms | 575.00 us | 97.00 us | 118.00 us | 5.00 us | 425.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.13% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.80 ms | on_target | 978.00 us | 1.32 ms | 503.00 us | 201.00 us | 122.00 us | 32.00 us | 497.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 73.95% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 3.06 ms | ccl_bound | 1.01 ms | 1.43 ms | 608.00 us | -56.00 us | 88.00 us | -84.00 us | 392.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 85.19% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.88 ms | on_target | 983.00 us | 1.29 ms | 598.00 us | 125.00 us | 117.00 us | 57.00 us | 402.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 70.90% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

