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
| estimated_total | 2.79 ms | 2.76 ms | 3.33 ms | 3.92 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.02 ms | 1.00 ms | 1.08 ms | 1.46 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.15 ms | 1.13 ms | 1.42 ms | 1.71 ms |
| run_length_ccl_scan | 1.12 ms | 1.10 ms | 1.38 ms | 1.66 ms |
| run_length_ccl_finalize | 26.78 us | 26.06 us | 37.19 us | 45.24 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.78 us | 26.06 us | 37.19 us | 45.24 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 628.13 us | 611.31 us | 1.05 ms | 1.60 ms |
| roi_decode | 10.69 us | 9.76 us | 21.65 us | 43.09 us |
| roi_prefilter_candidate_decode_total | 639.34 us | 623.11 us | 1.07 ms | 1.61 ms |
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
| > 2.50 ms | 166 |
| > 3.00 ms | 41 |
| > 3.50 ms | 2 |
| > 4.00 ms | 0 |
| real max | 3.92 ms |
| diagnostic max without single slowest frame | 3.70 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 3 |
| ccl_bound | 12 |
| roi_bound | 9 |
| mixed | 2 |
| aggregate_under_stage_targets | 15 |
| total | 41 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 3 |
| ccl | 12 |
| roi | 9 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 15 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 41 |
| avg_zero_quad_area_share | 73.96% |
| avg_zero_quad_time_share | 68.82% |
| frames_zero_quad_area_ge_75pct | 22 |
| frames_zero_quad_time_ge_75pct | 17 |
| avg_zero_quad_rois | 7.15 |

- ROI tail class thresholds: `high_zero_quad` means zero-quad ROI time >= 75.00%; `large_area` means merged ROI area >= 40000 px.

| ROI Tail Class | Over-3ms Frames |
| --- | ---: |
| high_zero_quad | 14 |
| large_area | 3 |
| mixed_high_zero_quad_large_area | 3 |
| mixed_or_moderate | 21 |

| ROI Tail Class | mask_bound | ccl_bound | roi_bound | mixed | aggregate_under_stage_targets |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 1 | 6 | 2 | 2 | 3 |
| large_area | 0 | 0 | 1 | 0 | 2 |
| mixed_high_zero_quad_large_area | 0 | 0 | 2 | 0 | 1 |
| mixed_or_moderate | 2 | 6 | 4 | 0 | 9 |

| ROI Tail Class | Frames | Avg Total | Avg Mask | Avg CCL | Avg ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 14 | 3.25 ms | 1.04 ms | 1.33 ms | 876.00 us |
| large_area | 3 | 3.30 ms | 1.02 ms | 1.28 ms | 998.00 us |
| mixed_high_zero_quad_large_area | 3 | 3.39 ms | 1.02 ms | 1.17 ms | 1.20 ms |
| mixed_or_moderate | 21 | 3.16 ms | 1.04 ms | 1.26 ms | 867.00 us |

| ROI Tail Class | Frames | P95 Total | P95 Mask | P95 CCL | P95 ROI | Dominant P95 Stage |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| high_zero_quad | 14 | 3.92 ms | 1.41 ms | 1.71 ms | 1.23 ms | ccl |
| large_area | 3 | 3.42 ms | 1.05 ms | 1.34 ms | 1.14 ms | ccl |
| mixed_high_zero_quad_large_area | 3 | 3.70 ms | 1.03 ms | 1.22 ms | 1.60 ms | roi |
| mixed_or_moderate | 21 | 3.36 ms | 1.24 ms | 1.44 ms | 1.13 ms | ccl |

| ROI Tail Class | Frames | Max Total | Total Frame | Max Mask | Mask Frame | Max CCL | CCL Frame | Max ROI | ROI Frame | Dominant Max Stage |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| high_zero_quad | 14 | 3.92 ms | 38 | 1.41 ms | 51 | 1.71 ms | 38 | 1.23 ms | 199 | ccl |
| large_area | 3 | 3.42 ms | 121 | 1.05 ms | 126 | 1.34 ms | 124 | 1.14 ms | 121 | ccl |
| mixed_high_zero_quad_large_area | 3 | 3.70 ms | 3 | 1.03 ms | 117 | 1.22 ms | 116 | 1.60 ms | 3 | roi |
| mixed_or_moderate | 21 | 3.40 ms | 169 | 1.27 ms | 0 | 1.56 ms | 37 | 1.23 ms | 161 | ccl |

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
| mask_bound | 3 | 9.67 | 24853.67 | 34474 | 157 | 6.67 | 77.32% | 70.11% | 77.17% | 51 | 1 |
| ccl_bound | 12 | 8.92 | 20293.00 | 29067 | 169 | 6.67 | 78.99% | 72.38% | 88.48% | 30 | 6 |
| roi_bound | 9 | 10.22 | 40895.44 | 57681 | 121 | 7.67 | 71.37% | 66.24% | 85.31% | 3 | 4 |
| mixed | 2 | 13.50 | 29478.50 | 30351 | 38 | 11.50 | 92.04% | 82.55% | 83.37% | 38 | 2 |
| aggregate_under_stage_targets | 15 | 9.53 | 29104.67 | 44015 | 124 | 6.73 | 68.41% | 65.42% | 84.47% | 9 | 4 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound max_area | mixed_or_moderate | 157 | 3.33 ms | 1.24 ms | 1.14 ms | 941.00 us | 16723 | 29.73% | 67.46% | 2.79% | 12 | 34474 | 12 | 34474 | 11520 | 7 | 65.89% | 59.19% | 4482 |
| mask_bound max_zero_quad_time | high_zero_quad | 51 | 3.39 ms | 1.41 ms | 1.31 ms | 666.00 us | 20016 | 28.05% | 69.53% | 2.40% | 8 | 18143 | 8 | 18143 | 4488 | 6 | 84.70% | 77.17% | 5086 |
| ccl_bound max_area | mixed_or_moderate | 169 | 3.40 ms | 1.10 ms | 1.36 ms | 948.00 us | 20835 | 32.91% | 64.43% | 2.64% | 12 | 29067 | 12 | 29067 | 4828 | 7 | 51.43% | 56.11% | 6277 |
| ccl_bound max_zero_quad_time | high_zero_quad | 30 | 3.08 ms | 987.00 us | 1.40 ms | 695.00 us | 22296 | 30.74% | 66.91% | 2.34% | 8 | 17452 | 8 | 17452 | 3420 | 8 | 100.00% | 88.48% | 6244 |
| roi_bound max_area | large_area | 121 | 3.42 ms | 994.00 us | 1.28 ms | 1.14 ms | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 6 | 88.21% | 73.11% | 5549 |
| roi_bound max_zero_quad_time | mixed_high_zero_quad_large_area | 3 | 3.70 ms | 1.02 ms | 1.08 ms | 1.60 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.31% | 2748 |
| mixed max_area | high_zero_quad | 38 | 3.92 ms | 1.02 ms | 1.71 ms | 1.19 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 83.37% | 7905 |
| aggregate_under_stage_targets max_area | large_area | 124 | 3.30 ms | 1.01 ms | 1.34 ms | 957.00 us | 20882 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 2 | 11.90% | 19.12% | 6118 |
| aggregate_under_stage_targets max_zero_quad_time | high_zero_quad | 9 | 3.04 ms | 1.06 ms | 1.08 ms | 889.00 us | 17250 | 20.67% | 76.50% | 2.82% | 10 | 24264 | 10 | 24264 | 3780 | 9 | 95.93% | 84.47% | 3014 |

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
| total | 38 | 3.92 ms | 1.02 ms | 1.71 ms | 1.19 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 83.37% | 7905 |
| ccl | 38 | 3.92 ms | 1.02 ms | 1.71 ms | 1.19 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 83.37% | 7905 |
| roi | 3 | 3.70 ms | 1.02 ms | 1.08 ms | 1.60 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.31% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | 1.71 ms | 1.19 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | 1.71 ms | 1.19 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.70 ms | 1.08 ms | 1.60 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.70 ms | 1.02 ms | 1.08 ms | 1.60 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.31% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 199 | 3.33 ms | 1.05 ms | 1.04 ms | 1.23 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 76.15% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 161 | 3.36 ms | 990.00 us | 1.14 ms | 1.23 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 42.13% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 13 | 3.18 ms | 1.03 ms | 1.04 ms | 1.11 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 66.54% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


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
| 1 | 389.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.31% | 31.60% |
| 2 | 340.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.25% | 25.59% |
| 3 | 114.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.12% | 7.12% |
| 4 | 89.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.56% | 5.47% |
| 5 | 87.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.43% | 5.21% |
| 6 | 65.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.06% | 4.01% |
| 7 | 60.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.75% | 4.05% |
| 8 | 59.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.68% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 72.03 ms | 81.67% | 367 | 16.16 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 88.19 ms | 64.00 us | 28 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.01 ms | 62.92% | 72 | 5.90 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 15.91 ms | 118.00 us | 20 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.33 ms | 71.17% | 2 | 943.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.27 ms | 409.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 485.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 429.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.50% | 1.08% |
| 3 | 426.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 1.58% |
| 4 | 389.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.04% |
| 5 | 360.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.47% |
| 6 | 342.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 2.88% |
| 7 | 340.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 3.28% |
| 8 | 316.00 us | 8610 | 2480 | 28.80% | 519 | 2325 | 2 | 68 | 0.37% | 3.65% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.70 ms | 1.60 ms | 1.36 ms | 85.31% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 3.92 ms | 1.19 ms | 993.00 us | 83.37% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 3.33 ms | 1.23 ms | 936.00 us | 76.15% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 3.41 ms | 1.09 ms | 897.00 us | 82.59% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 27 | 3.43 ms | 1.05 ms | 855.00 us | 81.73% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 6 | 121 | 3.42 ms | 1.14 ms | 832.00 us | 73.11% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 7 | 20 | 3.34 ms | 1.13 ms | 831.00 us | 73.80% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 8 | 117 | 3.30 ms | 1.07 ms | 817.00 us | 76.42% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 116 | 3.18 ms | 943.00 us | 793.00 us | 84.09% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 150 | 2.98 ms | 990.00 us | 765.00 us | 77.27% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |
| 11 | 163 | 3.02 ms | 930.00 us | 762.00 us | 81.93% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 7 | 2.92 ms | 885.00 us | 753.00 us | 85.08% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.36 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 993.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 936.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 897.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 27 | 855.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 6 | 121 | 832.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 7 | 20 | 831.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 8 | 117 | 817.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.78 ms | 217.00 us | 85.00 us | 492.00 us |
| 4-7 | 125 | 672 | 1751330 | 53.66 ms | 429.00 us | 79.00 us | 832.00 us |
| 8-11 | 29 | 259 | 639834 | 20.09 ms | 692.00 us | 77.00 us | 1.36 ms |
| 12+ | 1 | 12 | 26041 | 855.00 us | 855.00 us | 71.00 us | 855.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 40.67 us | 37.00 us | 70.00 us | 247.00 us | 43.03 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 40.32 us | 36.00 us | 69.00 us | 246.00 us | 42.66 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 32.48 us | 30.00 us | 53.00 us | 223.00 us | 34.37 ms |
| quad_filter | 3.00 us | 3.00 us | 6.00 us | 15.00 us | 3.17 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2886 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 3.30 ms | 303.00 us | 1.01 ms | 1.34 ms | 957.00 us | 94.00 us | 12.00 us | 43.00 us | 20882 | 8 | 44015 |
| 126 | 3.19 ms | 185.00 us | 1.05 ms | 1.23 ms | 900.00 us | 46.00 us | 119.00 us | 100.00 us | 17284 | 7 | 42000 |
| 116 | 3.18 ms | 184.00 us | 1.02 ms | 1.22 ms | 943.00 us | 84.00 us | 126.00 us | 57.00 us | 18987 | 6 | 40701 |
| 153 | 3.15 ms | 151.00 us | 997.00 us | 1.21 ms | 943.00 us | 103.00 us | 140.00 us | 57.00 us | 18634 | 11 | 28666 |
| 171 | 3.15 ms | 145.00 us | 1.01 ms | 1.30 ms | 833.00 us | 88.00 us | 52.00 us | 167.00 us | 19474 | 9 | 23900 |
| 168 | 3.12 ms | 122.00 us | 986.00 us | 1.31 ms | 823.00 us | 114.00 us | 38.00 us | 177.00 us | 20310 | 10 | 25278 |
| 155 | 3.12 ms | 115.00 us | 1.01 ms | 1.25 ms | 858.00 us | 93.00 us | 101.00 us | 142.00 us | 18632 | 10 | 27279 |
| 113 | 3.04 ms | 43.00 us | 1.01 ms | 1.26 ms | 772.00 us | 92.00 us | 88.00 us | 228.00 us | 19526 | 8 | 23637 |
| 173 | 3.04 ms | 38.00 us | 1.00 ms | 1.15 ms | 891.00 us | 100.00 us | 204.00 us | 109.00 us | 17435 | 12 | 27959 |
| 9 | 3.04 ms | 36.00 us | 1.06 ms | 1.08 ms | 889.00 us | 35.00 us | 269.00 us | 111.00 us | 17250 | 10 | 24264 |
| 167 | 3.02 ms | 25.00 us | 991.00 us | 1.21 ms | 825.00 us | 109.00 us | 142.00 us | 175.00 us | 18612 | 11 | 23963 |
| 70 | 3.02 ms | 24.00 us | 1.01 ms | 1.12 ms | 888.00 us | 89.00 us | 226.00 us | 112.00 us | 17116 | 10 | 25338 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 16 | 219.71 | 915 |
| mask_excess_over_stage_target_us | 0 | 15.17 | 314 |
| ccl_excess_over_stage_target_us | 0 | 31.61 | 355 |
| roi_excess_over_stage_target_us | 0 | 45.59 | 600 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 11 |
| ccl | 17 |
| roi | 13 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.02 ms | 1.71 ms | 1.19 ms | -915.00 us | 82.00 us | -355.00 us | -191.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.37% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.70 ms | roi_bound | 1.02 ms | 1.08 ms | 1.60 ms | -698.00 us | 81.00 us | 271.00 us | -600.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.31% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 27 | 3.43 ms | mixed | 997.00 us | 1.39 ms | 1.05 ms | -433.00 us | 103.00 us | -38.00 us | -46.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.73% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 3.42 ms | roi_bound | 994.00 us | 1.28 ms | 1.14 ms | -416.00 us | 106.00 us | 68.00 us | -138.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.11% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 3.41 ms | roi_bound | 997.00 us | 1.32 ms | 1.09 ms | -409.00 us | 103.00 us | 26.00 us | -86.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 82.59% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 169 | 3.40 ms | ccl_bound | 1.10 ms | 1.36 ms | 948.00 us | -405.00 us | 4.00 us | -10.00 us | 52.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.11% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 51 | 3.39 ms | mask_bound | 1.41 ms | 1.31 ms | 666.00 us | -392.00 us | -314.00 us | 39.00 us | 334.00 us | 5086 | 8 | 8 | 18143 | 6 | 84.70% | 77.17% | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 161 | 3.36 ms | roi_bound | 990.00 us | 1.14 ms | 1.23 ms | -360.00 us | 110.00 us | 208.00 us | -227.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 42.13% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 3.34 ms | roi_bound | 1.00 ms | 1.21 ms | 1.13 ms | -339.00 us | 98.00 us | 139.00 us | -126.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.80% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 157 | 3.33 ms | mask_bound | 1.24 ms | 1.14 ms | 941.00 us | -326.00 us | -141.00 us | 207.00 us | 59.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.19% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 199 | 3.33 ms | roi_bound | 1.05 ms | 1.04 ms | 1.23 ms | -326.00 us | 48.00 us | 306.00 us | -229.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.15% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 124 | 3.30 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 957.00 us | -303.00 us | 94.00 us | 12.00 us | 43.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.12% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 117 | 3.30 ms | roi_bound | 1.03 ms | 1.20 ms | 1.07 ms | -301.00 us | 70.00 us | 149.00 us | -69.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.42% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 45 | 3.29 ms | ccl_bound | 996.00 us | 1.43 ms | 860.00 us | -287.00 us | 104.00 us | -79.00 us | 140.00 us | 4728 | 11 | 11 | 24303 | 8 | 84.24% | 76.86% | 3 | 1 | 19890 | 5250 | 14131 | 509 | 19074 | 15215 | 15215 | 0 | 0 | 575 | 522 |
| 36 | 3.26 ms | ccl_bound | 1.08 ms | 1.39 ms | 779.00 us | -258.00 us | 16.00 us | -43.00 us | 221.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 80.23% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 37 | 3.25 ms | ccl_bound | 1.04 ms | 1.56 ms | 650.00 us | -252.00 us | 61.00 us | -212.00 us | 350.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.00% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 0 | 3.24 ms | mask_bound | 1.27 ms | 1.19 ms | 784.00 us | -239.00 us | -167.00 us | 163.00 us | 216.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.97% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 28 | 3.23 ms | ccl_bound | 994.00 us | 1.47 ms | 774.00 us | -235.00 us | 106.00 us | -116.00 us | 226.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.74% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 160 | 3.21 ms | roi_bound | 997.00 us | 1.16 ms | 1.05 ms | -212.00 us | 103.00 us | 188.00 us | -51.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 20.17% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 34 | 3.19 ms | ccl_bound | 989.00 us | 1.41 ms | 794.00 us | -191.00 us | 111.00 us | -57.00 us | 206.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.36% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 81 | 2.99 ms | on_target | 1.46 ms | 1.10 ms | 430.00 us | 13.00 us | -357.00 us | 251.00 us | 570.00 us | 4707 | 6 | 6 | 13233 | 4 | 62.95% | 65.81% | 2 | 2 | 16405 | 5176 | 10809 | 420 | 15591 | 11741 | 11741 | 0 | 0 | 512 | 469 |
| 51 | 3.39 ms | mask_bound | 1.41 ms | 1.31 ms | 666.00 us | -392.00 us | -314.00 us | 39.00 us | 334.00 us | 5086 | 8 | 8 | 18143 | 6 | 84.70% | 77.17% | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 0 | 3.24 ms | mask_bound | 1.27 ms | 1.19 ms | 784.00 us | -239.00 us | -167.00 us | 163.00 us | 216.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.97% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 157 | 3.33 ms | mask_bound | 1.24 ms | 1.14 ms | 941.00 us | -326.00 us | -141.00 us | 207.00 us | 59.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.19% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 22 | 2.81 ms | on_target | 1.10 ms | 1.11 ms | 598.00 us | 193.00 us | 3.00 us | 240.00 us | 402.00 us | 3582 | 7 | 7 | 16498 | 7 | 100.00% | 87.62% | 0 | 0 | 17497 | 4163 | 12820 | 514 | 16695 | 13967 | 13967 | 0 | 0 | 633 | 581 |
| 169 | 3.40 ms | ccl_bound | 1.10 ms | 1.36 ms | 948.00 us | -405.00 us | 4.00 us | -10.00 us | 52.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.11% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 64 | 2.51 ms | on_target | 1.09 ms | 1.13 ms | 283.00 us | 490.00 us | 7.00 us | 217.00 us | 717.00 us | 4211 | 4 | 4 | 7817 | 3 | 74.09% | 69.96% | 1 | 1 | 16941 | 4684 | 11801 | 456 | 16109 | 12772 | 12772 | 0 | 0 | 515 | 473 |
| 36 | 3.26 ms | ccl_bound | 1.08 ms | 1.39 ms | 779.00 us | -258.00 us | 16.00 us | -43.00 us | 221.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 80.23% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 185 | 2.69 ms | on_target | 1.08 ms | 1.11 ms | 498.00 us | 307.00 us | 17.00 us | 239.00 us | 502.00 us | 3672 | 6 | 6 | 16321 | 4 | 48.88% | 57.02% | 2 | 2 | 16358 | 4218 | 11604 | 536 | 15537 | 12770 | 12770 | 0 | 0 | 630 | 546 |
| 79 | 2.53 ms | on_target | 1.08 ms | 1.09 ms | 366.00 us | 469.00 us | 24.00 us | 262.00 us | 634.00 us | 4592 | 5 | 5 | 11854 | 3 | 58.23% | 60.65% | 2 | 2 | 16154 | 4989 | 10788 | 377 | 15343 | 11606 | 11606 | 0 | 0 | 441 | 397 |
| 95 | 2.84 ms | on_target | 1.07 ms | 1.14 ms | 630.00 us | 156.00 us | 26.00 us | 211.00 us | 370.00 us | 4777 | 9 | 9 | 20419 | 6 | 58.74% | 59.20% | 3 | 2 | 16662 | 5227 | 11007 | 428 | 15841 | 11924 | 11924 | 0 | 0 | 489 | 450 |
| 141 | 2.50 ms | on_target | 1.07 ms | 1.16 ms | 271.00 us | 497.00 us | 29.00 us | 189.00 us | 729.00 us | 4923 | 3 | 3 | 10019 | 1 | 23.15% | 29.15% | 2 | 2 | 17183 | 5419 | 11274 | 490 | 16391 | 12326 | 12326 | 0 | 0 | 562 | 496 |
| 9 | 3.04 ms | aggregate_under_stage_targets | 1.06 ms | 1.08 ms | 889.00 us | -36.00 us | 35.00 us | 269.00 us | 111.00 us | 3014 | 10 | 10 | 24264 | 9 | 95.93% | 84.47% | 1 | 0 | 17250 | 3566 | 13197 | 487 | 16419 | 14290 | 14290 | 0 | 0 | 606 | 552 |
| 23 | 2.76 ms | on_target | 1.06 ms | 1.11 ms | 593.00 us | 243.00 us | 42.00 us | 244.00 us | 407.00 us | 3466 | 8 | 8 | 14866 | 8 | 100.00% | 83.30% | 0 | 0 | 17400 | 4059 | 12826 | 515 | 16577 | 13980 | 13980 | 0 | 0 | 639 | 593 |
| 97 | 2.75 ms | on_target | 1.05 ms | 1.01 ms | 691.00 us | 245.00 us | 45.00 us | 343.00 us | 309.00 us | 3542 | 9 | 9 | 21375 | 7 | 72.72% | 71.92% | 2 | 1 | 14285 | 3991 | 9871 | 423 | 13473 | 10786 | 10786 | 0 | 0 | 492 | 449 |
| 126 | 3.19 ms | aggregate_under_stage_targets | 1.05 ms | 1.23 ms | 900.00 us | -185.00 us | 46.00 us | 119.00 us | 100.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 53.22% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 199 | 3.33 ms | roi_bound | 1.05 ms | 1.04 ms | 1.23 ms | -326.00 us | 48.00 us | 306.00 us | -229.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.15% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 111 | 2.99 ms | on_target | 1.05 ms | 1.30 ms | 634.00 us | 14.00 us | 49.00 us | 51.00 us | 366.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 71.13% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |
| 5 | 2.98 ms | on_target | 1.05 ms | 1.20 ms | 737.00 us | 20.00 us | 53.00 us | 155.00 us | 263.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 63.90% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 170 | 3.12 ms | ccl_bound | 1.04 ms | 1.43 ms | 649.00 us | -124.00 us | 55.00 us | -78.00 us | 351.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 52.08% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.02 ms | 1.71 ms | 1.19 ms | -915.00 us | 82.00 us | -355.00 us | -191.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.37% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 37 | 3.25 ms | ccl_bound | 1.04 ms | 1.56 ms | 650.00 us | -252.00 us | 61.00 us | -212.00 us | 350.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.00% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 39 | 2.94 ms | on_target | 1.01 ms | 1.51 ms | 416.00 us | 61.00 us | 87.00 us | -159.00 us | 584.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.82% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 994.00 us | 1.47 ms | 774.00 us | -235.00 us | 106.00 us | -116.00 us | 226.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.74% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 40 | 3.02 ms | ccl_bound | 1.00 ms | 1.44 ms | 575.00 us | -16.00 us | 100.00 us | -90.00 us | 425.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.56% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 29 | 2.91 ms | on_target | 992.00 us | 1.43 ms | 490.00 us | 88.00 us | 108.00 us | -80.00 us | 510.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.83% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 45 | 3.29 ms | ccl_bound | 996.00 us | 1.43 ms | 860.00 us | -287.00 us | 104.00 us | -79.00 us | 140.00 us | 4728 | 11 | 11 | 24303 | 8 | 84.24% | 76.86% | 3 | 1 | 19890 | 5250 | 14131 | 509 | 19074 | 15215 | 15215 | 0 | 0 | 575 | 522 |
| 170 | 3.12 ms | ccl_bound | 1.04 ms | 1.43 ms | 649.00 us | -124.00 us | 55.00 us | -78.00 us | 351.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 52.08% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 31 | 2.94 ms | on_target | 991.00 us | 1.43 ms | 523.00 us | 58.00 us | 109.00 us | -76.00 us | 477.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.30% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 46 | 3.03 ms | ccl_bound | 999.00 us | 1.42 ms | 609.00 us | -33.00 us | 101.00 us | -73.00 us | 391.00 us | 4640 | 7 | 7 | 16349 | 5 | 85.69% | 77.50% | 2 | 0 | 19906 | 5183 | 14196 | 527 | 19106 | 15316 | 15316 | 0 | 0 | 593 | 543 |
| 35 | 3.03 ms | ccl_bound | 992.00 us | 1.41 ms | 629.00 us | -31.00 us | 108.00 us | -59.00 us | 371.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.21% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 34 | 3.19 ms | ccl_bound | 989.00 us | 1.41 ms | 794.00 us | -191.00 us | 111.00 us | -57.00 us | 206.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.36% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 30 | 3.08 ms | ccl_bound | 987.00 us | 1.40 ms | 695.00 us | -84.00 us | 113.00 us | -50.00 us | 305.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.48% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 36 | 3.26 ms | ccl_bound | 1.08 ms | 1.39 ms | 779.00 us | -258.00 us | 16.00 us | -43.00 us | 221.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 80.23% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 27 | 3.43 ms | mixed | 997.00 us | 1.39 ms | 1.05 ms | -433.00 us | 103.00 us | -38.00 us | -46.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.73% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 112 | 3.12 ms | ccl_bound | 1.03 ms | 1.39 ms | 695.00 us | -116.00 us | 67.00 us | -36.00 us | 305.00 us | 5611 | 5 | 5 | 22176 | 3 | 70.93% | 69.49% | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 32 | 2.72 ms | on_target | 1.01 ms | 1.38 ms | 322.00 us | 284.00 us | 89.00 us | -32.00 us | 678.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.88% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 33 | 2.91 ms | on_target | 999.00 us | 1.37 ms | 537.00 us | 91.00 us | 101.00 us | -22.00 us | 463.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.83% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 169 | 3.40 ms | ccl_bound | 1.10 ms | 1.36 ms | 948.00 us | -405.00 us | 4.00 us | -10.00 us | 52.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.11% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 50 | 2.89 ms | on_target | 1.03 ms | 1.34 ms | 515.00 us | 109.00 us | 69.00 us | 5.00 us | 485.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 73.39% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.70 ms | roi_bound | 1.02 ms | 1.08 ms | 1.60 ms | -698.00 us | 81.00 us | 271.00 us | -600.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.31% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 199 | 3.33 ms | roi_bound | 1.05 ms | 1.04 ms | 1.23 ms | -326.00 us | 48.00 us | 306.00 us | -229.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.15% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 161 | 3.36 ms | roi_bound | 990.00 us | 1.14 ms | 1.23 ms | -360.00 us | 110.00 us | 208.00 us | -227.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 42.13% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 3.92 ms | mixed | 1.02 ms | 1.71 ms | 1.19 ms | -915.00 us | 82.00 us | -355.00 us | -191.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.37% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 3.42 ms | roi_bound | 994.00 us | 1.28 ms | 1.14 ms | -416.00 us | 106.00 us | 68.00 us | -138.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.11% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 3.34 ms | roi_bound | 1.00 ms | 1.21 ms | 1.13 ms | -339.00 us | 98.00 us | 139.00 us | -126.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.80% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 3.18 ms | roi_bound | 1.03 ms | 1.04 ms | 1.11 ms | -181.00 us | 70.00 us | 306.00 us | -106.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.54% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 49 | 3.41 ms | roi_bound | 997.00 us | 1.32 ms | 1.09 ms | -409.00 us | 103.00 us | 26.00 us | -86.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 82.59% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 117 | 3.30 ms | roi_bound | 1.03 ms | 1.20 ms | 1.07 ms | -301.00 us | 70.00 us | 149.00 us | -69.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.42% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 3.21 ms | roi_bound | 997.00 us | 1.16 ms | 1.05 ms | -212.00 us | 103.00 us | 188.00 us | -51.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 20.17% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.43 ms | mixed | 997.00 us | 1.39 ms | 1.05 ms | -433.00 us | 103.00 us | -38.00 us | -46.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.73% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 2.98 ms | on_target | 989.00 us | 1.00 ms | 990.00 us | 20.00 us | 111.00 us | 350.00 us | 10.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.27% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 124 | 3.30 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 957.00 us | -303.00 us | 94.00 us | 12.00 us | 43.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.12% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.40 ms | ccl_bound | 1.10 ms | 1.36 ms | 948.00 us | -405.00 us | 4.00 us | -10.00 us | 52.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.11% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 116 | 3.18 ms | aggregate_under_stage_targets | 1.02 ms | 1.22 ms | 943.00 us | -184.00 us | 84.00 us | 126.00 us | 57.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.09% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 3.15 ms | aggregate_under_stage_targets | 997.00 us | 1.21 ms | 943.00 us | -151.00 us | 103.00 us | 140.00 us | 57.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.71% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 157 | 3.33 ms | mask_bound | 1.24 ms | 1.14 ms | 941.00 us | -326.00 us | -141.00 us | 207.00 us | 59.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.19% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 130 | 3.00 ms | on_target | 999.00 us | 1.06 ms | 936.00 us | 3.00 us | 101.00 us | 288.00 us | 64.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 63.99% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 163 | 3.02 ms | aggregate_under_stage_targets | 997.00 us | 1.09 ms | 930.00 us | -18.00 us | 103.00 us | 259.00 us | 70.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 81.93% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 77 | 2.89 ms | on_target | 993.00 us | 977.00 us | 923.00 us | 106.00 us | 107.00 us | 373.00 us | 77.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 78.87% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.42 ms | roi_bound | 994.00 us | 1.28 ms | 1.14 ms | -416.00 us | 106.00 us | 68.00 us | -138.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.11% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.70 ms | roi_bound | 1.02 ms | 1.08 ms | 1.60 ms | -698.00 us | 81.00 us | 271.00 us | -600.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.31% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.30 ms | roi_bound | 1.03 ms | 1.20 ms | 1.07 ms | -301.00 us | 70.00 us | 149.00 us | -69.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.42% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.30 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 957.00 us | -303.00 us | 94.00 us | 12.00 us | 43.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.12% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 3.00 ms | on_target | 999.00 us | 1.06 ms | 936.00 us | 3.00 us | 101.00 us | 288.00 us | 64.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 63.99% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 3.19 ms | aggregate_under_stage_targets | 1.05 ms | 1.23 ms | 900.00 us | -185.00 us | 46.00 us | 119.00 us | 100.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 53.22% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.18 ms | aggregate_under_stage_targets | 1.02 ms | 1.22 ms | 943.00 us | -184.00 us | 84.00 us | 126.00 us | 57.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.09% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.36 ms | roi_bound | 990.00 us | 1.14 ms | 1.23 ms | -360.00 us | 110.00 us | 208.00 us | -227.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 42.13% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.80 ms | on_target | 1.00 ms | 1.01 ms | 785.00 us | 201.00 us | 99.00 us | 338.00 us | 215.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 62.67% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.33 ms | roi_bound | 1.05 ms | 1.04 ms | 1.23 ms | -326.00 us | 48.00 us | 306.00 us | -229.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.15% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.21 ms | roi_bound | 997.00 us | 1.16 ms | 1.05 ms | -212.00 us | 103.00 us | 188.00 us | -51.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 20.17% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.18 ms | roi_bound | 1.03 ms | 1.04 ms | 1.11 ms | -181.00 us | 70.00 us | 306.00 us | -106.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.54% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.33 ms | mask_bound | 1.24 ms | 1.14 ms | 941.00 us | -326.00 us | -141.00 us | 207.00 us | 59.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.19% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.34 ms | roi_bound | 1.00 ms | 1.21 ms | 1.13 ms | -339.00 us | 98.00 us | 139.00 us | -126.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.80% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.41 ms | roi_bound | 997.00 us | 1.32 ms | 1.09 ms | -409.00 us | 103.00 us | 26.00 us | -86.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 82.59% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.92 ms | mixed | 1.02 ms | 1.71 ms | 1.19 ms | -915.00 us | 82.00 us | -355.00 us | -191.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.37% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.92 ms | on_target | 998.00 us | 1.03 ms | 885.00 us | 85.00 us | 102.00 us | 319.00 us | 115.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 85.08% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.98 ms | on_target | 989.00 us | 1.00 ms | 990.00 us | 20.00 us | 111.00 us | 350.00 us | 10.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.27% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.76 ms | on_target | 1.00 ms | 1.02 ms | 734.00 us | 237.00 us | 96.00 us | 326.00 us | 266.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 52.72% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.40 ms | ccl_bound | 1.10 ms | 1.36 ms | 948.00 us | -405.00 us | 4.00 us | -10.00 us | 52.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.11% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.02 ms | 1.71 ms | 1.19 ms | -915.00 us | 82.00 us | -355.00 us | -191.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.37% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.94 ms | on_target | 1.01 ms | 1.51 ms | 416.00 us | 61.00 us | 87.00 us | -159.00 us | 584.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.82% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 994.00 us | 1.47 ms | 774.00 us | -235.00 us | 106.00 us | -116.00 us | 226.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.74% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.91 ms | on_target | 992.00 us | 1.43 ms | 490.00 us | 88.00 us | 108.00 us | -80.00 us | 510.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.83% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.25 ms | ccl_bound | 1.04 ms | 1.56 ms | 650.00 us | -252.00 us | 61.00 us | -212.00 us | 350.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.00% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.94 ms | on_target | 991.00 us | 1.43 ms | 523.00 us | 58.00 us | 109.00 us | -76.00 us | 477.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.30% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.40 ms | ccl_bound | 1.10 ms | 1.36 ms | 948.00 us | -405.00 us | 4.00 us | -10.00 us | 52.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.11% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.08 ms | ccl_bound | 987.00 us | 1.40 ms | 695.00 us | -84.00 us | 113.00 us | -50.00 us | 305.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.48% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 3.02 ms | ccl_bound | 1.00 ms | 1.44 ms | 575.00 us | -16.00 us | 100.00 us | -90.00 us | 425.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.56% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.30 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 957.00 us | -303.00 us | 94.00 us | 12.00 us | 43.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.12% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.12 ms | aggregate_under_stage_targets | 986.00 us | 1.31 ms | 823.00 us | -122.00 us | 114.00 us | 38.00 us | 177.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.46% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.72 ms | on_target | 1.01 ms | 1.38 ms | 322.00 us | 284.00 us | 89.00 us | -32.00 us | 678.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.88% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.89 ms | on_target | 992.00 us | 1.33 ms | 570.00 us | 108.00 us | 108.00 us | 21.00 us | 430.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.47% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 3.12 ms | ccl_bound | 1.04 ms | 1.43 ms | 649.00 us | -124.00 us | 55.00 us | -78.00 us | 351.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 52.08% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.43 ms | mixed | 997.00 us | 1.39 ms | 1.05 ms | -433.00 us | 103.00 us | -38.00 us | -46.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.73% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.26 ms | ccl_bound | 1.08 ms | 1.39 ms | 779.00 us | -258.00 us | 16.00 us | -43.00 us | 221.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 80.23% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.15 ms | aggregate_under_stage_targets | 1.01 ms | 1.30 ms | 833.00 us | -145.00 us | 88.00 us | 52.00 us | 167.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.38% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.90 ms | on_target | 988.00 us | 1.32 ms | 595.00 us | 95.00 us | 112.00 us | 29.00 us | 405.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.38% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.03 ms | ccl_bound | 992.00 us | 1.41 ms | 629.00 us | -31.00 us | 108.00 us | -59.00 us | 371.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.21% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.91 ms | on_target | 999.00 us | 1.37 ms | 537.00 us | 91.00 us | 101.00 us | -22.00 us | 463.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.83% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.02 ms | 1.71 ms | 1.19 ms | -915.00 us | 82.00 us | -355.00 us | -191.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.37% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.94 ms | on_target | 1.01 ms | 1.51 ms | 416.00 us | 61.00 us | 87.00 us | -159.00 us | 584.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.82% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 994.00 us | 1.47 ms | 774.00 us | -235.00 us | 106.00 us | -116.00 us | 226.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.74% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.25 ms | ccl_bound | 1.04 ms | 1.56 ms | 650.00 us | -252.00 us | 61.00 us | -212.00 us | 350.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.00% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.91 ms | on_target | 992.00 us | 1.43 ms | 490.00 us | 88.00 us | 108.00 us | -80.00 us | 510.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.83% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.94 ms | on_target | 991.00 us | 1.43 ms | 523.00 us | 58.00 us | 109.00 us | -76.00 us | 477.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.30% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.08 ms | ccl_bound | 987.00 us | 1.40 ms | 695.00 us | -84.00 us | 113.00 us | -50.00 us | 305.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.48% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.43 ms | mixed | 997.00 us | 1.39 ms | 1.05 ms | -433.00 us | 103.00 us | -38.00 us | -46.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.73% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.03 ms | ccl_bound | 992.00 us | 1.41 ms | 629.00 us | -31.00 us | 108.00 us | -59.00 us | 371.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.21% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.72 ms | on_target | 1.01 ms | 1.38 ms | 322.00 us | 284.00 us | 89.00 us | -32.00 us | 678.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.88% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.26 ms | ccl_bound | 1.08 ms | 1.39 ms | 779.00 us | -258.00 us | 16.00 us | -43.00 us | 221.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 80.23% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.19 ms | ccl_bound | 989.00 us | 1.41 ms | 794.00 us | -191.00 us | 111.00 us | -57.00 us | 206.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.36% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.91 ms | on_target | 999.00 us | 1.37 ms | 537.00 us | 91.00 us | 101.00 us | -22.00 us | 463.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.83% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 3.02 ms | ccl_bound | 1.00 ms | 1.44 ms | 575.00 us | -16.00 us | 100.00 us | -90.00 us | 425.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.56% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.30 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 957.00 us | -303.00 us | 94.00 us | 12.00 us | 43.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.12% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.40 ms | ccl_bound | 1.10 ms | 1.36 ms | 948.00 us | -405.00 us | 4.00 us | -10.00 us | 52.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.11% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.89 ms | on_target | 992.00 us | 1.33 ms | 570.00 us | 108.00 us | 108.00 us | 21.00 us | 430.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.47% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.89 ms | on_target | 1.03 ms | 1.34 ms | 515.00 us | 109.00 us | 69.00 us | 5.00 us | 485.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 73.39% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.90 ms | on_target | 988.00 us | 1.32 ms | 595.00 us | 95.00 us | 112.00 us | 29.00 us | 405.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.38% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.99 ms | on_target | 1.05 ms | 1.30 ms | 634.00 us | 14.00 us | 49.00 us | 51.00 us | 366.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 71.13% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

