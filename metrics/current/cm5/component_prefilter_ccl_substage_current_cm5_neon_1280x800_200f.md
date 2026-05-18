# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- size: 1280x800
- frames: 200
- prefilter: roi_ccl=run_length, mask_mode=box_local_high_pass, roi_contour_algorithm=suzuki_external, roi_report_mode=fast_no_report, roi_timing_diagnostics=true, min_width=20, min_height=20, min_area=300, max_area=4294967295, min_extent_percent=15, max_extent_percent=90, min_aspect_x100=0, max_aspect_x100=300, roi_pad=2, roi_pad_max=2, roi_pad_divisor=8, merge_gap=0, max_rois=18446744073709551615, mask_row_bands=1, ccl_bands=4

| Diagnostic Feature | Active |
| --- | ---: |
| ccl-substage-timing | true |
| ccl-root-hit-diagnostics | false |
| threshold-substage-timing | false |

| roi-timing-diagnostics | true |

> Diagnostic features are active; use these timings for attribution, not production gate comparison.

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| estimated_total | 8.84 ms | 8.78 ms | 10.71 ms | 12.78 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 995.52 us | 1.07 ms | 1.55 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 7.19 ms | 7.14 ms | 8.99 ms | 10.57 ms |
| run_length_ccl_scan | 6.79 ms | 6.74 ms | 8.44 ms | 9.85 ms |
| run_length_ccl_finalize | 393.55 us | 381.24 us | 554.70 us | 718.07 us |
| run_length_row_scan | 1.12 ms | 1.11 ms | 1.36 ms | 1.54 ms |
| run_length_run_emit | 705.12 us | 701.28 us | 883.34 us | 1.03 ms |
| run_length_overlap_resolve | 807.72 us | 798.25 us | 1.02 ms | 1.19 ms |
| run_length_component_stats | 770.22 us | 760.31 us | 959.94 us | 1.27 ms |
| run_length_filter | 168.03 us | 163.79 us | 235.32 us | 304.35 us |
| run_length_final_compact | 225.51 us | 219.12 us | 317.09 us | 413.72 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 631.26 us | 618.72 us | 1.04 ms | 1.60 ms |
| roi_decode | 10.87 us | 10.28 us | 21.70 us | 31.22 us |
| roi_prefilter_candidate_decode_total | 642.62 us | 631.26 us | 1.07 ms | 1.61 ms |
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
| > 2.50 ms | 200 |
| > 3.00 ms | 200 |
| > 3.50 ms | 200 |
| > 4.00 ms | 200 |
| real max | 12.78 ms |
| diagnostic max without single slowest frame | 11.31 ms |

> Outlier note: single slowest frame 38 is 1.47 ms above the diagnostic max without it; treat real max as the gate, but inspect this frame separately before drawing class-level conclusions.


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 0 |
| ccl_bound | 180 |
| roi_bound | 0 |
| mixed | 20 |
| aggregate_under_stage_targets | 0 |
| total | 200 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 0 |
| ccl | 180 |
| roi | 0 |
| mask+ccl | 8 |
| mask+roi | 0 |
| ccl+roi | 12 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 0 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 200 |
| avg_zero_quad_area_share | 67.21% |
| avg_zero_quad_time_share | 65.61% |
| frames_zero_quad_area_ge_75pct | 73 |
| frames_zero_quad_time_ge_75pct | 59 |
| avg_zero_quad_rois | 5.29 |

- ROI tail class thresholds: `high_zero_quad` means zero-quad ROI time >= 75.00%; `large_area` means merged ROI area >= 40000 px.

| ROI Tail Class | Over-3ms Frames |
| --- | ---: |
| high_zero_quad | 56 |
| large_area | 4 |
| mixed_high_zero_quad_large_area | 3 |
| mixed_or_moderate | 137 |

| ROI Tail Class | mask_bound | ccl_bound | roi_bound | mixed | aggregate_under_stage_targets |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 0 | 51 | 0 | 5 | 0 |
| large_area | 0 | 3 | 0 | 1 | 0 |
| mixed_high_zero_quad_large_area | 0 | 1 | 0 | 2 | 0 |
| mixed_or_moderate | 0 | 125 | 0 | 12 | 0 |

| ROI Tail Class | Frames | Avg Total | Avg Mask | Avg CCL | Avg ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 56 | 9.35 ms | 1.01 ms | 7.65 ms | 692.00 us |
| large_area | 4 | 9.56 ms | 1.00 ms | 7.60 ms | 950.00 us |
| mixed_high_zero_quad_large_area | 3 | 9.75 ms | 1.01 ms | 7.53 ms | 1.22 ms |
| mixed_or_moderate | 137 | 8.58 ms | 1.01 ms | 6.98 ms | 583.00 us |

| ROI Tail Class | Frames | P95 Total | P95 Mask | P95 CCL | P95 ROI | Dominant P95 Stage |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| high_zero_quad | 56 | 11.10 ms | 1.05 ms | 9.46 ms | 1.11 ms | ccl |
| large_area | 4 | 10.51 ms | 1.03 ms | 8.58 ms | 1.12 ms | ccl |
| mixed_high_zero_quad_large_area | 3 | 9.78 ms | 1.04 ms | 7.77 ms | 1.60 ms | ccl |
| mixed_or_moderate | 137 | 10.18 ms | 1.11 ms | 8.43 ms | 938.00 us | ccl |

| ROI Tail Class | Frames | Max Total | Total Frame | Max Mask | Mask Frame | Max CCL | CCL Frame | Max ROI | ROI Frame | Dominant Max Stage |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| high_zero_quad | 56 | 12.78 ms | 38 | 1.50 ms | 7 | 10.57 ms | 38 | 1.21 ms | 38 | ccl |
| large_area | 4 | 10.51 ms | 124 | 1.03 ms | 130 | 8.58 ms | 124 | 1.12 ms | 121 | ccl |
| mixed_high_zero_quad_large_area | 3 | 9.78 ms | 117 | 1.04 ms | 117 | 7.77 ms | 116 | 1.60 ms | 3 | ccl |
| mixed_or_moderate | 137 | 11.21 ms | 39 | 1.55 ms | 134 | 9.71 ms | 39 | 1.22 ms | 161 | ccl |

| Stable Dominant Stage | Matching ROI Tail Classes |
| --- | --- |
| mask | none |
| ccl | high_zero_quad, large_area, mixed_high_zero_quad_large_area, mixed_or_moderate |
| roi | none |

| ROI Tail Class | Dominant P95 Stage | Dominant Max Stage | Mismatch |
| --- | --- | --- | --- |
| high_zero_quad | ccl | ccl | no |
| large_area | ccl | ccl | no |
| mixed_high_zero_quad_large_area | ccl | ccl | no |
| mixed_or_moderate | ccl | ccl | no |

| ROI Tail Class | Diagnostic Implementation Implication |
| --- | --- |
| high_zero_quad | Prioritize no-candidate ROI scan/setup reduction; preserve all ROIs and contour outputs. |
| large_area | Prioritize broad ROI row-scan cost and area-proportional work; do not cap or shrink valid ROI coverage. |
| mixed_high_zero_quad_large_area | Prioritize reusable ROI scratch/setup plus row-scan reduction before run-list input experiments. |
| mixed_or_moderate | Treat as distributed pressure; look for common overhead and mask/CCL/ROI shaving rather than class-specific shortcuts. |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 0 | 0.00 | 0.00 | 0 | - | 0.00 | 0.00% | 0.00% | 0.00% | - | 0 |
| ccl_bound | 180 | 7.29 | 18967.89 | 44015 | 124 | 5.12 | 66.92% | 65.64% | 88.88% | 42 | 52 |
| roi_bound | 0 | 0.00 | 0.00 | 0 | - | 0.00 | 0.00% | 0.00% | 0.00% | - | 0 |
| mixed | 20 | 9.30 | 30313.05 | 57681 | 121 | 6.85 | 69.81% | 65.34% | 85.78% | 3 | 7 |
| aggregate_under_stage_targets | 0 | 0.00 | 0.00 | 0 | - | 0.00 | 0.00% | 0.00% | 0.00% | - | 0 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ccl_bound max_area | large_area | 124 | 10.51 ms | 995.00 us | 8.58 ms | 936.00 us | 20882 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 2 | 11.90% | 19.23% | 6118 |
| ccl_bound max_zero_quad_time | high_zero_quad | 42 | 9.31 ms | 989.00 us | 7.75 ms | 567.00 us | 19010 | 27.68% | 69.85% | 2.46% | 7 | 14681 | 7 | 14681 | 3248 | 7 | 100.00% | 88.88% | 4747 |
| mixed max_area | large_area | 121 | 10.29 ms | 984.00 us | 8.18 ms | 1.12 ms | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 6 | 88.21% | 73.55% | 5549 |
| mixed max_zero_quad_time | mixed_high_zero_quad_large_area | 3 | 9.77 ms | 995.00 us | 7.17 ms | 1.60 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.78% | 2748 |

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
| total | 38 | 12.78 ms | 989.00 us | 10.57 ms | 1.21 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 83.31% | 7905 |
| ccl | 38 | 12.78 ms | 989.00 us | 10.57 ms | 1.21 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 83.31% | 7905 |
| roi | 3 | 9.77 ms | 995.00 us | 7.17 ms | 1.60 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.78% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 12.78 ms | 10.57 ms | 1.21 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 12.78 ms | 10.57 ms | 1.21 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 9.77 ms | 7.17 ms | 1.60 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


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
| 1 | 397.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.75% | 31.60% |
| 2 | 342.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.32% | 25.59% |
| 3 | 114.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.10% | 7.12% |
| 4 | 89.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.54% | 5.47% |
| 5 | 86.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.36% | 5.21% |
| 6 | 65.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.05% | 4.01% |
| 7 | 61.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.80% | 4.05% |
| 8 | 60.00 us | 1974 | 415 | 21.02% | 92 | 372 | 2 | 40 | 0 | 3.74% | 3.81% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 72.28 ms | 81.62% | 367 | 16.27 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 88.55 ms | 65.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.02 ms | 62.60% | 72 | 5.98 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 16.00 ms | 119.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.34 ms | 71.07% | 2 | 951.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.29 ms | 411.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 488.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 442.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.52% | 1.09% |
| 3 | 420.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 1.59% |
| 4 | 397.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.06% |
| 5 | 362.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.49% |
| 6 | 342.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 2.89% |
| 7 | 339.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.29% |
| 8 | 306.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.36% | 3.65% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 9.77 ms | 1.60 ms | 1.38 ms | 85.78% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 12.78 ms | 1.21 ms | 1.01 ms | 83.31% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 8.64 ms | 1.20 ms | 914.00 us | 76.29% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 10.43 ms | 1.11 ms | 898.00 us | 80.82% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 27 | 11.10 ms | 1.02 ms | 839.00 us | 82.09% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 6 | 20 | 10.08 ms | 1.13 ms | 837.00 us | 74.00% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 7 | 121 | 10.29 ms | 1.12 ms | 826.00 us | 73.55% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 8 | 117 | 9.78 ms | 1.09 ms | 823.00 us | 75.78% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 116 | 9.72 ms | 963.00 us | 810.00 us | 84.11% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 163 | 8.66 ms | 931.00 us | 767.00 us | 82.38% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 11 | 9 | 8.78 ms | 879.00 us | 756.00 us | 86.00% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |
| 12 | 7 | 9.17 ms | 888.00 us | 751.00 us | 84.57% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.38 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 1.01 ms | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 914.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 898.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 27 | 839.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 6 | 20 | 837.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 7 | 121 | 826.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 8 | 117 | 823.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.71 ms | 215.00 us | 84.00 us | 493.00 us |
| 4-7 | 125 | 672 | 1751330 | 53.96 ms | 431.00 us | 80.00 us | 826.00 us |
| 8-11 | 29 | 259 | 639834 | 20.13 ms | 694.00 us | 77.00 us | 1.38 ms |
| 12+ | 1 | 12 | 26041 | 839.00 us | 839.00 us | 69.00 us | 839.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 40.19 us | 36.00 us | 69.00 us | 245.00 us | 42.52 ms |
| background_clear | 1 ns | 0 ns | 0 ns | 2.00 us | 2.00 us |
| background_scan | 39.81 us | 36.00 us | 68.00 us | 244.00 us | 42.12 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 32.93 us | 30.00 us | 54.00 us | 228.00 us | 34.84 ms |
| quad_filter | 3.02 us | 3.00 us | 6.00 us | 15.00 us | 3.19 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2843 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 3768 | 5835.16 | 9775 |
| mask_excess_over_stage_target_us | 0 | 7.24 | 446 |
| ccl_excess_over_stage_target_us | 4078 | 5840.32 | 9223 |
| roi_excess_over_stage_target_us | 0 | 9.43 | 604 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 0 |
| ccl | 200 |
| roi | 0 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 12.78 ms | mixed | 989.00 us | 10.57 ms | 1.21 ms | -9.78 ms | 111.00 us | -9.22 ms | -211.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.31% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 28 | 11.31 ms | ccl_bound | 981.00 us | 9.57 ms | 754.00 us | -8.31 ms | 119.00 us | -8.22 ms | 246.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.76% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 39 | 11.21 ms | ccl_bound | 1.06 ms | 9.71 ms | 442.00 us | -8.21 ms | 37.00 us | -8.36 ms | 558.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 64.93% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 27 | 11.10 ms | mixed | 1.03 ms | 9.05 ms | 1.02 ms | -8.10 ms | 74.00 us | -7.71 ms | -22.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.09% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 37 | 11.06 ms | ccl_bound | 981.00 us | 9.46 ms | 623.00 us | -8.06 ms | 119.00 us | -8.11 ms | 377.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.88% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 30 | 10.86 ms | ccl_bound | 1.01 ms | 9.13 ms | 712.00 us | -7.86 ms | 90.00 us | -7.78 ms | 288.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 87.35% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 29 | 10.86 ms | ccl_bound | 984.00 us | 9.38 ms | 490.00 us | -7.86 ms | 116.00 us | -8.03 ms | 510.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 79.18% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 10.75 ms | ccl_bound | 988.00 us | 9.24 ms | 525.00 us | -7.75 ms | 112.00 us | -7.89 ms | 475.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.57% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 34 | 10.75 ms | ccl_bound | 1.01 ms | 8.91 ms | 827.00 us | -7.75 ms | 92.00 us | -7.56 ms | 173.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 62.63% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 35 | 10.71 ms | ccl_bound | 1.05 ms | 9.03 ms | 633.00 us | -7.71 ms | 51.00 us | -7.68 ms | 367.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 77.72% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 36 | 10.67 ms | ccl_bound | 991.00 us | 8.91 ms | 765.00 us | -7.67 ms | 109.00 us | -7.56 ms | 235.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.56% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 40 | 10.63 ms | mixed | 1.16 ms | 8.89 ms | 587.00 us | -7.63 ms | -59.00 us | -7.54 ms | 413.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.14% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 10.51 ms | ccl_bound | 995.00 us | 8.58 ms | 936.00 us | -7.51 ms | 105.00 us | -7.23 ms | 64.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.23% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 10.48 ms | ccl_bound | 990.00 us | 8.56 ms | 923.00 us | -7.48 ms | 110.00 us | -7.21 ms | 77.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.87% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 49 | 10.43 ms | mixed | 990.00 us | 8.33 ms | 1.11 ms | -7.43 ms | 110.00 us | -6.98 ms | -111.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.82% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 33 | 10.35 ms | ccl_bound | 991.00 us | 8.82 ms | 535.00 us | -7.35 ms | 109.00 us | -7.47 ms | 465.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 70.09% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 32 | 10.30 ms | ccl_bound | 989.00 us | 8.99 ms | 324.00 us | -7.30 ms | 111.00 us | -7.64 ms | 676.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.96% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 121 | 10.29 ms | mixed | 984.00 us | 8.18 ms | 1.12 ms | -7.29 ms | 116.00 us | -6.83 ms | -123.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.55% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 112 | 10.20 ms | mixed | 1.36 ms | 8.19 ms | 644.00 us | -7.20 ms | -262.00 us | -6.84 ms | 356.00 us | 5611 | 5 | 5 | 22176 | 3 | 70.93% | 70.80% | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 168 | 10.18 ms | ccl_bound | 990.00 us | 8.37 ms | 823.00 us | -7.18 ms | 110.00 us | -7.02 ms | 177.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.95% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 134 | 7.60 ms | mixed | 1.55 ms | 5.66 ms | 388.00 us | -4.60 ms | -446.00 us | -4.31 ms | 612.00 us | 2775 | 5 | 5 | 11931 | 2 | 31.35% | 40.97% | 3 | 2 | 13647 | 3280 | 9872 | 495 | 12845 | 10935 | 10935 | 0 | 0 | 568 | 505 |
| 7 | 9.17 ms | mixed | 1.50 ms | 6.78 ms | 888.00 us | -6.17 ms | -401.00 us | -5.43 ms | 112.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 84.57% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 112 | 10.20 ms | mixed | 1.36 ms | 8.19 ms | 644.00 us | -7.20 ms | -262.00 us | -6.84 ms | 356.00 us | 5611 | 5 | 5 | 22176 | 3 | 70.93% | 70.80% | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 0 | 9.79 ms | mixed | 1.26 ms | 7.72 ms | 808.00 us | -6.79 ms | -156.00 us | -6.37 ms | 192.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 72.27% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 141 | 8.60 ms | mixed | 1.18 ms | 7.14 ms | 276.00 us | -5.60 ms | -83.00 us | -5.79 ms | 724.00 us | 4923 | 3 | 3 | 10019 | 1 | 23.15% | 28.26% | 2 | 2 | 17183 | 5419 | 11274 | 490 | 16391 | 12326 | 12326 | 0 | 0 | 562 | 496 |
| 40 | 10.63 ms | mixed | 1.16 ms | 8.89 ms | 587.00 us | -7.63 ms | -59.00 us | -7.54 ms | 413.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.14% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 106 | 8.33 ms | mixed | 1.13 ms | 6.58 ms | 623.00 us | -5.33 ms | -30.00 us | -5.23 ms | 377.00 us | 3997 | 8 | 8 | 20583 | 4 | 47.12% | 48.79% | 4 | 0 | 15893 | 4487 | 10938 | 468 | 15056 | 11943 | 11943 | 0 | 0 | 537 | 490 |
| 1 | 9.28 ms | mixed | 1.11 ms | 7.50 ms | 671.00 us | -6.28 ms | -10.00 us | -6.15 ms | 329.00 us | 3159 | 8 | 8 | 17073 | 5 | 72.22% | 67.80% | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |
| 159 | 9.12 ms | ccl_bound | 1.08 ms | 7.14 ms | 898.00 us | -6.12 ms | 21.00 us | -5.79 ms | 102.00 us | 4643 | 12 | 12 | 26828 | 7 | 57.62% | 58.90% | 5 | 0 | 17262 | 5303 | 11355 | 604 | 16456 | 12680 | 12680 | 0 | 0 | 721 | 660 |
| 25 | 9.29 ms | ccl_bound | 1.07 ms | 7.62 ms | 598.00 us | -6.29 ms | 30.00 us | -6.27 ms | 402.00 us | 4115 | 7 | 7 | 16315 | 5 | 84.81% | 77.25% | 2 | 0 | 18833 | 4692 | 13629 | 512 | 18007 | 14770 | 14770 | 0 | 0 | 629 | 577 |
| 79 | 8.17 ms | ccl_bound | 1.07 ms | 6.73 ms | 368.00 us | -5.17 ms | 31.00 us | -5.38 ms | 632.00 us | 4592 | 5 | 5 | 11854 | 3 | 58.23% | 59.78% | 2 | 2 | 16154 | 4989 | 10788 | 377 | 15343 | 11606 | 11606 | 0 | 0 | 441 | 397 |
| 39 | 11.21 ms | ccl_bound | 1.06 ms | 9.71 ms | 442.00 us | -8.21 ms | 37.00 us | -8.36 ms | 558.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 64.93% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 123 | 10.14 ms | ccl_bound | 1.06 ms | 8.51 ms | 573.00 us | -7.14 ms | 43.00 us | -7.16 ms | 427.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.51% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 128 | 8.21 ms | ccl_bound | 1.05 ms | 6.69 ms | 462.00 us | -5.21 ms | 46.00 us | -5.34 ms | 538.00 us | 4123 | 5 | 5 | 14079 | 4 | 73.15% | 71.64% | 1 | 1 | 16119 | 4606 | 11055 | 458 | 15301 | 12055 | 12055 | 0 | 0 | 542 | 483 |
| 189 | 7.96 ms | ccl_bound | 1.05 ms | 6.46 ms | 447.00 us | -4.96 ms | 46.00 us | -5.11 ms | 553.00 us | 3553 | 4 | 4 | 17083 | 2 | 51.22% | 58.16% | 2 | 2 | 15741 | 4130 | 11068 | 543 | 14932 | 12272 | 12272 | 0 | 0 | 661 | 577 |
| 195 | 8.99 ms | ccl_bound | 1.05 ms | 7.26 ms | 677.00 us | -6.00 ms | 46.00 us | -5.91 ms | 323.00 us | 4303 | 8 | 8 | 23796 | 5 | 46.98% | 56.57% | 3 | 2 | 17697 | 4852 | 12302 | 543 | 16857 | 13485 | 13485 | 0 | 0 | 640 | 549 |
| 24 | 9.07 ms | ccl_bound | 1.05 ms | 7.23 ms | 784.00 us | -6.07 ms | 48.00 us | -5.88 ms | 216.00 us | 3558 | 10 | 10 | 20976 | 9 | 92.79% | 79.84% | 1 | 0 | 17815 | 4144 | 13150 | 521 | 16993 | 14310 | 14310 | 0 | 0 | 639 | 586 |
| 35 | 10.71 ms | ccl_bound | 1.05 ms | 9.03 ms | 633.00 us | -7.71 ms | 51.00 us | -7.68 ms | 367.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 77.72% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 73 | 7.61 ms | ccl_bound | 1.05 ms | 6.21 ms | 355.00 us | -4.61 ms | 51.00 us | -4.86 ms | 645.00 us | 3700 | 5 | 5 | 10203 | 4 | 77.88% | 73.52% | 1 | 0 | 15085 | 4136 | 10537 | 412 | 14298 | 11424 | 11424 | 0 | 0 | 475 | 436 |
| 117 | 9.78 ms | mixed | 1.04 ms | 7.65 ms | 1.09 ms | -6.78 ms | 56.00 us | -6.30 ms | -86.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 75.78% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 12.78 ms | mixed | 989.00 us | 10.57 ms | 1.21 ms | -9.78 ms | 111.00 us | -9.22 ms | -211.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.31% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 11.21 ms | ccl_bound | 1.06 ms | 9.71 ms | 442.00 us | -8.21 ms | 37.00 us | -8.36 ms | 558.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 64.93% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 11.31 ms | ccl_bound | 981.00 us | 9.57 ms | 754.00 us | -8.31 ms | 119.00 us | -8.22 ms | 246.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.76% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 11.06 ms | ccl_bound | 981.00 us | 9.46 ms | 623.00 us | -8.06 ms | 119.00 us | -8.11 ms | 377.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.88% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 10.86 ms | ccl_bound | 984.00 us | 9.38 ms | 490.00 us | -7.86 ms | 116.00 us | -8.03 ms | 510.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 79.18% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 10.75 ms | ccl_bound | 988.00 us | 9.24 ms | 525.00 us | -7.75 ms | 112.00 us | -7.89 ms | 475.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.57% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 10.86 ms | ccl_bound | 1.01 ms | 9.13 ms | 712.00 us | -7.86 ms | 90.00 us | -7.78 ms | 288.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 87.35% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 11.10 ms | mixed | 1.03 ms | 9.05 ms | 1.02 ms | -8.10 ms | 74.00 us | -7.71 ms | -22.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.09% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 10.71 ms | ccl_bound | 1.05 ms | 9.03 ms | 633.00 us | -7.71 ms | 51.00 us | -7.68 ms | 367.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 77.72% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 10.30 ms | ccl_bound | 989.00 us | 8.99 ms | 324.00 us | -7.30 ms | 111.00 us | -7.64 ms | 676.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.96% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 10.67 ms | ccl_bound | 991.00 us | 8.91 ms | 765.00 us | -7.67 ms | 109.00 us | -7.56 ms | 235.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.56% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 10.75 ms | ccl_bound | 1.01 ms | 8.91 ms | 827.00 us | -7.75 ms | 92.00 us | -7.56 ms | 173.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 62.63% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 40 | 10.63 ms | mixed | 1.16 ms | 8.89 ms | 587.00 us | -7.63 ms | -59.00 us | -7.54 ms | 413.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.14% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 33 | 10.35 ms | ccl_bound | 991.00 us | 8.82 ms | 535.00 us | -7.35 ms | 109.00 us | -7.47 ms | 465.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 70.09% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 124 | 10.51 ms | ccl_bound | 995.00 us | 8.58 ms | 936.00 us | -7.51 ms | 105.00 us | -7.23 ms | 64.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.23% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 10.48 ms | ccl_bound | 990.00 us | 8.56 ms | 923.00 us | -7.48 ms | 110.00 us | -7.21 ms | 77.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.87% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 10.14 ms | ccl_bound | 1.06 ms | 8.51 ms | 573.00 us | -7.14 ms | 43.00 us | -7.16 ms | 427.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.51% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 9.93 ms | ccl_bound | 994.00 us | 8.43 ms | 509.00 us | -6.93 ms | 106.00 us | -7.08 ms | 491.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 73.28% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 10.01 ms | ccl_bound | 995.00 us | 8.43 ms | 591.00 us | -7.01 ms | 105.00 us | -7.08 ms | 409.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.97% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 9.98 ms | ccl_bound | 986.00 us | 8.37 ms | 621.00 us | -6.98 ms | 114.00 us | -7.02 ms | 379.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 69.24% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 9.77 ms | mixed | 995.00 us | 7.17 ms | 1.60 ms | -6.77 ms | 105.00 us | -5.82 ms | -604.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.78% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 9.36 ms | mixed | 1.01 ms | 7.14 ms | 1.22 ms | -6.36 ms | 94.00 us | -5.79 ms | -215.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.64% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 12.78 ms | mixed | 989.00 us | 10.57 ms | 1.21 ms | -9.78 ms | 111.00 us | -9.22 ms | -211.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.31% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 199 | 8.64 ms | mixed | 977.00 us | 6.46 ms | 1.20 ms | -5.64 ms | 123.00 us | -5.11 ms | -198.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.29% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 20 | 10.08 ms | mixed | 987.00 us | 7.96 ms | 1.13 ms | -7.08 ms | 113.00 us | -6.61 ms | -131.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 74.00% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 8.96 ms | mixed | 1.04 ms | 6.80 ms | 1.12 ms | -5.96 ms | 57.00 us | -5.45 ms | -123.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.60% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 121 | 10.29 ms | mixed | 984.00 us | 8.18 ms | 1.12 ms | -7.29 ms | 116.00 us | -6.83 ms | -123.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.55% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 10.43 ms | mixed | 990.00 us | 8.33 ms | 1.11 ms | -7.43 ms | 110.00 us | -6.98 ms | -111.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.82% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 117 | 9.78 ms | mixed | 1.04 ms | 7.65 ms | 1.09 ms | -6.78 ms | 56.00 us | -6.30 ms | -86.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 75.78% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 9.31 ms | mixed | 1.01 ms | 7.26 ms | 1.04 ms | -6.31 ms | 85.00 us | -5.91 ms | -43.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.98% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 11.10 ms | mixed | 1.03 ms | 9.05 ms | 1.02 ms | -8.10 ms | 74.00 us | -7.71 ms | -22.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.09% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 153 | 9.71 ms | mixed | 992.00 us | 7.70 ms | 1.02 ms | -6.71 ms | 108.00 us | -6.35 ms | -19.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 66.53% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 150 | 8.13 ms | ccl_bound | 997.00 us | 6.16 ms | 970.00 us | -5.13 ms | 103.00 us | -4.81 ms | 30.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.11% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 116 | 9.72 ms | ccl_bound | 985.00 us | 7.77 ms | 963.00 us | -6.72 ms | 115.00 us | -6.42 ms | 37.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.11% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 92 | 9.25 ms | ccl_bound | 988.00 us | 7.32 ms | 940.00 us | -6.25 ms | 112.00 us | -5.97 ms | 60.00 us | 5019 | 8 | 8 | 23545 | 6 | 76.14% | 69.78% | 2 | 2 | 17707 | 5469 | 11817 | 421 | 16897 | 12728 | 12728 | 0 | 0 | 490 | 450 |
| 11 | 9.19 ms | ccl_bound | 1.01 ms | 7.25 ms | 938.00 us | -6.19 ms | 91.00 us | -5.90 ms | 62.00 us | 3123 | 9 | 9 | 25207 | 7 | 69.29% | 68.12% | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 124 | 10.51 ms | ccl_bound | 995.00 us | 8.58 ms | 936.00 us | -7.51 ms | 105.00 us | -7.23 ms | 64.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.23% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 157 | 8.81 ms | ccl_bound | 991.00 us | 6.88 ms | 931.00 us | -5.81 ms | 109.00 us | -5.53 ms | 69.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.93% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 163 | 8.66 ms | ccl_bound | 981.00 us | 6.75 ms | 931.00 us | -5.66 ms | 119.00 us | -5.40 ms | 69.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 82.38% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 164 | 8.54 ms | ccl_bound | 1.00 ms | 6.61 ms | 931.00 us | -5.54 ms | 97.00 us | -5.26 ms | 69.00 us | 4197 | 11 | 11 | 28866 | 9 | 81.06% | 75.40% | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 10.29 ms | mixed | 984.00 us | 8.18 ms | 1.12 ms | -7.29 ms | 116.00 us | -6.83 ms | -123.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.55% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 9.77 ms | mixed | 995.00 us | 7.17 ms | 1.60 ms | -6.77 ms | 105.00 us | -5.82 ms | -604.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.78% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 9.78 ms | mixed | 1.04 ms | 7.65 ms | 1.09 ms | -6.78 ms | 56.00 us | -6.30 ms | -86.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 75.78% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 10.51 ms | ccl_bound | 995.00 us | 8.58 ms | 936.00 us | -7.51 ms | 105.00 us | -7.23 ms | 64.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.23% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 8.49 ms | ccl_bound | 1.03 ms | 6.55 ms | 916.00 us | -5.49 ms | 72.00 us | -5.20 ms | 84.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 64.84% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 8.93 ms | ccl_bound | 1.01 ms | 7.10 ms | 828.00 us | -5.93 ms | 91.00 us | -5.75 ms | 172.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 57.60% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 9.72 ms | ccl_bound | 985.00 us | 7.77 ms | 963.00 us | -6.72 ms | 115.00 us | -6.42 ms | 37.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.11% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 9.36 ms | mixed | 1.01 ms | 7.14 ms | 1.22 ms | -6.36 ms | 94.00 us | -5.79 ms | -215.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.64% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 7.99 ms | ccl_bound | 993.00 us | 6.21 ms | 784.00 us | -4.99 ms | 107.00 us | -4.86 ms | 216.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 62.88% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 8.64 ms | mixed | 977.00 us | 6.46 ms | 1.20 ms | -5.64 ms | 123.00 us | -5.11 ms | -198.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.29% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 9.31 ms | mixed | 1.01 ms | 7.26 ms | 1.04 ms | -6.31 ms | 85.00 us | -5.91 ms | -43.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.98% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 8.96 ms | mixed | 1.04 ms | 6.80 ms | 1.12 ms | -5.96 ms | 57.00 us | -5.45 ms | -123.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.60% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 8.81 ms | ccl_bound | 991.00 us | 6.88 ms | 931.00 us | -5.81 ms | 109.00 us | -5.53 ms | 69.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.93% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 10.08 ms | mixed | 987.00 us | 7.96 ms | 1.13 ms | -7.08 ms | 113.00 us | -6.61 ms | -131.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 74.00% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 10.43 ms | mixed | 990.00 us | 8.33 ms | 1.11 ms | -7.43 ms | 110.00 us | -6.98 ms | -111.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.82% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 12.78 ms | mixed | 989.00 us | 10.57 ms | 1.21 ms | -9.78 ms | 111.00 us | -9.22 ms | -211.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.31% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 9.17 ms | mixed | 1.50 ms | 6.78 ms | 888.00 us | -6.17 ms | -401.00 us | -5.43 ms | 112.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 84.57% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 8.13 ms | ccl_bound | 997.00 us | 6.16 ms | 970.00 us | -5.13 ms | 103.00 us | -4.81 ms | 30.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.11% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 8.32 ms | ccl_bound | 1.04 ms | 6.52 ms | 756.00 us | -5.32 ms | 56.00 us | -5.17 ms | 244.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 51.19% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 10.48 ms | ccl_bound | 990.00 us | 8.56 ms | 923.00 us | -7.48 ms | 110.00 us | -7.21 ms | 77.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.87% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 12.78 ms | mixed | 989.00 us | 10.57 ms | 1.21 ms | -9.78 ms | 111.00 us | -9.22 ms | -211.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.31% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 11.21 ms | ccl_bound | 1.06 ms | 9.71 ms | 442.00 us | -8.21 ms | 37.00 us | -8.36 ms | 558.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 64.93% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 11.31 ms | ccl_bound | 981.00 us | 9.57 ms | 754.00 us | -8.31 ms | 119.00 us | -8.22 ms | 246.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.76% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 10.86 ms | ccl_bound | 984.00 us | 9.38 ms | 490.00 us | -7.86 ms | 116.00 us | -8.03 ms | 510.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 79.18% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 11.06 ms | ccl_bound | 981.00 us | 9.46 ms | 623.00 us | -8.06 ms | 119.00 us | -8.11 ms | 377.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.88% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 10.75 ms | ccl_bound | 988.00 us | 9.24 ms | 525.00 us | -7.75 ms | 112.00 us | -7.89 ms | 475.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.57% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 10.48 ms | ccl_bound | 990.00 us | 8.56 ms | 923.00 us | -7.48 ms | 110.00 us | -7.21 ms | 77.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.87% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 10.86 ms | ccl_bound | 1.01 ms | 9.13 ms | 712.00 us | -7.86 ms | 90.00 us | -7.78 ms | 288.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 87.35% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 10.63 ms | mixed | 1.16 ms | 8.89 ms | 587.00 us | -7.63 ms | -59.00 us | -7.54 ms | 413.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.14% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 10.51 ms | ccl_bound | 995.00 us | 8.58 ms | 936.00 us | -7.51 ms | 105.00 us | -7.23 ms | 64.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.23% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 10.18 ms | ccl_bound | 990.00 us | 8.37 ms | 823.00 us | -7.18 ms | 110.00 us | -7.02 ms | 177.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.95% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 10.30 ms | ccl_bound | 989.00 us | 8.99 ms | 324.00 us | -7.30 ms | 111.00 us | -7.64 ms | 676.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.96% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 10.14 ms | ccl_bound | 1.06 ms | 8.51 ms | 573.00 us | -7.14 ms | 43.00 us | -7.16 ms | 427.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.51% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 9.88 ms | ccl_bound | 987.00 us | 8.26 ms | 637.00 us | -6.88 ms | 113.00 us | -6.91 ms | 363.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 52.74% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 11.10 ms | mixed | 1.03 ms | 9.05 ms | 1.02 ms | -8.10 ms | 74.00 us | -7.71 ms | -22.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.09% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 10.67 ms | ccl_bound | 991.00 us | 8.91 ms | 765.00 us | -7.67 ms | 109.00 us | -7.56 ms | 235.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.56% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 9.89 ms | ccl_bound | 1.00 ms | 8.05 ms | 831.00 us | -6.89 ms | 97.00 us | -6.70 ms | 169.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.91% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 10.01 ms | ccl_bound | 995.00 us | 8.43 ms | 591.00 us | -7.01 ms | 105.00 us | -7.08 ms | 409.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.97% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 10.71 ms | ccl_bound | 1.05 ms | 9.03 ms | 633.00 us | -7.71 ms | 51.00 us | -7.68 ms | 367.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 77.72% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 10.35 ms | ccl_bound | 991.00 us | 8.82 ms | 535.00 us | -7.35 ms | 109.00 us | -7.47 ms | 465.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 70.09% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 12.78 ms | mixed | 989.00 us | 10.57 ms | 1.21 ms | -9.78 ms | 111.00 us | -9.22 ms | -211.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.31% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 11.21 ms | ccl_bound | 1.06 ms | 9.71 ms | 442.00 us | -8.21 ms | 37.00 us | -8.36 ms | 558.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 64.93% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 11.31 ms | ccl_bound | 981.00 us | 9.57 ms | 754.00 us | -8.31 ms | 119.00 us | -8.22 ms | 246.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.76% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 11.06 ms | ccl_bound | 981.00 us | 9.46 ms | 623.00 us | -8.06 ms | 119.00 us | -8.11 ms | 377.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.88% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 10.86 ms | ccl_bound | 984.00 us | 9.38 ms | 490.00 us | -7.86 ms | 116.00 us | -8.03 ms | 510.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 79.18% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 10.75 ms | ccl_bound | 988.00 us | 9.24 ms | 525.00 us | -7.75 ms | 112.00 us | -7.89 ms | 475.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.57% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 10.86 ms | ccl_bound | 1.01 ms | 9.13 ms | 712.00 us | -7.86 ms | 90.00 us | -7.78 ms | 288.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 87.35% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 11.10 ms | mixed | 1.03 ms | 9.05 ms | 1.02 ms | -8.10 ms | 74.00 us | -7.71 ms | -22.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.09% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 10.71 ms | ccl_bound | 1.05 ms | 9.03 ms | 633.00 us | -7.71 ms | 51.00 us | -7.68 ms | 367.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 77.72% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 10.30 ms | ccl_bound | 989.00 us | 8.99 ms | 324.00 us | -7.30 ms | 111.00 us | -7.64 ms | 676.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.96% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 10.67 ms | ccl_bound | 991.00 us | 8.91 ms | 765.00 us | -7.67 ms | 109.00 us | -7.56 ms | 235.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.56% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 10.75 ms | ccl_bound | 1.01 ms | 8.91 ms | 827.00 us | -7.75 ms | 92.00 us | -7.56 ms | 173.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 62.63% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 10.35 ms | ccl_bound | 991.00 us | 8.82 ms | 535.00 us | -7.35 ms | 109.00 us | -7.47 ms | 465.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 70.09% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 10.63 ms | mixed | 1.16 ms | 8.89 ms | 587.00 us | -7.63 ms | -59.00 us | -7.54 ms | 413.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.14% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 10.51 ms | ccl_bound | 995.00 us | 8.58 ms | 936.00 us | -7.51 ms | 105.00 us | -7.23 ms | 64.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.23% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 10.48 ms | ccl_bound | 990.00 us | 8.56 ms | 923.00 us | -7.48 ms | 110.00 us | -7.21 ms | 77.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.87% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 10.14 ms | ccl_bound | 1.06 ms | 8.51 ms | 573.00 us | -7.14 ms | 43.00 us | -7.16 ms | 427.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.51% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 9.93 ms | ccl_bound | 994.00 us | 8.43 ms | 509.00 us | -6.93 ms | 106.00 us | -7.08 ms | 491.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 73.28% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 10.01 ms | ccl_bound | 995.00 us | 8.43 ms | 591.00 us | -7.01 ms | 105.00 us | -7.08 ms | 409.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.97% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 9.98 ms | ccl_bound | 986.00 us | 8.37 ms | 621.00 us | -6.98 ms | 114.00 us | -7.02 ms | 379.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 69.24% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

