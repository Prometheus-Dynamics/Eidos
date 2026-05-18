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
| estimated_total | 2.78 ms | 2.77 ms | 3.26 ms | 3.83 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.00 ms | 984.74 us | 1.09 ms | 1.46 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.14 ms | 1.12 ms | 1.40 ms | 1.67 ms |
| run_length_ccl_scan | 1.12 ms | 1.09 ms | 1.36 ms | 1.61 ms |
| run_length_ccl_finalize | 26.95 us | 26.20 us | 37.19 us | 57.96 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.95 us | 26.20 us | 37.19 us | 57.96 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 628.82 us | 613.96 us | 1.04 ms | 1.62 ms |
| roi_decode | 10.59 us | 9.63 us | 20.65 us | 30.43 us |
| roi_prefilter_candidate_decode_total | 639.92 us | 628.43 us | 1.07 ms | 1.63 ms |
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
| > 2.50 ms | 162 |
| > 3.00 ms | 37 |
| > 3.50 ms | 2 |
| > 4.00 ms | 0 |
| real max | 3.83 ms |
| diagnostic max without single slowest frame | 3.67 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 4 |
| ccl_bound | 6 |
| roi_bound | 8 |
| mixed | 4 |
| aggregate_under_stage_targets | 15 |
| total | 37 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 4 |
| ccl | 6 |
| roi | 8 |
| mask+ccl | 1 |
| mask+roi | 0 |
| ccl+roi | 3 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 15 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 37 |
| avg_zero_quad_area_share | 71.16% |
| avg_zero_quad_time_share | 66.92% |
| frames_zero_quad_area_ge_75pct | 19 |
| frames_zero_quad_time_ge_75pct | 16 |
| avg_zero_quad_rois | 7.19 |

- ROI tail class thresholds: `high_zero_quad` means zero-quad ROI time >= 75.00%; `large_area` means merged ROI area >= 40000 px.

| ROI Tail Class | Over-3ms Frames |
| --- | ---: |
| high_zero_quad | 13 |
| large_area | 2 |
| mixed_high_zero_quad_large_area | 3 |
| mixed_or_moderate | 19 |

| ROI Tail Class | mask_bound | ccl_bound | roi_bound | mixed | aggregate_under_stage_targets |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 0 | 5 | 1 | 4 | 3 |
| large_area | 0 | 0 | 1 | 0 | 1 |
| mixed_high_zero_quad_large_area | 0 | 0 | 2 | 0 | 1 |
| mixed_or_moderate | 4 | 1 | 4 | 0 | 10 |

| ROI Tail Class | Frames | Avg Total | Avg Mask | Avg CCL | Avg ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 13 | 3.21 ms | 1.00 ms | 1.35 ms | 858.00 us |
| large_area | 2 | 3.38 ms | 1.00 ms | 1.31 ms | 1.06 ms |
| mixed_high_zero_quad_large_area | 3 | 3.36 ms | 981.00 us | 1.17 ms | 1.21 ms |
| mixed_or_moderate | 19 | 3.15 ms | 1.08 ms | 1.21 ms | 856.00 us |

| ROI Tail Class | Frames | P95 Total | P95 Mask | P95 CCL | P95 ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 13 | 3.83 ms | 1.11 ms | 1.67 ms | 1.22 ms |
| large_area | 2 | 3.47 ms | 1.01 ms | 1.34 ms | 1.17 ms |
| mixed_high_zero_quad_large_area | 3 | 3.67 ms | 984.00 us | 1.22 ms | 1.62 ms |
| mixed_or_moderate | 19 | 3.35 ms | 1.46 ms | 1.40 ms | 1.22 ms |

| ROI Tail Class | Frames | Max Total | Total Frame | Max Mask | Mask Frame | Max CCL | CCL Frame | Max ROI | ROI Frame |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 13 | 3.83 ms | 38 | 1.11 ms | 31 | 1.67 ms | 38 | 1.22 ms | 199 |
| large_area | 2 | 3.47 ms | 121 | 1.01 ms | 121 | 1.34 ms | 124 | 1.17 ms | 121 |
| mixed_high_zero_quad_large_area | 3 | 3.67 ms | 3 | 984.00 us | 116 | 1.22 ms | 116 | 1.62 ms | 3 |
| mixed_or_moderate | 19 | 3.35 ms | 161 | 1.46 ms | 122 | 1.40 ms | 34 | 1.22 ms | 161 |

| ROI Tail Class | Diagnostic Implementation Implication |
| --- | --- |
| high_zero_quad | Prioritize no-candidate ROI scan/setup reduction; preserve all ROIs and contour outputs. |
| large_area | Prioritize broad ROI row-scan cost and area-proportional work; do not cap or shrink valid ROI coverage. |
| mixed_high_zero_quad_large_area | Prioritize reusable ROI scratch/setup plus row-scan reduction before run-list input experiments. |
| mixed_or_moderate | Treat as distributed pressure; look for common overhead and mask/CCL/ROI shaving rather than class-specific shortcuts. |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 4 | 7.25 | 16713.25 | 21944 | 0 | 4.25 | 51.65% | 52.12% | 71.35% | 0 | 0 |
| ccl_bound | 6 | 9.50 | 19336.67 | 22403 | 34 | 8.00 | 88.09% | 78.45% | 88.59% | 30 | 5 |
| roi_bound | 8 | 10.12 | 42185.75 | 57681 | 121 | 7.50 | 68.85% | 64.06% | 85.72% | 3 | 3 |
| mixed | 4 | 11.25 | 25639.25 | 30573 | 49 | 9.50 | 91.08% | 81.73% | 84.18% | 38 | 4 |
| aggregate_under_stage_targets | 15 | 10.27 | 29130.47 | 44015 | 124 | 6.87 | 65.50% | 63.82% | 84.27% | 116 | 4 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound max_area | mixed_or_moderate | 0 | 3.28 ms | 1.26 ms | 1.20 ms | 817.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 71.35% | 3389 |
| ccl_bound max_area | mixed_or_moderate | 34 | 3.19 ms | 992.00 us | 1.40 ms | 799.00 us | 21715 | 28.39% | 69.18% | 2.42% | 8 | 22403 | 8 | 22403 | 4980 | 6 | 73.21% | 64.83% | 5598 |
| ccl_bound max_zero_quad_time | high_zero_quad | 30 | 3.13 ms | 1.00 ms | 1.40 ms | 728.00 us | 22296 | 30.74% | 66.91% | 2.34% | 8 | 17452 | 8 | 17452 | 3420 | 8 | 100.00% | 88.59% | 6244 |
| roi_bound max_area | large_area | 121 | 3.47 ms | 1.01 ms | 1.29 ms | 1.17 ms | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 6 | 88.21% | 73.33% | 5549 |
| roi_bound max_zero_quad_time | mixed_high_zero_quad_large_area | 3 | 3.67 ms | 975.00 us | 1.08 ms | 1.62 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.72% | 2748 |
| mixed max_area | high_zero_quad | 49 | 3.46 ms | 1.02 ms | 1.36 ms | 1.07 ms | 20388 | 28.40% | 69.14% | 2.44% | 11 | 30573 | 11 | 30573 | 5056 | 9 | 91.53% | 82.01% | 5247 |
| mixed max_zero_quad_time | high_zero_quad | 38 | 3.83 ms | 980.00 us | 1.67 ms | 1.18 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.18% | 7905 |
| aggregate_under_stage_targets max_area | large_area | 124 | 3.29 ms | 997.00 us | 1.34 ms | 954.00 us | 20882 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 2 | 11.90% | 18.86% | 6118 |
| aggregate_under_stage_targets max_zero_quad_time | mixed_high_zero_quad_large_area | 116 | 3.15 ms | 984.00 us | 1.22 ms | 941.00 us | 18987 | 29.55% | 67.74% | 2.70% | 6 | 40701 | 6 | 40701 | 28270 | 6 | 100.00% | 84.27% | 5045 |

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
| total | 38 | 3.83 ms | 980.00 us | 1.67 ms | 1.18 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.18% | 7905 |
| ccl | 38 | 3.83 ms | 980.00 us | 1.67 ms | 1.18 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.18% | 7905 |
| roi | 3 | 3.67 ms | 975.00 us | 1.08 ms | 1.62 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.72% | 2748 |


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
| 3 | 3.67 ms | 1.08 ms | 1.62 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.67 ms | 975.00 us | 1.08 ms | 1.62 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.72% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.35 ms | 983.00 us | 1.14 ms | 1.22 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 41.67% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.23 ms | 983.00 us | 1.03 ms | 1.22 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 75.22% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.18 ms | 983.00 us | 1.07 ms | 1.13 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 67.14% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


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
| 1 | 390.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.10% | 31.60% |
| 2 | 341.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.07% | 25.59% |
| 3 | 131.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 8.09% | 7.12% |
| 4 | 89.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.50% | 5.47% |
| 5 | 86.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.31% | 5.21% |
| 6 | 66.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.07% | 4.01% |
| 7 | 61.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.77% | 4.05% |
| 8 | 60.00 us | 1974 | 415 | 21.02% | 92 | 372 | 2 | 40 | 0 | 3.70% | 3.81% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 72.16 ms | 81.63% | 367 | 16.23 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 88.39 ms | 65.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.00 ms | 63.04% | 72 | 5.86 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 15.87 ms | 118.00 us | 20 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.35 ms | 71.16% | 2 | 954.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.31 ms | 413.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 486.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 448.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.53% | 1.10% |
| 3 | 425.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 1.60% |
| 4 | 390.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.06% |
| 5 | 360.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.49% |
| 6 | 341.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 2.89% |
| 7 | 341.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.30% |
| 8 | 303.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.35% | 3.66% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.67 ms | 1.62 ms | 1.39 ms | 85.72% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 3.83 ms | 1.18 ms | 990.00 us | 84.18% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 3.23 ms | 1.22 ms | 914.00 us | 75.22% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 3.46 ms | 1.07 ms | 880.00 us | 82.01% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 121 | 3.47 ms | 1.17 ms | 861.00 us | 73.33% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 6 | 20 | 3.34 ms | 1.15 ms | 847.00 us | 73.97% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 7 | 27 | 3.40 ms | 1.03 ms | 838.00 us | 81.67% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 8 | 117 | 3.26 ms | 1.07 ms | 818.00 us | 76.44% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 116 | 3.15 ms | 941.00 us | 793.00 us | 84.27% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 163 | 3.03 ms | 937.00 us | 768.00 us | 81.96% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 11 | 13 | 3.18 ms | 1.13 ms | 756.00 us | 67.14% | 27412 | 77.38% | 7 | 9 | 35425 | 2 |
| 12 | 150 | 2.95 ms | 975.00 us | 749.00 us | 76.82% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.39 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 990.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 914.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 880.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 121 | 861.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 6 | 20 | 847.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 7 | 27 | 838.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 8 | 117 | 818.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.69 ms | 215.00 us | 84.00 us | 492.00 us |
| 4-7 | 125 | 672 | 1751330 | 53.84 ms | 430.00 us | 80.00 us | 861.00 us |
| 8-11 | 29 | 259 | 639834 | 20.15 ms | 694.00 us | 77.00 us | 1.39 ms |
| 12+ | 1 | 12 | 26041 | 838.00 us | 838.00 us | 69.00 us | 838.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 39.80 us | 36.00 us | 68.00 us | 242.00 us | 42.11 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 39.45 us | 35.00 us | 68.00 us | 241.00 us | 41.74 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 33.52 us | 31.00 us | 55.00 us | 229.00 us | 35.47 ms |
| quad_filter | 2.94 us | 3.00 us | 5.00 us | 18.00 us | 3.12 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2873 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 3.29 ms | 291.00 us | 997.00 us | 1.34 ms | 954.00 us | 103.00 us | 11.00 us | 46.00 us | 20882 | 8 | 44015 |
| 169 | 3.23 ms | 234.00 us | 973.00 us | 1.33 ms | 926.00 us | 127.00 us | 16.00 us | 74.00 us | 20835 | 12 | 29067 |
| 116 | 3.15 ms | 149.00 us | 984.00 us | 1.22 ms | 941.00 us | 116.00 us | 127.00 us | 59.00 us | 18987 | 6 | 40701 |
| 157 | 3.14 ms | 143.00 us | 1.08 ms | 1.12 ms | 945.00 us | 20.00 us | 233.00 us | 55.00 us | 16723 | 12 | 34474 |
| 153 | 3.13 ms | 134.00 us | 967.00 us | 1.22 ms | 945.00 us | 133.00 us | 130.00 us | 55.00 us | 18634 | 11 | 28666 |
| 45 | 3.12 ms | 115.00 us | 998.00 us | 1.25 ms | 866.00 us | 102.00 us | 99.00 us | 134.00 us | 19890 | 11 | 24303 |
| 173 | 3.11 ms | 113.00 us | 999.00 us | 1.22 ms | 893.00 us | 101.00 us | 131.00 us | 107.00 us | 17435 | 12 | 27959 |
| 171 | 3.10 ms | 100.00 us | 1.02 ms | 1.26 ms | 820.00 us | 83.00 us | 88.00 us | 180.00 us | 19474 | 9 | 23900 |
| 168 | 3.09 ms | 93.00 us | 974.00 us | 1.30 ms | 820.00 us | 126.00 us | 52.00 us | 180.00 us | 20310 | 10 | 25278 |
| 158 | 3.09 ms | 88.00 us | 1.01 ms | 1.20 ms | 876.00 us | 85.00 us | 154.00 us | 124.00 us | 17008 | 11 | 24990 |
| 155 | 3.05 ms | 51.00 us | 978.00 us | 1.22 ms | 855.00 us | 122.00 us | 133.00 us | 145.00 us | 18632 | 10 | 27279 |
| 163 | 3.03 ms | 32.00 us | 1.00 ms | 1.09 ms | 937.00 us | 99.00 us | 257.00 us | 63.00 us | 16354 | 10 | 28709 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 9 | 200.59 | 830 |
| mask_excess_over_stage_target_us | 0 | 30.68 | 362 |
| ccl_excess_over_stage_target_us | 0 | 24.81 | 323 |
| roi_excess_over_stage_target_us | 0 | 50.92 | 618 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 12 |
| ccl | 13 |
| roi | 12 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 980.00 us | 1.67 ms | 1.18 ms | -830.00 us | 120.00 us | -323.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.18% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.67 ms | roi_bound | 975.00 us | 1.08 ms | 1.62 ms | -675.00 us | 125.00 us | 270.00 us | -618.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.72% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 121 | 3.47 ms | roi_bound | 1.01 ms | 1.29 ms | 1.17 ms | -473.00 us | 92.00 us | 60.00 us | -174.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.33% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 3.46 ms | mixed | 1.02 ms | 1.36 ms | 1.07 ms | -457.00 us | 78.00 us | -11.00 us | -73.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 82.01% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 3.40 ms | mixed | 977.00 us | 1.39 ms | 1.03 ms | -398.00 us | 123.00 us | -44.00 us | -26.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.67% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 161 | 3.35 ms | roi_bound | 983.00 us | 1.14 ms | 1.22 ms | -347.00 us | 117.00 us | 206.00 us | -219.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.67% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 3.34 ms | roi_bound | 981.00 us | 1.21 ms | 1.15 ms | -342.00 us | 119.00 us | 136.00 us | -145.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.97% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 997.00 us | 1.34 ms | 954.00 us | -291.00 us | 103.00 us | 11.00 us | 46.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.86% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 0 | 3.28 ms | mask_bound | 1.26 ms | 1.20 ms | 817.00 us | -277.00 us | -164.00 us | 155.00 us | 183.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 71.35% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 117 | 3.26 ms | roi_bound | 984.00 us | 1.21 ms | 1.07 ms | -260.00 us | 116.00 us | 145.00 us | -70.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.44% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 169 | 3.23 ms | aggregate_under_stage_targets | 973.00 us | 1.33 ms | 926.00 us | -234.00 us | 127.00 us | 16.00 us | 74.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.69% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 28 | 3.23 ms | ccl_bound | 986.00 us | 1.49 ms | 754.00 us | -232.00 us | 114.00 us | -141.00 us | 246.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.63% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 199 | 3.23 ms | roi_bound | 983.00 us | 1.03 ms | 1.22 ms | -231.00 us | 117.00 us | 318.00 us | -215.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 75.22% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.22 ms | roi_bound | 1.01 ms | 1.16 ms | 1.04 ms | -216.00 us | 89.00 us | 188.00 us | -42.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.00% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 34 | 3.19 ms | ccl_bound | 992.00 us | 1.40 ms | 799.00 us | -188.00 us | 108.00 us | -46.00 us | 201.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.83% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 122 | 3.19 ms | mask_bound | 1.46 ms | 1.31 ms | 415.00 us | -187.00 us | -362.00 us | 40.00 us | 585.00 us | 5562 | 6 | 6 | 15110 | 2 | 29.66% | 34.69% | 4 | 1 | 19895 | 6059 | 13343 | 493 | 19077 | 14381 | 14381 | 0 | 0 | 545 | 497 |
| 13 | 3.18 ms | roi_bound | 983.00 us | 1.07 ms | 1.13 ms | -177.00 us | 117.00 us | 283.00 us | -126.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 67.14% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 36 | 3.15 ms | ccl_bound | 989.00 us | 1.40 ms | 765.00 us | -155.00 us | 111.00 us | -50.00 us | 235.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.83% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 116 | 3.15 ms | aggregate_under_stage_targets | 984.00 us | 1.22 ms | 941.00 us | -149.00 us | 116.00 us | 127.00 us | 59.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.27% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 157 | 3.14 ms | aggregate_under_stage_targets | 1.08 ms | 1.12 ms | 945.00 us | -143.00 us | 20.00 us | 233.00 us | 55.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.25% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 122 | 3.19 ms | mask_bound | 1.46 ms | 1.31 ms | 415.00 us | -187.00 us | -362.00 us | 40.00 us | 585.00 us | 5562 | 6 | 6 | 15110 | 2 | 29.66% | 34.69% | 4 | 1 | 19895 | 6059 | 13343 | 493 | 19077 | 14381 | 14381 | 0 | 0 | 545 | 497 |
| 67 | 3.03 ms | mask_bound | 1.42 ms | 1.25 ms | 358.00 us | -31.00 us | -323.00 us | 101.00 us | 642.00 us | 5309 | 6 | 6 | 11115 | 3 | 47.60% | 48.88% | 3 | 1 | 18534 | 5748 | 12352 | 434 | 17720 | 13267 | 13267 | 0 | 0 | 481 | 439 |
| 175 | 3.05 ms | mask_bound | 1.38 ms | 1.11 ms | 560.00 us | -53.00 us | -278.00 us | 235.00 us | 440.00 us | 3682 | 8 | 8 | 18684 | 5 | 47.97% | 53.57% | 3 | 1 | 16171 | 4265 | 11367 | 539 | 15332 | 12571 | 12571 | 0 | 0 | 665 | 583 |
| 0 | 3.28 ms | mask_bound | 1.26 ms | 1.20 ms | 817.00 us | -277.00 us | -164.00 us | 155.00 us | 183.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 71.35% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 194 | 2.72 ms | on_target | 1.21 ms | 1.10 ms | 415.00 us | 280.00 us | -108.00 us | 253.00 us | 585.00 us | 3853 | 5 | 5 | 15395 | 3 | 38.07% | 53.01% | 2 | 2 | 16914 | 4426 | 11932 | 556 | 16090 | 13145 | 13145 | 0 | 0 | 657 | 573 |
| 86 | 2.85 ms | on_target | 1.18 ms | 961.00 us | 702.00 us | 153.00 us | -83.00 us | 389.00 us | 298.00 us | 3141 | 10 | 10 | 21648 | 7 | 70.30% | 70.37% | 3 | 1 | 13689 | 3643 | 9592 | 454 | 12888 | 10598 | 10598 | 0 | 0 | 552 | 502 |
| 196 | 2.62 ms | on_target | 1.15 ms | 1.14 ms | 331.00 us | 384.00 us | -49.00 us | 215.00 us | 669.00 us | 4200 | 4 | 4 | 13609 | 2 | 27.42% | 38.06% | 2 | 2 | 17430 | 4748 | 12139 | 543 | 16596 | 13328 | 13328 | 0 | 0 | 646 | 548 |
| 31 | 3.08 ms | mixed | 1.11 ms | 1.44 ms | 535.00 us | -85.00 us | -8.00 us | -92.00 us | 465.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 79.06% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 84 | 2.45 ms | on_target | 1.10 ms | 939.00 us | 415.00 us | 546.00 us | 0 ns | 411.00 us | 585.00 us | 3447 | 6 | 6 | 12975 | 4 | 62.23% | 66.02% | 2 | 2 | 13697 | 3891 | 9384 | 422 | 12895 | 10305 | 10305 | 0 | 0 | 499 | 444 |
| 103 | 2.74 ms | on_target | 1.09 ms | 992.00 us | 650.00 us | 264.00 us | 7.00 us | 358.00 us | 350.00 us | 3525 | 8 | 8 | 21622 | 5 | 57.77% | 61.69% | 3 | 2 | 14604 | 3918 | 10300 | 386 | 13771 | 11119 | 11119 | 0 | 0 | 433 | 393 |
| 14 | 2.99 ms | on_target | 1.08 ms | 1.07 ms | 832.00 us | 12.00 us | 15.00 us | 279.00 us | 168.00 us | 2919 | 9 | 9 | 26186 | 8 | 77.14% | 75.24% | 1 | 0 | 16538 | 3396 | 12706 | 436 | 15723 | 13676 | 13676 | 0 | 0 | 534 | 477 |
| 192 | 2.50 ms | on_target | 1.08 ms | 1.06 ms | 363.00 us | 495.00 us | 17.00 us | 292.00 us | 637.00 us | 3474 | 5 | 5 | 14664 | 3 | 36.86% | 47.93% | 2 | 2 | 16089 | 4005 | 11578 | 506 | 15249 | 12692 | 12692 | 0 | 0 | 608 | 531 |
| 157 | 3.14 ms | aggregate_under_stage_targets | 1.08 ms | 1.12 ms | 945.00 us | -143.00 us | 20.00 us | 233.00 us | 55.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.25% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 65 | 2.66 ms | on_target | 1.08 ms | 1.21 ms | 374.00 us | 340.00 us | 23.00 us | 142.00 us | 626.00 us | 4632 | 6 | 6 | 10841 | 3 | 48.12% | 52.94% | 3 | 0 | 17702 | 5091 | 12146 | 465 | 16891 | 13121 | 13121 | 0 | 0 | 510 | 459 |
| 174 | 2.83 ms | on_target | 1.07 ms | 1.10 ms | 653.00 us | 173.00 us | 30.00 us | 246.00 us | 347.00 us | 4031 | 8 | 8 | 21631 | 4 | 44.23% | 47.93% | 4 | 2 | 16217 | 4545 | 11170 | 502 | 15401 | 12261 | 12261 | 0 | 0 | 589 | 514 |
| 105 | 2.86 ms | on_target | 1.07 ms | 1.06 ms | 729.00 us | 138.00 us | 33.00 us | 285.00 us | 271.00 us | 4147 | 9 | 9 | 23315 | 6 | 59.53% | 61.17% | 3 | 1 | 15906 | 4658 | 10790 | 458 | 15081 | 11793 | 11793 | 0 | 0 | 545 | 511 |
| 198 | 2.88 ms | on_target | 1.06 ms | 1.08 ms | 743.00 us | 120.00 us | 40.00 us | 274.00 us | 257.00 us | 3541 | 7 | 7 | 24811 | 5 | 58.78% | 66.75% | 2 | 2 | 16095 | 4085 | 11481 | 529 | 15259 | 12639 | 12639 | 0 | 0 | 629 | 544 |
| 48 | 2.97 ms | on_target | 1.06 ms | 1.28 ms | 632.00 us | 26.00 us | 44.00 us | 65.00 us | 368.00 us | 5097 | 8 | 8 | 18476 | 6 | 86.20% | 77.53% | 2 | 1 | 20139 | 5620 | 14033 | 486 | 19331 | 15093 | 15093 | 0 | 0 | 574 | 523 |
| 32 | 2.94 ms | on_target | 1.05 ms | 1.47 ms | 417.00 us | 56.00 us | 45.00 us | -121.00 us | 583.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 77.93% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 85 | 2.28 ms | on_target | 1.04 ms | 938.00 us | 302.00 us | 718.00 us | 59.00 us | 412.00 us | 698.00 us | 3379 | 4 | 4 | 9494 | 2 | 47.33% | 57.61% | 2 | 2 | 13842 | 3897 | 9493 | 452 | 13032 | 10497 | 10497 | 0 | 0 | 552 | 518 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 980.00 us | 1.67 ms | 1.18 ms | -830.00 us | 120.00 us | -323.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.18% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.92 ms | on_target | 1.00 ms | 1.50 ms | 413.00 us | 85.00 us | 100.00 us | -151.00 us | 587.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.82% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 986.00 us | 1.49 ms | 754.00 us | -232.00 us | 114.00 us | -141.00 us | 246.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.63% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 32 | 2.94 ms | on_target | 1.05 ms | 1.47 ms | 417.00 us | 56.00 us | 45.00 us | -121.00 us | 583.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 77.93% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 37 | 3.06 ms | ccl_bound | 979.00 us | 1.46 ms | 625.00 us | -63.00 us | 121.00 us | -109.00 us | 375.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.48% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 3.08 ms | mixed | 1.11 ms | 1.44 ms | 535.00 us | -85.00 us | -8.00 us | -92.00 us | 465.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 79.06% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 2.89 ms | on_target | 984.00 us | 1.43 ms | 476.00 us | 109.00 us | 116.00 us | -79.00 us | 524.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.09% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 30 | 3.13 ms | ccl_bound | 1.00 ms | 1.40 ms | 728.00 us | -135.00 us | 96.00 us | -52.00 us | 272.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.59% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 35 | 3.03 ms | ccl_bound | 996.00 us | 1.40 ms | 628.00 us | -26.00 us | 104.00 us | -50.00 us | 372.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.34% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 36 | 3.15 ms | ccl_bound | 989.00 us | 1.40 ms | 765.00 us | -155.00 us | 111.00 us | -50.00 us | 235.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.83% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.19 ms | ccl_bound | 992.00 us | 1.40 ms | 799.00 us | -188.00 us | 108.00 us | -46.00 us | 201.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.83% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 27 | 3.40 ms | mixed | 977.00 us | 1.39 ms | 1.03 ms | -398.00 us | 123.00 us | -44.00 us | -26.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.67% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 33 | 2.94 ms | on_target | 991.00 us | 1.39 ms | 553.00 us | 64.00 us | 109.00 us | -42.00 us | 447.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.17% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.94 ms | on_target | 975.00 us | 1.38 ms | 584.00 us | 62.00 us | 125.00 us | -28.00 us | 416.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 71.23% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 123 | 2.95 ms | on_target | 998.00 us | 1.37 ms | 580.00 us | 52.00 us | 102.00 us | -18.00 us | 420.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.13% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 49 | 3.46 ms | mixed | 1.02 ms | 1.36 ms | 1.07 ms | -457.00 us | 78.00 us | -11.00 us | -73.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 82.01% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 120 | 2.97 ms | on_target | 975.00 us | 1.35 ms | 636.00 us | 33.00 us | 125.00 us | -4.00 us | 364.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.32% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 997.00 us | 1.34 ms | 954.00 us | -291.00 us | 103.00 us | 11.00 us | 46.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.86% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.23 ms | aggregate_under_stage_targets | 973.00 us | 1.33 ms | 926.00 us | -234.00 us | 127.00 us | 16.00 us | 74.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.69% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 140 | 2.76 ms | on_target | 1.01 ms | 1.33 ms | 418.00 us | 239.00 us | 90.00 us | 18.00 us | 582.00 us | 5605 | 4 | 4 | 11681 | 3 | 60.00% | 62.91% | 1 | 1 | 18954 | 6177 | 12229 | 548 | 18182 | 13405 | 13405 | 0 | 0 | 628 | 572 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.67 ms | roi_bound | 975.00 us | 1.08 ms | 1.62 ms | -675.00 us | 125.00 us | 270.00 us | -618.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.72% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.35 ms | roi_bound | 983.00 us | 1.14 ms | 1.22 ms | -347.00 us | 117.00 us | 206.00 us | -219.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.67% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.23 ms | roi_bound | 983.00 us | 1.03 ms | 1.22 ms | -231.00 us | 117.00 us | 318.00 us | -215.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 75.22% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.83 ms | mixed | 980.00 us | 1.67 ms | 1.18 ms | -830.00 us | 120.00 us | -323.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.18% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 3.47 ms | roi_bound | 1.01 ms | 1.29 ms | 1.17 ms | -473.00 us | 92.00 us | 60.00 us | -174.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.33% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 3.34 ms | roi_bound | 981.00 us | 1.21 ms | 1.15 ms | -342.00 us | 119.00 us | 136.00 us | -145.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.97% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 3.18 ms | roi_bound | 983.00 us | 1.07 ms | 1.13 ms | -177.00 us | 117.00 us | 283.00 us | -126.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 67.14% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 49 | 3.46 ms | mixed | 1.02 ms | 1.36 ms | 1.07 ms | -457.00 us | 78.00 us | -11.00 us | -73.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 82.01% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 117 | 3.26 ms | roi_bound | 984.00 us | 1.21 ms | 1.07 ms | -260.00 us | 116.00 us | 145.00 us | -70.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.44% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 3.22 ms | roi_bound | 1.01 ms | 1.16 ms | 1.04 ms | -216.00 us | 89.00 us | 188.00 us | -42.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.00% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.40 ms | mixed | 977.00 us | 1.39 ms | 1.03 ms | -398.00 us | 123.00 us | -44.00 us | -26.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.67% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 2.95 ms | on_target | 974.00 us | 999.00 us | 975.00 us | 51.00 us | 126.00 us | 351.00 us | 25.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.82% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 997.00 us | 1.34 ms | 954.00 us | -291.00 us | 103.00 us | 11.00 us | 46.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.86% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 153 | 3.13 ms | aggregate_under_stage_targets | 967.00 us | 1.22 ms | 945.00 us | -134.00 us | 133.00 us | 130.00 us | 55.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.78% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 157 | 3.14 ms | aggregate_under_stage_targets | 1.08 ms | 1.12 ms | 945.00 us | -143.00 us | 20.00 us | 233.00 us | 55.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.25% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 116 | 3.15 ms | aggregate_under_stage_targets | 984.00 us | 1.22 ms | 941.00 us | -149.00 us | 116.00 us | 127.00 us | 59.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.27% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 163 | 3.03 ms | aggregate_under_stage_targets | 1.00 ms | 1.09 ms | 937.00 us | -32.00 us | 99.00 us | 257.00 us | 63.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 81.96% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 169 | 3.23 ms | aggregate_under_stage_targets | 973.00 us | 1.33 ms | 926.00 us | -234.00 us | 127.00 us | 16.00 us | 74.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.69% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 130 | 2.97 ms | on_target | 987.00 us | 1.06 ms | 924.00 us | 26.00 us | 113.00 us | 289.00 us | 76.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 65.25% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 77 | 2.86 ms | on_target | 966.00 us | 986.00 us | 912.00 us | 136.00 us | 134.00 us | 364.00 us | 88.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 78.61% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.47 ms | roi_bound | 1.01 ms | 1.29 ms | 1.17 ms | -473.00 us | 92.00 us | 60.00 us | -174.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.33% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.67 ms | roi_bound | 975.00 us | 1.08 ms | 1.62 ms | -675.00 us | 125.00 us | 270.00 us | -618.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.72% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.26 ms | roi_bound | 984.00 us | 1.21 ms | 1.07 ms | -260.00 us | 116.00 us | 145.00 us | -70.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.44% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 997.00 us | 1.34 ms | 954.00 us | -291.00 us | 103.00 us | 11.00 us | 46.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.86% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.97 ms | on_target | 987.00 us | 1.06 ms | 924.00 us | 26.00 us | 113.00 us | 289.00 us | 76.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 65.25% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.96 ms | on_target | 984.00 us | 1.14 ms | 833.00 us | 43.00 us | 116.00 us | 211.00 us | 167.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 57.38% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.15 ms | aggregate_under_stage_targets | 984.00 us | 1.22 ms | 941.00 us | -149.00 us | 116.00 us | 127.00 us | 59.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.27% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.35 ms | roi_bound | 983.00 us | 1.14 ms | 1.22 ms | -347.00 us | 117.00 us | 206.00 us | -219.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.67% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.78 ms | on_target | 981.00 us | 1.01 ms | 785.00 us | 224.00 us | 119.00 us | 341.00 us | 215.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 62.67% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.23 ms | roi_bound | 983.00 us | 1.03 ms | 1.22 ms | -231.00 us | 117.00 us | 318.00 us | -215.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 75.22% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.22 ms | roi_bound | 1.01 ms | 1.16 ms | 1.04 ms | -216.00 us | 89.00 us | 188.00 us | -42.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.00% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.18 ms | roi_bound | 983.00 us | 1.07 ms | 1.13 ms | -177.00 us | 117.00 us | 283.00 us | -126.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 67.14% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.14 ms | aggregate_under_stage_targets | 1.08 ms | 1.12 ms | 945.00 us | -143.00 us | 20.00 us | 233.00 us | 55.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.25% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.34 ms | roi_bound | 981.00 us | 1.21 ms | 1.15 ms | -342.00 us | 119.00 us | 136.00 us | -145.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.97% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.46 ms | mixed | 1.02 ms | 1.36 ms | 1.07 ms | -457.00 us | 78.00 us | -11.00 us | -73.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 82.01% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.83 ms | mixed | 980.00 us | 1.67 ms | 1.18 ms | -830.00 us | 120.00 us | -323.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.18% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.89 ms | on_target | 972.00 us | 1.04 ms | 868.00 us | 114.00 us | 128.00 us | 305.00 us | 132.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 85.94% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.95 ms | on_target | 974.00 us | 999.00 us | 975.00 us | 51.00 us | 126.00 us | 351.00 us | 25.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.82% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.81 ms | on_target | 999.00 us | 1.04 ms | 769.00 us | 195.00 us | 101.00 us | 314.00 us | 231.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 50.97% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.23 ms | aggregate_under_stage_targets | 973.00 us | 1.33 ms | 926.00 us | -234.00 us | 127.00 us | 16.00 us | 74.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.69% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 980.00 us | 1.67 ms | 1.18 ms | -830.00 us | 120.00 us | -323.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.18% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.92 ms | on_target | 1.00 ms | 1.50 ms | 413.00 us | 85.00 us | 100.00 us | -151.00 us | 587.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.82% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 986.00 us | 1.49 ms | 754.00 us | -232.00 us | 114.00 us | -141.00 us | 246.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.63% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.89 ms | on_target | 984.00 us | 1.43 ms | 476.00 us | 109.00 us | 116.00 us | -79.00 us | 524.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.09% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.06 ms | ccl_bound | 979.00 us | 1.46 ms | 625.00 us | -63.00 us | 121.00 us | -109.00 us | 375.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.48% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 3.08 ms | mixed | 1.11 ms | 1.44 ms | 535.00 us | -85.00 us | -8.00 us | -92.00 us | 465.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 79.06% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.23 ms | aggregate_under_stage_targets | 973.00 us | 1.33 ms | 926.00 us | -234.00 us | 127.00 us | 16.00 us | 74.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.69% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.13 ms | ccl_bound | 1.00 ms | 1.40 ms | 728.00 us | -135.00 us | 96.00 us | -52.00 us | 272.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.59% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.94 ms | on_target | 975.00 us | 1.38 ms | 584.00 us | 62.00 us | 125.00 us | -28.00 us | 416.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 71.23% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 997.00 us | 1.34 ms | 954.00 us | -291.00 us | 103.00 us | 11.00 us | 46.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.86% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.09 ms | aggregate_under_stage_targets | 974.00 us | 1.30 ms | 820.00 us | -93.00 us | 126.00 us | 52.00 us | 180.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.34% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.94 ms | on_target | 1.05 ms | 1.47 ms | 417.00 us | 56.00 us | 45.00 us | -121.00 us | 583.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 77.93% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.95 ms | on_target | 998.00 us | 1.37 ms | 580.00 us | 52.00 us | 102.00 us | -18.00 us | 420.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.13% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.87 ms | on_target | 976.00 us | 1.28 ms | 613.00 us | 126.00 us | 124.00 us | 66.00 us | 387.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 55.13% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.40 ms | mixed | 977.00 us | 1.39 ms | 1.03 ms | -398.00 us | 123.00 us | -44.00 us | -26.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.67% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.15 ms | ccl_bound | 989.00 us | 1.40 ms | 765.00 us | -155.00 us | 111.00 us | -50.00 us | 235.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.83% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.10 ms | aggregate_under_stage_targets | 1.02 ms | 1.26 ms | 820.00 us | -100.00 us | 83.00 us | 88.00 us | 180.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 70.00% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.97 ms | on_target | 975.00 us | 1.35 ms | 636.00 us | 33.00 us | 125.00 us | -4.00 us | 364.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.32% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.03 ms | ccl_bound | 996.00 us | 1.40 ms | 628.00 us | -26.00 us | 104.00 us | -50.00 us | 372.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.34% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.94 ms | on_target | 991.00 us | 1.39 ms | 553.00 us | 64.00 us | 109.00 us | -42.00 us | 447.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.17% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 980.00 us | 1.67 ms | 1.18 ms | -830.00 us | 120.00 us | -323.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.18% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.92 ms | on_target | 1.00 ms | 1.50 ms | 413.00 us | 85.00 us | 100.00 us | -151.00 us | 587.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.82% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 986.00 us | 1.49 ms | 754.00 us | -232.00 us | 114.00 us | -141.00 us | 246.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.63% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.06 ms | ccl_bound | 979.00 us | 1.46 ms | 625.00 us | -63.00 us | 121.00 us | -109.00 us | 375.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.48% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.89 ms | on_target | 984.00 us | 1.43 ms | 476.00 us | 109.00 us | 116.00 us | -79.00 us | 524.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.09% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 3.08 ms | mixed | 1.11 ms | 1.44 ms | 535.00 us | -85.00 us | -8.00 us | -92.00 us | 465.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 79.06% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.13 ms | ccl_bound | 1.00 ms | 1.40 ms | 728.00 us | -135.00 us | 96.00 us | -52.00 us | 272.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.59% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.40 ms | mixed | 977.00 us | 1.39 ms | 1.03 ms | -398.00 us | 123.00 us | -44.00 us | -26.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.67% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.03 ms | ccl_bound | 996.00 us | 1.40 ms | 628.00 us | -26.00 us | 104.00 us | -50.00 us | 372.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.34% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.94 ms | on_target | 1.05 ms | 1.47 ms | 417.00 us | 56.00 us | 45.00 us | -121.00 us | 583.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 77.93% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.15 ms | ccl_bound | 989.00 us | 1.40 ms | 765.00 us | -155.00 us | 111.00 us | -50.00 us | 235.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.83% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.19 ms | ccl_bound | 992.00 us | 1.40 ms | 799.00 us | -188.00 us | 108.00 us | -46.00 us | 201.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.83% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.94 ms | on_target | 991.00 us | 1.39 ms | 553.00 us | 64.00 us | 109.00 us | -42.00 us | 447.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.17% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.94 ms | on_target | 975.00 us | 1.38 ms | 584.00 us | 62.00 us | 125.00 us | -28.00 us | 416.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 71.23% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 997.00 us | 1.34 ms | 954.00 us | -291.00 us | 103.00 us | 11.00 us | 46.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.86% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.23 ms | aggregate_under_stage_targets | 973.00 us | 1.33 ms | 926.00 us | -234.00 us | 127.00 us | 16.00 us | 74.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.69% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.95 ms | on_target | 998.00 us | 1.37 ms | 580.00 us | 52.00 us | 102.00 us | -18.00 us | 420.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.13% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.80 ms | on_target | 983.00 us | 1.31 ms | 507.00 us | 197.00 us | 117.00 us | 38.00 us | 493.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 73.57% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.97 ms | on_target | 975.00 us | 1.35 ms | 636.00 us | 33.00 us | 125.00 us | -4.00 us | 364.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.32% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.88 ms | on_target | 975.00 us | 1.31 ms | 599.00 us | 117.00 us | 125.00 us | 42.00 us | 401.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 70.78% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

