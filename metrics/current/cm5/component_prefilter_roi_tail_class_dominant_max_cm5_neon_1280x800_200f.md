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
| estimated_total | 2.79 ms | 2.75 ms | 3.34 ms | 6.74 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 992.87 us | 1.08 ms | 1.47 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.15 ms | 1.12 ms | 1.39 ms | 4.59 ms |
| run_length_ccl_scan | 1.13 ms | 1.09 ms | 1.35 ms | 4.55 ms |
| run_length_ccl_finalize | 26.18 us | 25.76 us | 35.31 us | 42.76 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.18 us | 25.76 us | 35.31 us | 42.76 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 631.08 us | 610.91 us | 1.05 ms | 1.62 ms |
| roi_decode | 10.68 us | 9.96 us | 20.09 us | 39.15 us |
| roi_prefilter_candidate_decode_total | 642.27 us | 616.96 us | 1.07 ms | 1.63 ms |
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
| > 2.50 ms | 164 |
| > 3.00 ms | 34 |
| > 3.50 ms | 4 |
| > 4.00 ms | 1 |
| real max | 6.74 ms |
| diagnostic max without single slowest frame | 3.83 ms |

> Outlier note: single slowest frame 27 is 2.91 ms above the diagnostic max without it; treat real max as the gate, but inspect this frame separately before drawing class-level conclusions.


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 4 |
| ccl_bound | 5 |
| roi_bound | 9 |
| mixed | 2 |
| aggregate_under_stage_targets | 14 |
| total | 34 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 4 |
| ccl | 5 |
| roi | 9 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 14 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 34 |
| avg_zero_quad_area_share | 74.63% |
| avg_zero_quad_time_share | 69.53% |
| frames_zero_quad_area_ge_75pct | 19 |
| frames_zero_quad_time_ge_75pct | 17 |
| avg_zero_quad_rois | 7.59 |

- ROI tail class thresholds: `high_zero_quad` means zero-quad ROI time >= 75.00%; `large_area` means merged ROI area >= 40000 px.

| ROI Tail Class | Over-3ms Frames |
| --- | ---: |
| high_zero_quad | 14 |
| large_area | 2 |
| mixed_high_zero_quad_large_area | 3 |
| mixed_or_moderate | 15 |

| ROI Tail Class | mask_bound | ccl_bound | roi_bound | mixed | aggregate_under_stage_targets |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 2 | 4 | 2 | 2 | 4 |
| large_area | 0 | 0 | 1 | 0 | 1 |
| mixed_high_zero_quad_large_area | 0 | 0 | 2 | 0 | 1 |
| mixed_or_moderate | 2 | 1 | 4 | 0 | 8 |

| ROI Tail Class | Frames | Avg Total | Avg Mask | Avg CCL | Avg ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 14 | 3.48 ms | 1.05 ms | 1.52 ms | 899.00 us |
| large_area | 2 | 3.34 ms | 986.00 us | 1.31 ms | 1.04 ms |
| mixed_high_zero_quad_large_area | 3 | 3.41 ms | 1.00 ms | 1.17 ms | 1.23 ms |
| mixed_or_moderate | 15 | 3.20 ms | 1.05 ms | 1.21 ms | 943.00 us |

| ROI Tail Class | Frames | P95 Total | P95 Mask | P95 CCL | P95 ROI | Dominant P95 Stage |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| high_zero_quad | 14 | 6.74 ms | 1.41 ms | 4.59 ms | 1.20 ms | ccl |
| large_area | 2 | 3.43 ms | 992.00 us | 1.32 ms | 1.13 ms | ccl |
| mixed_high_zero_quad_large_area | 3 | 3.70 ms | 1.03 ms | 1.23 ms | 1.62 ms | roi |
| mixed_or_moderate | 15 | 3.82 ms | 1.47 ms | 1.82 ms | 1.22 ms | ccl |

| ROI Tail Class | Frames | Max Total | Total Frame | Max Mask | Mask Frame | Max CCL | CCL Frame | Max ROI | ROI Frame | Dominant Max Stage |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| high_zero_quad | 14 | 6.74 ms | 27 | 1.41 ms | 62 | 4.59 ms | 27 | 1.20 ms | 199 | ccl |
| large_area | 2 | 3.43 ms | 121 | 992.00 us | 121 | 1.32 ms | 124 | 1.13 ms | 121 | ccl |
| mixed_high_zero_quad_large_area | 3 | 3.70 ms | 3 | 1.03 ms | 117 | 1.23 ms | 116 | 1.62 ms | 3 | roi |
| mixed_or_moderate | 15 | 3.82 ms | 169 | 1.47 ms | 100 | 1.82 ms | 169 | 1.22 ms | 161 | ccl |

| ROI Tail Class | Diagnostic Implementation Implication |
| --- | --- |
| high_zero_quad | Prioritize no-candidate ROI scan/setup reduction; preserve all ROIs and contour outputs. |
| large_area | Prioritize broad ROI row-scan cost and area-proportional work; do not cap or shrink valid ROI coverage. |
| mixed_high_zero_quad_large_area | Prioritize reusable ROI scratch/setup plus row-scan reduction before run-list input experiments. |
| mixed_or_moderate | Treat as distributed pressure; look for common overhead and mask/CCL/ROI shaving rather than class-specific shortcuts. |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 4 | 9.25 | 22315.00 | 23900 | 171 | 7.25 | 75.95% | 74.08% | 77.86% | 62 | 2 |
| ccl_bound | 5 | 10.20 | 21161.00 | 29067 | 169 | 8.20 | 83.85% | 75.99% | 87.62% | 30 | 4 |
| roi_bound | 9 | 10.22 | 40895.44 | 57681 | 121 | 7.67 | 71.37% | 66.33% | 85.85% | 3 | 4 |
| mixed | 2 | 13.50 | 29478.50 | 30351 | 38 | 11.50 | 92.04% | 82.61% | 84.62% | 38 | 2 |
| aggregate_under_stage_targets | 14 | 9.50 | 28314.36 | 44015 | 124 | 6.86 | 70.58% | 66.12% | 84.38% | 44 | 5 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound max_area | mixed_or_moderate | 171 | 3.29 ms | 1.14 ms | 1.31 ms | 844.00 us | 19474 | 31.99% | 65.51% | 2.49% | 9 | 23900 | 9 | 23900 | 4830 | 7 | 65.75% | 69.31% | 5761 |
| mask_bound max_zero_quad_time | high_zero_quad | 62 | 3.35 ms | 1.41 ms | 1.15 ms | 786.00 us | 17764 | 27.74% | 69.80% | 2.45% | 10 | 21487 | 10 | 21487 | 3872 | 8 | 83.77% | 77.86% | 4471 |
| ccl_bound max_area | mixed_or_moderate | 169 | 3.82 ms | 1.01 ms | 1.82 ms | 984.00 us | 20835 | 32.91% | 64.43% | 2.64% | 12 | 29067 | 12 | 29067 | 4828 | 7 | 51.43% | 56.09% | 6277 |
| ccl_bound max_zero_quad_time | high_zero_quad | 30 | 3.14 ms | 1.01 ms | 1.42 ms | 711.00 us | 22296 | 30.74% | 66.91% | 2.34% | 8 | 17452 | 8 | 17452 | 3420 | 8 | 100.00% | 87.62% | 6244 |
| roi_bound max_area | large_area | 121 | 3.43 ms | 992.00 us | 1.30 ms | 1.13 ms | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 6 | 88.21% | 73.19% | 5549 |
| roi_bound max_zero_quad_time | mixed_high_zero_quad_large_area | 3 | 3.70 ms | 1.01 ms | 1.07 ms | 1.62 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.85% | 2748 |
| mixed max_area | high_zero_quad | 38 | 3.83 ms | 995.00 us | 1.65 ms | 1.18 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.62% | 7905 |
| aggregate_under_stage_targets max_area | large_area | 124 | 3.25 ms | 981.00 us | 1.32 ms | 940.00 us | 20882 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 2 | 11.90% | 19.25% | 6118 |
| aggregate_under_stage_targets max_zero_quad_time | high_zero_quad | 44 | 3.04 ms | 1.02 ms | 1.25 ms | 762.00 us | 18720 | 25.73% | 71.81% | 2.45% | 7 | 18036 | 7 | 18036 | 4794 | 7 | 100.00% | 84.38% | 4328 |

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
| total | 27 | 6.74 ms | 1.09 ms | 4.59 ms | 1.05 ms | 22255 | 29.43% | 68.13% | 2.43% | 14 | 28606 | 14 | 28606 | 3306 | 12 | 91.03% | 80.60% | 5958 |
| ccl | 27 | 6.74 ms | 1.09 ms | 4.59 ms | 1.05 ms | 22255 | 29.43% | 68.13% | 2.43% | 14 | 28606 | 14 | 28606 | 3306 | 12 | 91.03% | 80.60% | 5958 |
| roi | 3 | 3.70 ms | 1.01 ms | 1.07 ms | 1.62 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.85% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 27 | 6.74 ms | 4.59 ms | 1.05 ms | 22255 | 6550 | 15164 | 541 | 29.43% | 68.13% | 2.43% | 14 | 28606 | 14 | 28606 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 27 | 6.74 ms | 4.59 ms | 1.05 ms | 22255 | 6550 | 15164 | 541 | 29.43% | 68.13% | 2.43% | 14 | 28606 | 14 | 28606 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.70 ms | 1.07 ms | 1.62 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.70 ms | 1.01 ms | 1.07 ms | 1.62 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.85% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.34 ms | 985.00 us | 1.14 ms | 1.22 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 41.59% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.21 ms | 985.00 us | 1.02 ms | 1.20 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 76.77% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.16 ms | 1.01 ms | 1.04 ms | 1.11 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 66.84% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.62 ms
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
- roi_time: 1.62 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 403.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.89% | 31.60% |
| 2 | 345.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.30% | 25.59% |
| 3 | 114.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.04% | 7.12% |
| 4 | 90.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.55% | 5.47% |
| 5 | 87.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.37% | 5.21% |
| 6 | 65.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.01% | 4.01% |
| 7 | 61.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.76% | 4.05% |
| 8 | 60.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.70% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 72.61 ms | 81.57% | 367 | 16.40 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 89.01 ms | 65.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.05 ms | 62.67% | 72 | 5.99 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 16.04 ms | 119.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.36 ms | 71.19% | 2 | 953.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.31 ms | 413.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 493.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 451.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.53% | 1.11% |
| 3 | 418.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 1.60% |
| 4 | 403.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.47% | 2.07% |
| 5 | 363.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.50% |
| 6 | 345.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 2.90% |
| 7 | 343.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.31% |
| 8 | 305.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.35% | 3.67% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.70 ms | 1.62 ms | 1.39 ms | 85.85% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 3.83 ms | 1.18 ms | 996.00 us | 84.62% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 3.21 ms | 1.20 ms | 919.00 us | 76.77% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 3.34 ms | 1.06 ms | 886.00 us | 83.58% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 27 | 6.74 ms | 1.05 ms | 848.00 us | 80.60% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 6 | 20 | 3.32 ms | 1.14 ms | 840.00 us | 74.00% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 7 | 121 | 3.43 ms | 1.13 ms | 830.00 us | 73.19% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 8 | 117 | 3.34 ms | 1.09 ms | 830.00 us | 76.07% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 116 | 3.19 ms | 978.00 us | 823.00 us | 84.15% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 163 | 3.04 ms | 935.00 us | 770.00 us | 82.35% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 11 | 70 | 3.00 ms | 901.00 us | 756.00 us | 83.90% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |
| 12 | 9 | 2.93 ms | 891.00 us | 756.00 us | 84.84% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.39 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 996.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 919.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 886.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 27 | 848.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 6 | 20 | 840.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 7 | 121 | 830.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 8 | 117 | 830.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.80 ms | 217.00 us | 85.00 us | 495.00 us |
| 4-7 | 125 | 672 | 1751330 | 54.15 ms | 433.00 us | 80.00 us | 830.00 us |
| 8-11 | 29 | 259 | 639834 | 20.22 ms | 697.00 us | 78.00 us | 1.39 ms |
| 12+ | 1 | 12 | 26041 | 848.00 us | 848.00 us | 70.00 us | 848.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 40.58 us | 36.00 us | 70.00 us | 248.00 us | 42.93 ms |
| background_clear | 1 ns | 0 ns | 0 ns | 2.00 us | 2.00 us |
| background_scan | 40.22 us | 36.00 us | 69.00 us | 247.00 us | 42.56 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 33.11 us | 30.00 us | 56.00 us | 230.00 us | 35.03 ms |
| quad_filter | 2.93 us | 3.00 us | 5.00 us | 15.00 us | 3.10 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2837 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 3.25 ms | 247.00 us | 981.00 us | 1.32 ms | 940.00 us | 119.00 us | 25.00 us | 60.00 us | 20882 | 8 | 44015 |
| 153 | 3.21 ms | 212.00 us | 1.02 ms | 1.22 ms | 975.00 us | 82.00 us | 132.00 us | 25.00 us | 18634 | 11 | 28666 |
| 116 | 3.19 ms | 192.00 us | 983.00 us | 1.23 ms | 978.00 us | 117.00 us | 120.00 us | 22.00 us | 18987 | 6 | 40701 |
| 34 | 3.14 ms | 141.00 us | 985.00 us | 1.35 ms | 809.00 us | 115.00 us | 4.00 us | 191.00 us | 21715 | 8 | 22403 |
| 11 | 3.13 ms | 130.00 us | 1.04 ms | 1.15 ms | 940.00 us | 63.00 us | 198.00 us | 60.00 us | 17709 | 9 | 25207 |
| 45 | 3.12 ms | 125.00 us | 1.01 ms | 1.25 ms | 872.00 us | 93.00 us | 105.00 us | 128.00 us | 19890 | 11 | 24303 |
| 155 | 3.11 ms | 112.00 us | 1.00 ms | 1.25 ms | 858.00 us | 97.00 us | 100.00 us | 142.00 us | 18632 | 10 | 27279 |
| 168 | 3.10 ms | 103.00 us | 983.00 us | 1.30 ms | 822.00 us | 117.00 us | 54.00 us | 178.00 us | 20310 | 10 | 25278 |
| 10 | 3.08 ms | 76.00 us | 1.09 ms | 1.12 ms | 866.00 us | 9.00 us | 232.00 us | 134.00 us | 17833 | 9 | 24033 |
| 157 | 3.06 ms | 56.00 us | 992.00 us | 1.10 ms | 959.00 us | 108.00 us | 246.00 us | 41.00 us | 16723 | 12 | 34474 |
| 44 | 3.04 ms | 40.00 us | 1.02 ms | 1.25 ms | 762.00 us | 77.00 us | 96.00 us | 238.00 us | 18720 | 7 | 18036 |
| 163 | 3.04 ms | 39.00 us | 1.02 ms | 1.08 ms | 935.00 us | 81.00 us | 266.00 us | 65.00 us | 16354 | 10 | 28709 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 1 | 342.29 | 3735 |
| mask_excess_over_stage_target_us | 0 | 25.82 | 372 |
| ccl_excess_over_stage_target_us | 0 | 127.00 | 3237 |
| roi_excess_over_stage_target_us | 0 | 54.09 | 619 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 9 |
| ccl | 10 |
| roi | 15 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 27 | 6.74 ms | mixed | 1.09 ms | 4.59 ms | 1.05 ms | -3.73 ms | 5.00 us | -3.24 ms | -52.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.60% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 38 | 3.83 ms | mixed | 995.00 us | 1.65 ms | 1.18 ms | -825.00 us | 105.00 us | -301.00 us | -177.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.62% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 169 | 3.82 ms | ccl_bound | 1.01 ms | 1.82 ms | 984.00 us | -816.00 us | 93.00 us | -474.00 us | 16.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.09% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 3 | 3.70 ms | roi_bound | 1.01 ms | 1.07 ms | 1.62 ms | -701.00 us | 94.00 us | 276.00 us | -619.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.85% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 121 | 3.43 ms | roi_bound | 992.00 us | 1.30 ms | 1.13 ms | -431.00 us | 108.00 us | 46.00 us | -134.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.19% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 28 | 3.37 ms | ccl_bound | 995.00 us | 1.49 ms | 886.00 us | -374.00 us | 105.00 us | -142.00 us | 114.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.41% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 62 | 3.35 ms | mask_bound | 1.41 ms | 1.15 ms | 786.00 us | -352.00 us | -312.00 us | 196.00 us | 214.00 us | 4471 | 10 | 10 | 21487 | 8 | 83.77% | 77.86% | 2 | 2 | 17764 | 4928 | 12400 | 436 | 16959 | 13341 | 13341 | 0 | 0 | 505 | 457 |
| 49 | 3.34 ms | roi_bound | 989.00 us | 1.29 ms | 1.06 ms | -343.00 us | 111.00 us | 58.00 us | -60.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.58% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 161 | 3.34 ms | roi_bound | 985.00 us | 1.14 ms | 1.22 ms | -340.00 us | 115.00 us | 215.00 us | -219.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.59% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 117 | 3.34 ms | roi_bound | 1.03 ms | 1.22 ms | 1.09 ms | -336.00 us | 73.00 us | 134.00 us | -91.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.07% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 20 | 3.32 ms | roi_bound | 981.00 us | 1.20 ms | 1.14 ms | -319.00 us | 119.00 us | 148.00 us | -135.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 74.00% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 0 | 3.31 ms | mask_bound | 1.25 ms | 1.20 ms | 863.00 us | -311.00 us | -151.00 us | 154.00 us | 137.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 75.43% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 171 | 3.29 ms | mask_bound | 1.14 ms | 1.31 ms | 844.00 us | -295.00 us | -43.00 us | 43.00 us | 156.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.31% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 981.00 us | 1.32 ms | 940.00 us | -247.00 us | 119.00 us | 25.00 us | 60.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.25% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 153 | 3.21 ms | aggregate_under_stage_targets | 1.02 ms | 1.22 ms | 975.00 us | -212.00 us | 82.00 us | 132.00 us | 25.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 69.12% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 199 | 3.21 ms | roi_bound | 985.00 us | 1.02 ms | 1.20 ms | -206.00 us | 115.00 us | 328.00 us | -197.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.77% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 116 | 3.19 ms | aggregate_under_stage_targets | 983.00 us | 1.23 ms | 978.00 us | -192.00 us | 117.00 us | 120.00 us | 22.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.15% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 160 | 3.19 ms | roi_bound | 995.00 us | 1.15 ms | 1.04 ms | -192.00 us | 105.00 us | 196.00 us | -42.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.09% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.16 ms | roi_bound | 1.01 ms | 1.04 ms | 1.11 ms | -161.00 us | 94.00 us | 309.00 us | -113.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.84% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 34 | 3.14 ms | aggregate_under_stage_targets | 985.00 us | 1.35 ms | 809.00 us | -141.00 us | 115.00 us | 4.00 us | 191.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 66.50% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 100 | 3.10 ms | mask_bound | 1.47 ms | 914.00 us | 712.00 us | -98.00 us | -372.00 us | 436.00 us | 288.00 us | 2943 | 9 | 9 | 21929 | 7 | 72.91% | 73.73% | 2 | 2 | 13495 | 3361 | 9750 | 384 | 12675 | 10599 | 10599 | 0 | 0 | 465 | 418 |
| 62 | 3.35 ms | mask_bound | 1.41 ms | 1.15 ms | 786.00 us | -352.00 us | -312.00 us | 196.00 us | 214.00 us | 4471 | 10 | 10 | 21487 | 8 | 83.77% | 77.86% | 2 | 2 | 17764 | 4928 | 12400 | 436 | 16959 | 13341 | 13341 | 0 | 0 | 505 | 457 |
| 134 | 2.70 ms | on_target | 1.31 ms | 986.00 us | 395.00 us | 303.00 us | -214.00 us | 364.00 us | 605.00 us | 2775 | 5 | 5 | 11931 | 2 | 31.35% | 36.70% | 3 | 2 | 13647 | 3280 | 9872 | 495 | 12845 | 10935 | 10935 | 0 | 0 | 568 | 505 |
| 0 | 3.31 ms | mask_bound | 1.25 ms | 1.20 ms | 863.00 us | -311.00 us | -151.00 us | 154.00 us | 137.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 75.43% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 171 | 3.29 ms | mask_bound | 1.14 ms | 1.31 ms | 844.00 us | -295.00 us | -43.00 us | 43.00 us | 156.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.31% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 118 | 2.81 ms | on_target | 1.14 ms | 1.34 ms | 334.00 us | 186.00 us | -35.00 us | 6.00 us | 666.00 us | 5604 | 4 | 4 | 10818 | 3 | 67.82% | 67.96% | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 27 | 6.74 ms | mixed | 1.09 ms | 4.59 ms | 1.05 ms | -3.73 ms | 5.00 us | -3.24 ms | -52.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.60% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 16 | 2.73 ms | on_target | 1.09 ms | 1.05 ms | 587.00 us | 273.00 us | 6.00 us | 304.00 us | 413.00 us | 3090 | 8 | 8 | 17698 | 8 | 100.00% | 87.73% | 0 | 0 | 16747 | 3600 | 12711 | 436 | 15931 | 13683 | 13683 | 0 | 0 | 536 | 510 |
| 10 | 3.08 ms | aggregate_under_stage_targets | 1.09 ms | 1.12 ms | 866.00 us | -76.00 us | 9.00 us | 232.00 us | 134.00 us | 3236 | 9 | 9 | 24033 | 7 | 67.44% | 64.66% | 2 | 0 | 17833 | 3834 | 13444 | 555 | 17012 | 14665 | 14665 | 0 | 0 | 666 | 598 |
| 12 | 2.79 ms | on_target | 1.08 ms | 1.05 ms | 655.00 us | 208.00 us | 20.00 us | 295.00 us | 345.00 us | 2932 | 7 | 7 | 19821 | 5 | 62.36% | 64.58% | 2 | 1 | 17044 | 3429 | 13182 | 433 | 16206 | 14158 | 14158 | 0 | 0 | 543 | 497 |
| 98 | 2.42 ms | on_target | 1.08 ms | 940.00 us | 404.00 us | 579.00 us | 24.00 us | 410.00 us | 596.00 us | 3295 | 6 | 6 | 14131 | 4 | 59.50% | 60.89% | 2 | 2 | 13814 | 3707 | 9708 | 399 | 12999 | 10563 | 10563 | 0 | 0 | 456 | 412 |
| 115 | 2.97 ms | on_target | 1.07 ms | 1.23 ms | 661.00 us | 33.00 us | 26.00 us | 119.00 us | 339.00 us | 5110 | 6 | 6 | 24125 | 4 | 73.28% | 72.01% | 2 | 2 | 19216 | 5677 | 13005 | 534 | 18392 | 14145 | 14145 | 0 | 0 | 606 | 567 |
| 188 | 2.41 ms | on_target | 1.07 ms | 1.04 ms | 296.00 us | 588.00 us | 31.00 us | 305.00 us | 704.00 us | 3792 | 4 | 4 | 11980 | 2 | 30.93% | 40.54% | 2 | 2 | 16131 | 4335 | 11275 | 521 | 15307 | 12422 | 12422 | 0 | 0 | 626 | 543 |
| 61 | 2.85 ms | on_target | 1.05 ms | 1.17 ms | 622.00 us | 151.00 us | 47.00 us | 176.00 us | 378.00 us | 4614 | 7 | 7 | 17614 | 5 | 80.68% | 74.59% | 2 | 1 | 18053 | 5138 | 12427 | 488 | 17245 | 13484 | 13484 | 0 | 0 | 569 | 524 |
| 136 | 2.56 ms | on_target | 1.05 ms | 977.00 us | 530.00 us | 440.00 us | 48.00 us | 373.00 us | 470.00 us | 2593 | 6 | 6 | 15262 | 3 | 44.29% | 45.84% | 3 | 2 | 13254 | 3042 | 9760 | 452 | 12443 | 10722 | 10722 | 0 | 0 | 510 | 449 |
| 135 | 2.49 ms | on_target | 1.05 ms | 934.00 us | 507.00 us | 507.00 us | 50.00 us | 416.00 us | 493.00 us | 2737 | 7 | 7 | 17825 | 5 | 61.20% | 63.70% | 2 | 2 | 13723 | 3263 | 9954 | 506 | 12925 | 11056 | 11056 | 0 | 0 | 596 | 526 |
| 190 | 2.55 ms | on_target | 1.05 ms | 1.02 ms | 478.00 us | 446.00 us | 51.00 us | 325.00 us | 522.00 us | 3520 | 5 | 5 | 16176 | 3 | 47.27% | 61.50% | 2 | 2 | 15737 | 4050 | 11165 | 522 | 14912 | 12302 | 12302 | 0 | 0 | 615 | 530 |
| 60 | 2.80 ms | on_target | 1.05 ms | 1.21 ms | 544.00 us | 199.00 us | 52.00 us | 142.00 us | 456.00 us | 4761 | 6 | 6 | 15492 | 4 | 78.01% | 73.16% | 2 | 0 | 18562 | 5319 | 12719 | 524 | 17750 | 13844 | 13844 | 0 | 0 | 601 | 558 |
| 29 | 2.96 ms | on_target | 1.04 ms | 1.43 ms | 487.00 us | 41.00 us | 58.00 us | -78.00 us | 513.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 80.28% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 189 | 2.54 ms | on_target | 1.04 ms | 1.03 ms | 464.00 us | 463.00 us | 59.00 us | 319.00 us | 536.00 us | 3553 | 4 | 4 | 17083 | 2 | 51.22% | 59.91% | 2 | 2 | 15741 | 4130 | 11068 | 543 | 14932 | 12272 | 12272 | 0 | 0 | 661 | 577 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 27 | 6.74 ms | mixed | 1.09 ms | 4.59 ms | 1.05 ms | -3.73 ms | 5.00 us | -3.24 ms | -52.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.60% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 169 | 3.82 ms | ccl_bound | 1.01 ms | 1.82 ms | 984.00 us | -816.00 us | 93.00 us | -474.00 us | 16.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.09% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 38 | 3.83 ms | mixed | 995.00 us | 1.65 ms | 1.18 ms | -825.00 us | 105.00 us | -301.00 us | -177.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.62% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 28 | 3.37 ms | ccl_bound | 995.00 us | 1.49 ms | 886.00 us | -374.00 us | 105.00 us | -142.00 us | 114.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.41% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 39 | 2.89 ms | on_target | 1.00 ms | 1.48 ms | 413.00 us | 106.00 us | 98.00 us | -128.00 us | 587.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 67.31% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 31 | 2.98 ms | on_target | 1.00 ms | 1.44 ms | 529.00 us | 24.00 us | 96.00 us | -91.00 us | 471.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.52% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 37 | 3.06 ms | ccl_bound | 1.00 ms | 1.44 ms | 626.00 us | -64.00 us | 98.00 us | -86.00 us | 374.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.47% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.96 ms | on_target | 1.04 ms | 1.43 ms | 487.00 us | 41.00 us | 58.00 us | -78.00 us | 513.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 80.28% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 30 | 3.14 ms | ccl_bound | 1.01 ms | 1.42 ms | 711.00 us | -140.00 us | 92.00 us | -70.00 us | 289.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 87.62% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 32 | 2.71 ms | on_target | 991.00 us | 1.39 ms | 329.00 us | 294.00 us | 109.00 us | -35.00 us | 671.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.53% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 35 | 2.98 ms | on_target | 986.00 us | 1.37 ms | 625.00 us | 20.00 us | 114.00 us | -18.00 us | 375.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.72% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 40 | 2.93 ms | on_target | 993.00 us | 1.37 ms | 573.00 us | 67.00 us | 107.00 us | -17.00 us | 427.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.33% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 36 | 3.10 ms | ccl_bound | 985.00 us | 1.36 ms | 761.00 us | -105.00 us | 115.00 us | -8.00 us | 239.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.39% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 33 | 2.90 ms | on_target | 989.00 us | 1.35 ms | 562.00 us | 101.00 us | 111.00 us | 2.00 us | 438.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.90% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 34 | 3.14 ms | aggregate_under_stage_targets | 985.00 us | 1.35 ms | 809.00 us | -141.00 us | 115.00 us | 4.00 us | 191.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 66.50% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 118 | 2.81 ms | on_target | 1.14 ms | 1.34 ms | 334.00 us | 186.00 us | -35.00 us | 6.00 us | 666.00 us | 5604 | 4 | 4 | 10818 | 3 | 67.82% | 67.96% | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 981.00 us | 1.32 ms | 940.00 us | -247.00 us | 119.00 us | 25.00 us | 60.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.25% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 120 | 2.94 ms | on_target | 1.02 ms | 1.32 ms | 603.00 us | 56.00 us | 84.00 us | 27.00 us | 397.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.23% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 123 | 2.88 ms | on_target | 993.00 us | 1.32 ms | 570.00 us | 117.00 us | 107.00 us | 31.00 us | 430.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.64% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.80 ms | on_target | 987.00 us | 1.31 ms | 503.00 us | 201.00 us | 113.00 us | 42.00 us | 497.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.55% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.70 ms | roi_bound | 1.01 ms | 1.07 ms | 1.62 ms | -701.00 us | 94.00 us | 276.00 us | -619.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.85% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.34 ms | roi_bound | 985.00 us | 1.14 ms | 1.22 ms | -340.00 us | 115.00 us | 215.00 us | -219.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.59% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.21 ms | roi_bound | 985.00 us | 1.02 ms | 1.20 ms | -206.00 us | 115.00 us | 328.00 us | -197.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.77% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.83 ms | mixed | 995.00 us | 1.65 ms | 1.18 ms | -825.00 us | 105.00 us | -301.00 us | -177.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.62% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 3.32 ms | roi_bound | 981.00 us | 1.20 ms | 1.14 ms | -319.00 us | 119.00 us | 148.00 us | -135.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 74.00% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 3.43 ms | roi_bound | 992.00 us | 1.30 ms | 1.13 ms | -431.00 us | 108.00 us | 46.00 us | -134.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.19% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 3.16 ms | roi_bound | 1.01 ms | 1.04 ms | 1.11 ms | -161.00 us | 94.00 us | 309.00 us | -113.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.84% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.34 ms | roi_bound | 1.03 ms | 1.22 ms | 1.09 ms | -336.00 us | 73.00 us | 134.00 us | -91.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.07% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 3.34 ms | roi_bound | 989.00 us | 1.29 ms | 1.06 ms | -343.00 us | 111.00 us | 58.00 us | -60.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.58% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 6.74 ms | mixed | 1.09 ms | 4.59 ms | 1.05 ms | -3.73 ms | 5.00 us | -3.24 ms | -52.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.60% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 160 | 3.19 ms | roi_bound | 995.00 us | 1.15 ms | 1.04 ms | -192.00 us | 105.00 us | 196.00 us | -42.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.09% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 169 | 3.82 ms | ccl_bound | 1.01 ms | 1.82 ms | 984.00 us | -816.00 us | 93.00 us | -474.00 us | 16.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.09% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 116 | 3.19 ms | aggregate_under_stage_targets | 983.00 us | 1.23 ms | 978.00 us | -192.00 us | 117.00 us | 120.00 us | 22.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.15% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 150 | 2.98 ms | on_target | 1.00 ms | 994.00 us | 977.00 us | 24.00 us | 96.00 us | 356.00 us | 23.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.97% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 3.21 ms | aggregate_under_stage_targets | 1.02 ms | 1.22 ms | 975.00 us | -212.00 us | 82.00 us | 132.00 us | 25.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 69.12% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 157 | 3.06 ms | aggregate_under_stage_targets | 992.00 us | 1.10 ms | 959.00 us | -56.00 us | 108.00 us | 246.00 us | 41.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 58.49% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 11 | 3.13 ms | aggregate_under_stage_targets | 1.04 ms | 1.15 ms | 940.00 us | -130.00 us | 63.00 us | 198.00 us | 60.00 us | 3123 | 9 | 9 | 25207 | 7 | 69.29% | 61.06% | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 981.00 us | 1.32 ms | 940.00 us | -247.00 us | 119.00 us | 25.00 us | 60.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.25% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 163 | 3.04 ms | aggregate_under_stage_targets | 1.02 ms | 1.08 ms | 935.00 us | -39.00 us | 81.00 us | 266.00 us | 65.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 82.35% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 77 | 2.89 ms | on_target | 1.00 ms | 972.00 us | 914.00 us | 113.00 us | 100.00 us | 378.00 us | 86.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 78.77% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.43 ms | roi_bound | 992.00 us | 1.30 ms | 1.13 ms | -431.00 us | 108.00 us | 46.00 us | -134.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.19% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.70 ms | roi_bound | 1.01 ms | 1.07 ms | 1.62 ms | -701.00 us | 94.00 us | 276.00 us | -619.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.85% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.34 ms | roi_bound | 1.03 ms | 1.22 ms | 1.09 ms | -336.00 us | 73.00 us | 134.00 us | -91.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.07% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 981.00 us | 1.32 ms | 940.00 us | -247.00 us | 119.00 us | 25.00 us | 60.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.25% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.96 ms | on_target | 987.00 us | 1.06 ms | 914.00 us | 41.00 us | 113.00 us | 293.00 us | 86.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 65.64% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.96 ms | on_target | 997.00 us | 1.13 ms | 832.00 us | 41.00 us | 103.00 us | 221.00 us | 168.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 57.81% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.19 ms | aggregate_under_stage_targets | 983.00 us | 1.23 ms | 978.00 us | -192.00 us | 117.00 us | 120.00 us | 22.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.15% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.34 ms | roi_bound | 985.00 us | 1.14 ms | 1.22 ms | -340.00 us | 115.00 us | 215.00 us | -219.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.59% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.80 ms | on_target | 1.01 ms | 1.00 ms | 787.00 us | 198.00 us | 91.00 us | 345.00 us | 213.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 62.89% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.21 ms | roi_bound | 985.00 us | 1.02 ms | 1.20 ms | -206.00 us | 115.00 us | 328.00 us | -197.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.77% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.19 ms | roi_bound | 995.00 us | 1.15 ms | 1.04 ms | -192.00 us | 105.00 us | 196.00 us | -42.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.09% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.16 ms | roi_bound | 1.01 ms | 1.04 ms | 1.11 ms | -161.00 us | 94.00 us | 309.00 us | -113.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.84% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.06 ms | aggregate_under_stage_targets | 992.00 us | 1.10 ms | 959.00 us | -56.00 us | 108.00 us | 246.00 us | 41.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 58.49% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.32 ms | roi_bound | 981.00 us | 1.20 ms | 1.14 ms | -319.00 us | 119.00 us | 148.00 us | -135.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 74.00% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.34 ms | roi_bound | 989.00 us | 1.29 ms | 1.06 ms | -343.00 us | 111.00 us | 58.00 us | -60.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.58% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.83 ms | mixed | 995.00 us | 1.65 ms | 1.18 ms | -825.00 us | 105.00 us | -301.00 us | -177.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.62% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.89 ms | on_target | 976.00 us | 1.04 ms | 872.00 us | 113.00 us | 124.00 us | 312.00 us | 128.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 86.23% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.98 ms | on_target | 1.00 ms | 994.00 us | 977.00 us | 24.00 us | 96.00 us | 356.00 us | 23.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.97% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.76 ms | on_target | 988.00 us | 1.03 ms | 738.00 us | 239.00 us | 112.00 us | 315.00 us | 262.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 52.84% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.82 ms | ccl_bound | 1.01 ms | 1.82 ms | 984.00 us | -816.00 us | 93.00 us | -474.00 us | 16.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.09% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 995.00 us | 1.65 ms | 1.18 ms | -825.00 us | 105.00 us | -301.00 us | -177.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.62% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.89 ms | on_target | 1.00 ms | 1.48 ms | 413.00 us | 106.00 us | 98.00 us | -128.00 us | 587.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 67.31% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.37 ms | ccl_bound | 995.00 us | 1.49 ms | 886.00 us | -374.00 us | 105.00 us | -142.00 us | 114.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.41% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.96 ms | on_target | 1.04 ms | 1.43 ms | 487.00 us | 41.00 us | 58.00 us | -78.00 us | 513.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 80.28% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.06 ms | ccl_bound | 1.00 ms | 1.44 ms | 626.00 us | -64.00 us | 98.00 us | -86.00 us | 374.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.47% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.98 ms | on_target | 1.00 ms | 1.44 ms | 529.00 us | 24.00 us | 96.00 us | -91.00 us | 471.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.52% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.82 ms | ccl_bound | 1.01 ms | 1.82 ms | 984.00 us | -816.00 us | 93.00 us | -474.00 us | 16.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.09% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.14 ms | ccl_bound | 1.01 ms | 1.42 ms | 711.00 us | -140.00 us | 92.00 us | -70.00 us | 289.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 87.62% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.93 ms | on_target | 993.00 us | 1.37 ms | 573.00 us | 67.00 us | 107.00 us | -17.00 us | 427.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.33% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 981.00 us | 1.32 ms | 940.00 us | -247.00 us | 119.00 us | 25.00 us | 60.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.25% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.10 ms | aggregate_under_stage_targets | 983.00 us | 1.30 ms | 822.00 us | -103.00 us | 117.00 us | 54.00 us | 178.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.90% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.71 ms | on_target | 991.00 us | 1.39 ms | 329.00 us | 294.00 us | 109.00 us | -35.00 us | 671.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.53% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.88 ms | on_target | 993.00 us | 1.32 ms | 570.00 us | 117.00 us | 107.00 us | 31.00 us | 430.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.64% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.95 ms | on_target | 1.03 ms | 1.29 ms | 630.00 us | 47.00 us | 65.00 us | 63.00 us | 370.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 53.96% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 6.74 ms | mixed | 1.09 ms | 4.59 ms | 1.05 ms | -3.73 ms | 5.00 us | -3.24 ms | -52.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.60% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.10 ms | ccl_bound | 985.00 us | 1.36 ms | 761.00 us | -105.00 us | 115.00 us | -8.00 us | 239.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.39% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.29 ms | mask_bound | 1.14 ms | 1.31 ms | 844.00 us | -295.00 us | -43.00 us | 43.00 us | 156.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.31% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.94 ms | on_target | 1.02 ms | 1.32 ms | 603.00 us | 56.00 us | 84.00 us | 27.00 us | 397.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.23% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 2.98 ms | on_target | 986.00 us | 1.37 ms | 625.00 us | 20.00 us | 114.00 us | -18.00 us | 375.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.72% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.90 ms | on_target | 989.00 us | 1.35 ms | 562.00 us | 101.00 us | 111.00 us | 2.00 us | 438.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.90% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 995.00 us | 1.65 ms | 1.18 ms | -825.00 us | 105.00 us | -301.00 us | -177.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.62% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.89 ms | on_target | 1.00 ms | 1.48 ms | 413.00 us | 106.00 us | 98.00 us | -128.00 us | 587.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 67.31% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.37 ms | ccl_bound | 995.00 us | 1.49 ms | 886.00 us | -374.00 us | 105.00 us | -142.00 us | 114.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.41% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.06 ms | ccl_bound | 1.00 ms | 1.44 ms | 626.00 us | -64.00 us | 98.00 us | -86.00 us | 374.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.47% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.96 ms | on_target | 1.04 ms | 1.43 ms | 487.00 us | 41.00 us | 58.00 us | -78.00 us | 513.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 80.28% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.98 ms | on_target | 1.00 ms | 1.44 ms | 529.00 us | 24.00 us | 96.00 us | -91.00 us | 471.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.52% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.14 ms | ccl_bound | 1.01 ms | 1.42 ms | 711.00 us | -140.00 us | 92.00 us | -70.00 us | 289.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 87.62% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 6.74 ms | mixed | 1.09 ms | 4.59 ms | 1.05 ms | -3.73 ms | 5.00 us | -3.24 ms | -52.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.60% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 2.98 ms | on_target | 986.00 us | 1.37 ms | 625.00 us | 20.00 us | 114.00 us | -18.00 us | 375.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.72% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.71 ms | on_target | 991.00 us | 1.39 ms | 329.00 us | 294.00 us | 109.00 us | -35.00 us | 671.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.53% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.10 ms | ccl_bound | 985.00 us | 1.36 ms | 761.00 us | -105.00 us | 115.00 us | -8.00 us | 239.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.39% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.14 ms | aggregate_under_stage_targets | 985.00 us | 1.35 ms | 809.00 us | -141.00 us | 115.00 us | 4.00 us | 191.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 66.50% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.90 ms | on_target | 989.00 us | 1.35 ms | 562.00 us | 101.00 us | 111.00 us | 2.00 us | 438.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.90% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.93 ms | on_target | 993.00 us | 1.37 ms | 573.00 us | 67.00 us | 107.00 us | -17.00 us | 427.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.33% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 981.00 us | 1.32 ms | 940.00 us | -247.00 us | 119.00 us | 25.00 us | 60.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.25% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.82 ms | ccl_bound | 1.01 ms | 1.82 ms | 984.00 us | -816.00 us | 93.00 us | -474.00 us | 16.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.09% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.88 ms | on_target | 993.00 us | 1.32 ms | 570.00 us | 117.00 us | 107.00 us | 31.00 us | 430.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.64% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.80 ms | on_target | 987.00 us | 1.31 ms | 503.00 us | 201.00 us | 113.00 us | 42.00 us | 497.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.55% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.94 ms | on_target | 1.02 ms | 1.32 ms | 603.00 us | 56.00 us | 84.00 us | 27.00 us | 397.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.23% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.87 ms | on_target | 977.00 us | 1.29 ms | 601.00 us | 128.00 us | 123.00 us | 57.00 us | 399.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 70.88% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

