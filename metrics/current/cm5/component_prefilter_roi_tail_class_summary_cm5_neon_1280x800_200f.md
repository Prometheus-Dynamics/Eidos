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
| estimated_total | 2.80 ms | 2.77 ms | 3.38 ms | 5.61 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.02 ms | 978.80 us | 1.08 ms | 3.79 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.15 ms | 1.13 ms | 1.39 ms | 1.71 ms |
| run_length_ccl_scan | 1.12 ms | 1.10 ms | 1.35 ms | 1.65 ms |
| run_length_ccl_finalize | 27.02 us | 26.33 us | 36.61 us | 47.33 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 27.02 us | 26.33 us | 36.61 us | 47.33 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 631.20 us | 618.98 us | 1.05 ms | 1.62 ms |
| roi_decode | 10.96 us | 9.96 us | 21.74 us | 53.06 us |
| roi_prefilter_candidate_decode_total | 642.65 us | 631.52 us | 1.06 ms | 1.63 ms |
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
| > 3.50 ms | 5 |
| > 4.00 ms | 3 |
| real max | 5.61 ms |
| diagnostic max without single slowest frame | 5.15 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 3 |
| ccl_bound | 5 |
| roi_bound | 10 |
| mixed | 3 |
| aggregate_under_stage_targets | 16 |
| total | 37 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 3 |
| ccl | 5 |
| roi | 10 |
| mask+ccl | 1 |
| mask+roi | 0 |
| ccl+roi | 1 |
| mask+ccl+roi | 1 |
| aggregate_under_stage_targets | 16 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 37 |
| avg_zero_quad_area_share | 73.84% |
| avg_zero_quad_time_share | 69.12% |
| frames_zero_quad_area_ge_75pct | 20 |
| frames_zero_quad_time_ge_75pct | 15 |
| avg_zero_quad_rois | 7.35 |

| ROI Tail Class | Over-3ms Frames |
| --- | ---: |
| high_zero_quad | 12 |
| large_area | 2 |
| mixed_high_zero_quad_large_area | 3 |
| mixed_or_moderate | 20 |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 3 | 7.33 | 18448.33 | 21944 | 0 | 5.00 | 69.20% | 66.07% | 73.57% | 0 | 0 |
| ccl_bound | 5 | 9.40 | 19828.20 | 22403 | 34 | 8.00 | 88.20% | 78.42% | 88.08% | 30 | 4 |
| roi_bound | 10 | 9.80 | 40876.00 | 57681 | 121 | 7.50 | 74.24% | 67.39% | 85.59% | 3 | 4 |
| mixed | 3 | 11.00 | 23462.33 | 30351 | 38 | 9.00 | 83.40% | 77.48% | 82.57% | 38 | 2 |
| aggregate_under_stage_targets | 16 | 10.31 | 27499.81 | 44015 | 124 | 7.19 | 68.19% | 66.30% | 83.76% | 70 | 5 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound max_area | mixed_or_moderate | 0 | 3.24 ms | 1.24 ms | 1.20 ms | 806.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 73.57% | 3389 |
| ccl_bound max_area | mixed_or_moderate | 34 | 3.15 ms | 1.00 ms | 1.36 ms | 789.00 us | 21715 | 28.39% | 69.18% | 2.42% | 8 | 22403 | 8 | 22403 | 4980 | 6 | 73.21% | 65.90% | 5598 |
| ccl_bound max_zero_quad_time | high_zero_quad | 30 | 3.12 ms | 966.00 us | 1.45 ms | 705.00 us | 22296 | 30.74% | 66.91% | 2.34% | 8 | 17452 | 8 | 17452 | 3420 | 8 | 100.00% | 88.08% | 6244 |
| roi_bound max_area | large_area | 121 | 3.42 ms | 996.00 us | 1.29 ms | 1.13 ms | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 6 | 88.21% | 73.02% | 5549 |
| roi_bound max_zero_quad_time | mixed_high_zero_quad_large_area | 3 | 3.74 ms | 1.03 ms | 1.09 ms | 1.62 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.59% | 2748 |
| mixed max_area | high_zero_quad | 38 | 5.15 ms | 2.23 ms | 1.71 ms | 1.21 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 82.57% | 7905 |
| aggregate_under_stage_targets max_area | large_area | 124 | 3.26 ms | 991.00 us | 1.34 ms | 930.00 us | 20882 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 2 | 11.90% | 19.24% | 6118 |
| aggregate_under_stage_targets max_zero_quad_time | high_zero_quad | 70 | 3.00 ms | 976.00 us | 1.14 ms | 887.00 us | 17116 | 29.84% | 67.72% | 2.43% | 10 | 25338 | 10 | 25338 | 3900 | 9 | 91.28% | 83.76% | 4667 |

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
| total | 1 | 5.61 ms | 3.79 ms | 1.18 ms | 644.00 us | 18680 | 19.96% | 77.20% | 2.82% | 8 | 17073 | 8 | 17073 | 3160 | 5 | 72.22% | 67.54% | 3159 |
| ccl | 38 | 5.15 ms | 2.23 ms | 1.71 ms | 1.21 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 82.57% | 7905 |
| roi | 3 | 3.74 ms | 1.03 ms | 1.09 ms | 1.62 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.59% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 5.61 ms | 1.18 ms | 644.00 us | 18680 | 3730 | 14422 | 528 | 19.96% | 77.20% | 2.82% | 8 | 17073 | 8 | 17073 | 3160 | 3 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 5.15 ms | 1.71 ms | 1.21 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.74 ms | 1.09 ms | 1.62 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.74 ms | 1.03 ms | 1.09 ms | 1.62 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.59% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 199 | 3.44 ms | 1.03 ms | 1.11 ms | 1.29 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 73.85% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 20 | 3.56 ms | 1.03 ms | 1.25 ms | 1.28 ms | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 67.63% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 161 | 3.38 ms | 990.00 us | 1.17 ms | 1.22 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 41.70% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 13 | 3.14 ms | 977.00 us | 1.04 ms | 1.12 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 67.23% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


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
| 1 | 393.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.30% | 31.60% |
| 2 | 351.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.70% | 25.59% |
| 3 | 114.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.05% | 7.12% |
| 4 | 90.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.56% | 5.47% |
| 5 | 86.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.31% | 5.21% |
| 6 | 65.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.01% | 4.01% |
| 7 | 61.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.77% | 4.05% |
| 8 | 60.00 us | 1974 | 415 | 21.02% | 92 | 372 | 2 | 40 | 0 | 3.71% | 3.81% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 72.67 ms | 81.58% | 367 | 16.40 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 89.07 ms | 65.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.06 ms | 62.91% | 72 | 5.93 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 15.99 ms | 119.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.37 ms | 71.28% | 2 | 955.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.33 ms | 415.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 489.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 475.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.55% | 1.13% |
| 3 | 416.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.48% | 1.62% |
| 4 | 393.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.08% |
| 5 | 363.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.51% |
| 6 | 351.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.41% | 2.92% |
| 7 | 341.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.32% |
| 8 | 316.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.37% | 3.69% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.74 ms | 1.62 ms | 1.38 ms | 85.59% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 5.15 ms | 1.21 ms | 1.00 ms | 82.57% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 3.44 ms | 1.29 ms | 955.00 us | 73.85% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 3.38 ms | 1.05 ms | 878.00 us | 83.77% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 20 | 3.56 ms | 1.28 ms | 865.00 us | 67.63% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 6 | 116 | 3.20 ms | 1.01 ms | 858.00 us | 85.20% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 7 | 27 | 3.42 ms | 1.03 ms | 843.00 us | 81.76% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 8 | 117 | 3.26 ms | 1.08 ms | 836.00 us | 77.05% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 121 | 3.42 ms | 1.13 ms | 823.00 us | 73.02% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 10 | 163 | 3.02 ms | 948.00 us | 783.00 us | 82.59% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 11 | 7 | 2.90 ms | 889.00 us | 772.00 us | 86.83% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |
| 12 | 13 | 3.14 ms | 1.12 ms | 751.00 us | 67.23% | 27412 | 77.38% | 7 | 9 | 35425 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.38 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 1.00 ms | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 955.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 878.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 20 | 865.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 6 | 116 | 858.00 us | 6 | 40701 | 5 | 0 | 1 | small |
| 7 | 27 | 843.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 8 | 117 | 836.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.73 ms | 216.00 us | 84.00 us | 495.00 us |
| 4-7 | 125 | 672 | 1751330 | 54.31 ms | 434.00 us | 80.00 us | 858.00 us |
| 8-11 | 29 | 259 | 639834 | 20.22 ms | 697.00 us | 78.00 us | 1.38 ms |
| 12+ | 1 | 12 | 26041 | 843.00 us | 843.00 us | 70.00 us | 843.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 40.14 us | 36.00 us | 69.00 us | 244.00 us | 42.47 ms |
| background_clear | 1 ns | 0 ns | 0 ns | 1.00 us | 2.00 us |
| background_scan | 39.78 us | 36.00 us | 68.00 us | 243.00 us | 42.09 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 33.51 us | 31.00 us | 55.00 us | 238.00 us | 35.46 ms |
| quad_filter | 2.96 us | 3.00 us | 6.00 us | 16.00 us | 3.13 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2844 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 3.26 ms | 261.00 us | 991.00 us | 1.34 ms | 930.00 us | 109.00 us | 12.00 us | 70.00 us | 20882 | 8 | 44015 |
| 169 | 3.24 ms | 244.00 us | 969.00 us | 1.35 ms | 925.00 us | 131.00 us | 0 ns | 75.00 us | 20835 | 12 | 29067 |
| 19 | 3.20 ms | 200.00 us | 1.06 ms | 1.30 ms | 838.00 us | 42.00 us | 48.00 us | 162.00 us | 19270 | 9 | 26825 |
| 56 | 3.16 ms | 158.00 us | 1.06 ms | 1.33 ms | 765.00 us | 43.00 us | 15.00 us | 235.00 us | 19243 | 10 | 20519 |
| 159 | 3.13 ms | 133.00 us | 1.01 ms | 1.18 ms | 942.00 us | 91.00 us | 169.00 us | 58.00 us | 17262 | 12 | 26828 |
| 153 | 3.12 ms | 119.00 us | 967.00 us | 1.21 ms | 942.00 us | 133.00 us | 141.00 us | 58.00 us | 18634 | 11 | 28666 |
| 168 | 3.11 ms | 107.00 us | 970.00 us | 1.32 ms | 820.00 us | 130.00 us | 33.00 us | 180.00 us | 20310 | 10 | 25278 |
| 155 | 3.09 ms | 94.00 us | 980.00 us | 1.22 ms | 893.00 us | 120.00 us | 129.00 us | 107.00 us | 18632 | 10 | 27279 |
| 45 | 3.09 ms | 88.00 us | 974.00 us | 1.25 ms | 864.00 us | 126.00 us | 102.00 us | 136.00 us | 19890 | 11 | 24303 |
| 171 | 3.06 ms | 57.00 us | 967.00 us | 1.26 ms | 827.00 us | 133.00 us | 89.00 us | 173.00 us | 19474 | 9 | 23900 |
| 158 | 3.04 ms | 43.00 us | 1.08 ms | 1.17 ms | 797.00 us | 20.00 us | 185.00 us | 203.00 us | 17008 | 11 | 24990 |
| 157 | 3.04 ms | 41.00 us | 964.00 us | 1.13 ms | 950.00 us | 136.00 us | 224.00 us | 50.00 us | 16723 | 12 | 34474 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 1 | 352.16 | 2611 |
| mask_excess_over_stage_target_us | 0 | 151.84 | 2686 |
| ccl_excess_over_stage_target_us | 0 | 26.46 | 361 |
| roi_excess_over_stage_target_us | 0 | 56.16 | 617 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 8 |
| ccl | 13 |
| roi | 16 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 5.61 ms | mask_bound | 3.79 ms | 1.18 ms | 644.00 us | -2.61 ms | -2.69 ms | 170.00 us | 356.00 us | 3159 | 8 | 8 | 17073 | 5 | 72.22% | 67.54% | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |
| 38 | 5.15 ms | mixed | 2.23 ms | 1.71 ms | 1.21 ms | -2.15 ms | -1.13 ms | -361.00 us | -211.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 82.57% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 138 | 4.14 ms | mask_bound | 2.41 ms | 1.22 ms | 513.00 us | -1.14 ms | -1.31 ms | 135.00 us | 487.00 us | 5040 | 5 | 5 | 16328 | 3 | 54.00% | 57.11% | 2 | 1 | 18109 | 5517 | 12121 | 471 | 17305 | 13124 | 13124 | 0 | 0 | 532 | 477 |
| 3 | 3.74 ms | roi_bound | 1.03 ms | 1.09 ms | 1.62 ms | -736.00 us | 72.00 us | 259.00 us | -617.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.59% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 20 | 3.56 ms | roi_bound | 1.03 ms | 1.25 ms | 1.28 ms | -562.00 us | 71.00 us | 97.00 us | -279.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 67.63% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 199 | 3.44 ms | roi_bound | 1.03 ms | 1.11 ms | 1.29 ms | -438.00 us | 65.00 us | 241.00 us | -293.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.85% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 27 | 3.42 ms | mixed | 974.00 us | 1.41 ms | 1.03 ms | -416.00 us | 126.00 us | -60.00 us | -31.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.76% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 3.42 ms | roi_bound | 996.00 us | 1.29 ms | 1.13 ms | -415.00 us | 104.00 us | 59.00 us | -127.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.02% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 39 | 3.40 ms | mixed | 1.45 ms | 1.50 ms | 455.00 us | -404.00 us | -353.00 us | -145.00 us | 545.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 68.13% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 49 | 3.38 ms | roi_bound | 1.04 ms | 1.29 ms | 1.05 ms | -383.00 us | 55.00 us | 60.00 us | -48.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.77% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 161 | 3.38 ms | roi_bound | 990.00 us | 1.17 ms | 1.22 ms | -378.00 us | 110.00 us | 181.00 us | -218.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.70% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 117 | 3.26 ms | roi_bound | 969.00 us | 1.21 ms | 1.08 ms | -262.00 us | 131.00 us | 143.00 us | -85.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 77.05% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.26 ms | aggregate_under_stage_targets | 991.00 us | 1.34 ms | 930.00 us | -261.00 us | 109.00 us | 12.00 us | 70.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.24% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.24 ms | aggregate_under_stage_targets | 969.00 us | 1.35 ms | 925.00 us | -244.00 us | 131.00 us | 0 ns | 75.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.75% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 0 | 3.24 ms | mask_bound | 1.24 ms | 1.20 ms | 806.00 us | -239.00 us | -137.00 us | 154.00 us | 194.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.57% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 160 | 3.24 ms | roi_bound | 996.00 us | 1.20 ms | 1.04 ms | -238.00 us | 104.00 us | 154.00 us | -45.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.94% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 19 | 3.20 ms | aggregate_under_stage_targets | 1.06 ms | 1.30 ms | 838.00 us | -200.00 us | 42.00 us | 48.00 us | 162.00 us | 4210 | 9 | 9 | 26825 | 7 | 93.10% | 80.42% | 2 | 1 | 19270 | 4697 | 14125 | 448 | 18451 | 15118 | 15118 | 0 | 0 | 545 | 487 |
| 28 | 3.20 ms | ccl_bound | 970.00 us | 1.48 ms | 755.00 us | -200.00 us | 130.00 us | -125.00 us | 245.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.79% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 116 | 3.20 ms | roi_bound | 970.00 us | 1.22 ms | 1.01 ms | -198.00 us | 130.00 us | 130.00 us | -7.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 85.20% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 36 | 3.17 ms | ccl_bound | 973.00 us | 1.42 ms | 777.00 us | -175.00 us | 127.00 us | -74.00 us | 223.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.98% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 5.61 ms | mask_bound | 3.79 ms | 1.18 ms | 644.00 us | -2.61 ms | -2.69 ms | 170.00 us | 356.00 us | 3159 | 8 | 8 | 17073 | 5 | 72.22% | 67.54% | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |
| 138 | 4.14 ms | mask_bound | 2.41 ms | 1.22 ms | 513.00 us | -1.14 ms | -1.31 ms | 135.00 us | 487.00 us | 5040 | 5 | 5 | 16328 | 3 | 54.00% | 57.11% | 2 | 1 | 18109 | 5517 | 12121 | 471 | 17305 | 13124 | 13124 | 0 | 0 | 532 | 477 |
| 38 | 5.15 ms | mixed | 2.23 ms | 1.71 ms | 1.21 ms | -2.15 ms | -1.13 ms | -361.00 us | -211.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 82.57% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 3.40 ms | mixed | 1.45 ms | 1.50 ms | 455.00 us | -404.00 us | -353.00 us | -145.00 us | 545.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 68.13% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 78 | 2.88 ms | on_target | 1.30 ms | 1.07 ms | 514.00 us | 115.00 us | -202.00 us | 281.00 us | 486.00 us | 3990 | 7 | 7 | 16200 | 5 | 70.03% | 68.87% | 2 | 1 | 15185 | 4407 | 10383 | 395 | 14372 | 11246 | 11246 | 0 | 0 | 468 | 417 |
| 0 | 3.24 ms | mask_bound | 1.24 ms | 1.20 ms | 806.00 us | -239.00 us | -137.00 us | 154.00 us | 194.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.57% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 98 | 2.51 ms | on_target | 1.14 ms | 964.00 us | 402.00 us | 492.00 us | -41.00 us | 386.00 us | 598.00 us | 3295 | 6 | 6 | 14131 | 4 | 59.50% | 60.94% | 2 | 2 | 13814 | 3707 | 9708 | 399 | 12999 | 10563 | 10563 | 0 | 0 | 456 | 412 |
| 177 | 2.80 ms | on_target | 1.10 ms | 1.10 ms | 601.00 us | 199.00 us | 4.00 us | 248.00 us | 399.00 us | 3692 | 8 | 8 | 20333 | 4 | 45.58% | 51.74% | 4 | 1 | 16612 | 4234 | 11841 | 537 | 15792 | 13006 | 13006 | 0 | 0 | 628 | 542 |
| 158 | 3.04 ms | aggregate_under_stage_targets | 1.08 ms | 1.17 ms | 797.00 us | -43.00 us | 20.00 us | 185.00 us | 203.00 us | 4705 | 11 | 11 | 24990 | 6 | 56.56% | 57.96% | 5 | 0 | 17008 | 5305 | 11136 | 567 | 16191 | 12385 | 12385 | 0 | 0 | 682 | 600 |
| 43 | 2.70 ms | on_target | 1.08 ms | 1.19 ms | 442.00 us | 296.00 us | 24.00 us | 165.00 us | 558.00 us | 4305 | 5 | 5 | 11738 | 4 | 91.05% | 82.35% | 1 | 0 | 18528 | 4837 | 13210 | 481 | 17697 | 14269 | 14269 | 0 | 0 | 578 | 532 |
| 139 | 2.84 ms | on_target | 1.07 ms | 1.32 ms | 459.00 us | 156.00 us | 33.00 us | 33.00 us | 541.00 us | 5458 | 5 | 5 | 13406 | 2 | 31.64% | 29.62% | 3 | 1 | 18738 | 5967 | 12264 | 507 | 17936 | 13340 | 13340 | 0 | 0 | 569 | 509 |
| 118 | 2.78 ms | on_target | 1.06 ms | 1.38 ms | 336.00 us | 220.00 us | 36.00 us | -29.00 us | 664.00 us | 5604 | 4 | 4 | 10818 | 3 | 67.82% | 69.04% | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 57 | 2.86 ms | on_target | 1.06 ms | 1.18 ms | 618.00 us | 142.00 us | 37.00 us | 174.00 us | 382.00 us | 4514 | 7 | 7 | 16769 | 5 | 80.68% | 72.81% | 2 | 1 | 17871 | 5013 | 12373 | 485 | 17077 | 13419 | 13419 | 0 | 0 | 561 | 499 |
| 19 | 3.20 ms | aggregate_under_stage_targets | 1.06 ms | 1.30 ms | 838.00 us | -200.00 us | 42.00 us | 48.00 us | 162.00 us | 4210 | 9 | 9 | 26825 | 7 | 93.10% | 80.42% | 2 | 1 | 19270 | 4697 | 14125 | 448 | 18451 | 15118 | 15118 | 0 | 0 | 545 | 487 |
| 56 | 3.16 ms | aggregate_under_stage_targets | 1.06 ms | 1.33 ms | 765.00 us | -158.00 us | 43.00 us | 15.00 us | 235.00 us | 5157 | 10 | 10 | 20519 | 9 | 92.03% | 82.22% | 1 | 0 | 19243 | 5694 | 13058 | 491 | 18412 | 14135 | 14135 | 0 | 0 | 586 | 537 |
| 195 | 2.88 ms | on_target | 1.06 ms | 1.16 ms | 665.00 us | 116.00 us | 43.00 us | 188.00 us | 335.00 us | 4303 | 8 | 8 | 23796 | 5 | 46.98% | 58.19% | 3 | 2 | 17697 | 4852 | 12302 | 543 | 16857 | 13485 | 13485 | 0 | 0 | 640 | 549 |
| 62 | 3.00 ms | on_target | 1.05 ms | 1.16 ms | 784.00 us | 3.00 us | 45.00 us | 193.00 us | 216.00 us | 4471 | 10 | 10 | 21487 | 8 | 83.77% | 78.69% | 2 | 2 | 17764 | 4928 | 12400 | 436 | 16959 | 13341 | 13341 | 0 | 0 | 505 | 457 |
| 49 | 3.38 ms | roi_bound | 1.04 ms | 1.29 ms | 1.05 ms | -383.00 us | 55.00 us | 60.00 us | -48.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.77% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 198 | 2.90 ms | on_target | 1.04 ms | 1.06 ms | 791.00 us | 105.00 us | 55.00 us | 292.00 us | 209.00 us | 3541 | 7 | 7 | 24811 | 5 | 58.78% | 63.46% | 2 | 2 | 16095 | 4085 | 11481 | 529 | 15259 | 12639 | 12639 | 0 | 0 | 629 | 544 |
| 140 | 2.67 ms | on_target | 1.04 ms | 1.26 ms | 370.00 us | 325.00 us | 59.00 us | 88.00 us | 630.00 us | 5605 | 4 | 4 | 11681 | 3 | 60.00% | 63.78% | 1 | 1 | 18954 | 6177 | 12229 | 548 | 18182 | 13405 | 13405 | 0 | 0 | 628 | 572 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 5.15 ms | mixed | 2.23 ms | 1.71 ms | 1.21 ms | -2.15 ms | -1.13 ms | -361.00 us | -211.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 82.57% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 3.40 ms | mixed | 1.45 ms | 1.50 ms | 455.00 us | -404.00 us | -353.00 us | -145.00 us | 545.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 68.13% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.20 ms | ccl_bound | 970.00 us | 1.48 ms | 755.00 us | -200.00 us | 130.00 us | -125.00 us | 245.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.79% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.08 ms | ccl_bound | 972.00 us | 1.46 ms | 646.00 us | -81.00 us | 128.00 us | -112.00 us | 354.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.38% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 30 | 3.12 ms | ccl_bound | 966.00 us | 1.45 ms | 705.00 us | -117.00 us | 134.00 us | -96.00 us | 295.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.08% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 29 | 2.88 ms | on_target | 963.00 us | 1.44 ms | 476.00 us | 117.00 us | 137.00 us | -93.00 us | 524.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.72% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.93 ms | on_target | 970.00 us | 1.43 ms | 535.00 us | 69.00 us | 130.00 us | -75.00 us | 465.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 81.12% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 36 | 3.17 ms | ccl_bound | 973.00 us | 1.42 ms | 777.00 us | -175.00 us | 127.00 us | -74.00 us | 223.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.98% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 27 | 3.42 ms | mixed | 974.00 us | 1.41 ms | 1.03 ms | -416.00 us | 126.00 us | -60.00 us | -31.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.76% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 32 | 2.69 ms | on_target | 977.00 us | 1.39 ms | 323.00 us | 313.00 us | 123.00 us | -36.00 us | 677.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.61% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 40 | 2.95 ms | on_target | 986.00 us | 1.38 ms | 579.00 us | 49.00 us | 114.00 us | -34.00 us | 421.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.94% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 118 | 2.78 ms | on_target | 1.06 ms | 1.38 ms | 336.00 us | 220.00 us | 36.00 us | -29.00 us | 664.00 us | 5604 | 4 | 4 | 10818 | 3 | 67.82% | 69.04% | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 35 | 2.98 ms | on_target | 983.00 us | 1.38 ms | 622.00 us | 17.00 us | 117.00 us | -27.00 us | 378.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.77% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.86 ms | on_target | 971.00 us | 1.36 ms | 536.00 us | 136.00 us | 129.00 us | -6.00 us | 464.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.77% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 34 | 3.15 ms | ccl_bound | 1.00 ms | 1.36 ms | 789.00 us | -149.00 us | 97.00 us | -6.00 us | 211.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.90% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 169 | 3.24 ms | aggregate_under_stage_targets | 969.00 us | 1.35 ms | 925.00 us | -244.00 us | 131.00 us | 0 ns | 75.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.75% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 124 | 3.26 ms | aggregate_under_stage_targets | 991.00 us | 1.34 ms | 930.00 us | -261.00 us | 109.00 us | 12.00 us | 70.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.24% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 56 | 3.16 ms | aggregate_under_stage_targets | 1.06 ms | 1.33 ms | 765.00 us | -158.00 us | 43.00 us | 15.00 us | 235.00 us | 5157 | 10 | 10 | 20519 | 9 | 92.03% | 82.22% | 1 | 0 | 19243 | 5694 | 13058 | 491 | 18412 | 14135 | 14135 | 0 | 0 | 586 | 537 |
| 123 | 2.97 ms | on_target | 994.00 us | 1.33 ms | 648.00 us | 27.00 us | 106.00 us | 20.00 us | 352.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 52.62% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 120 | 2.92 ms | on_target | 998.00 us | 1.32 ms | 602.00 us | 78.00 us | 102.00 us | 29.00 us | 398.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 85.88% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.74 ms | roi_bound | 1.03 ms | 1.09 ms | 1.62 ms | -736.00 us | 72.00 us | 259.00 us | -617.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.59% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 199 | 3.44 ms | roi_bound | 1.03 ms | 1.11 ms | 1.29 ms | -438.00 us | 65.00 us | 241.00 us | -293.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.85% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 20 | 3.56 ms | roi_bound | 1.03 ms | 1.25 ms | 1.28 ms | -562.00 us | 71.00 us | 97.00 us | -279.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 67.63% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 161 | 3.38 ms | roi_bound | 990.00 us | 1.17 ms | 1.22 ms | -378.00 us | 110.00 us | 181.00 us | -218.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.70% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 5.15 ms | mixed | 2.23 ms | 1.71 ms | 1.21 ms | -2.15 ms | -1.13 ms | -361.00 us | -211.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 82.57% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 3.42 ms | roi_bound | 996.00 us | 1.29 ms | 1.13 ms | -415.00 us | 104.00 us | 59.00 us | -127.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.02% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 3.14 ms | roi_bound | 977.00 us | 1.04 ms | 1.12 ms | -140.00 us | 123.00 us | 305.00 us | -117.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 67.23% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.26 ms | roi_bound | 969.00 us | 1.21 ms | 1.08 ms | -262.00 us | 131.00 us | 143.00 us | -85.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 77.05% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 3.38 ms | roi_bound | 1.04 ms | 1.29 ms | 1.05 ms | -383.00 us | 55.00 us | 60.00 us | -48.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.77% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 3.24 ms | roi_bound | 996.00 us | 1.20 ms | 1.04 ms | -238.00 us | 104.00 us | 154.00 us | -45.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.94% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.42 ms | mixed | 974.00 us | 1.41 ms | 1.03 ms | -416.00 us | 126.00 us | -60.00 us | -31.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.76% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 116 | 3.20 ms | roi_bound | 970.00 us | 1.22 ms | 1.01 ms | -198.00 us | 130.00 us | 130.00 us | -7.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 85.20% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 150 | 2.96 ms | on_target | 966.00 us | 1.02 ms | 973.00 us | 45.00 us | 134.00 us | 334.00 us | 27.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.97% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 964.00 us | 1.13 ms | 950.00 us | -41.00 us | 136.00 us | 224.00 us | 50.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 60.73% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 163 | 3.02 ms | aggregate_under_stage_targets | 981.00 us | 1.09 ms | 948.00 us | -23.00 us | 119.00 us | 256.00 us | 52.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 82.59% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 153 | 3.12 ms | aggregate_under_stage_targets | 967.00 us | 1.21 ms | 942.00 us | -119.00 us | 133.00 us | 141.00 us | 58.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 69.10% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 159 | 3.13 ms | aggregate_under_stage_targets | 1.01 ms | 1.18 ms | 942.00 us | -133.00 us | 91.00 us | 169.00 us | 58.00 us | 4643 | 12 | 12 | 26828 | 7 | 57.62% | 58.28% | 5 | 0 | 17262 | 5303 | 11355 | 604 | 16456 | 12680 | 12680 | 0 | 0 | 721 | 660 |
| 124 | 3.26 ms | aggregate_under_stage_targets | 991.00 us | 1.34 ms | 930.00 us | -261.00 us | 109.00 us | 12.00 us | 70.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.24% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 77 | 2.92 ms | on_target | 1.01 ms | 988.00 us | 926.00 us | 76.00 us | 91.00 us | 362.00 us | 74.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 78.07% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 169 | 3.24 ms | aggregate_under_stage_targets | 969.00 us | 1.35 ms | 925.00 us | -244.00 us | 131.00 us | 0 ns | 75.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.75% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.42 ms | roi_bound | 996.00 us | 1.29 ms | 1.13 ms | -415.00 us | 104.00 us | 59.00 us | -127.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.02% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.74 ms | roi_bound | 1.03 ms | 1.09 ms | 1.62 ms | -736.00 us | 72.00 us | 259.00 us | -617.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.59% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.26 ms | roi_bound | 969.00 us | 1.21 ms | 1.08 ms | -262.00 us | 131.00 us | 143.00 us | -85.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 77.05% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.26 ms | aggregate_under_stage_targets | 991.00 us | 1.34 ms | 930.00 us | -261.00 us | 109.00 us | 12.00 us | 70.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.24% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.97 ms | on_target | 969.00 us | 1.09 ms | 910.00 us | 33.00 us | 131.00 us | 264.00 us | 90.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 65.49% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.96 ms | on_target | 979.00 us | 1.15 ms | 826.00 us | 43.00 us | 121.00 us | 199.00 us | 174.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 57.99% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.20 ms | roi_bound | 970.00 us | 1.22 ms | 1.01 ms | -198.00 us | 130.00 us | 130.00 us | -7.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 85.20% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.38 ms | roi_bound | 990.00 us | 1.17 ms | 1.22 ms | -378.00 us | 110.00 us | 181.00 us | -218.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.70% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.77 ms | on_target | 964.00 us | 1.02 ms | 784.00 us | 230.00 us | 136.00 us | 329.00 us | 216.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 63.13% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.44 ms | roi_bound | 1.03 ms | 1.11 ms | 1.29 ms | -438.00 us | 65.00 us | 241.00 us | -293.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.85% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.24 ms | roi_bound | 996.00 us | 1.20 ms | 1.04 ms | -238.00 us | 104.00 us | 154.00 us | -45.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.94% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.14 ms | roi_bound | 977.00 us | 1.04 ms | 1.12 ms | -140.00 us | 123.00 us | 305.00 us | -117.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 67.23% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 964.00 us | 1.13 ms | 950.00 us | -41.00 us | 136.00 us | 224.00 us | 50.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 60.73% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.56 ms | roi_bound | 1.03 ms | 1.25 ms | 1.28 ms | -562.00 us | 71.00 us | 97.00 us | -279.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 67.63% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.38 ms | roi_bound | 1.04 ms | 1.29 ms | 1.05 ms | -383.00 us | 55.00 us | 60.00 us | -48.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.77% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 5.15 ms | mixed | 2.23 ms | 1.71 ms | 1.21 ms | -2.15 ms | -1.13 ms | -361.00 us | -211.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 82.57% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.90 ms | on_target | 980.00 us | 1.03 ms | 889.00 us | 96.00 us | 120.00 us | 316.00 us | 111.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 86.83% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.96 ms | on_target | 966.00 us | 1.02 ms | 973.00 us | 45.00 us | 134.00 us | 334.00 us | 27.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.97% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.81 ms | on_target | 988.00 us | 1.06 ms | 764.00 us | 187.00 us | 112.00 us | 290.00 us | 236.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 51.57% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.24 ms | aggregate_under_stage_targets | 969.00 us | 1.35 ms | 925.00 us | -244.00 us | 131.00 us | 0 ns | 75.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.75% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 5.15 ms | mixed | 2.23 ms | 1.71 ms | 1.21 ms | -2.15 ms | -1.13 ms | -361.00 us | -211.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 82.57% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 3.40 ms | mixed | 1.45 ms | 1.50 ms | 455.00 us | -404.00 us | -353.00 us | -145.00 us | 545.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 68.13% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.20 ms | ccl_bound | 970.00 us | 1.48 ms | 755.00 us | -200.00 us | 130.00 us | -125.00 us | 245.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.79% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.88 ms | on_target | 963.00 us | 1.44 ms | 476.00 us | 117.00 us | 137.00 us | -93.00 us | 524.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.72% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.08 ms | ccl_bound | 972.00 us | 1.46 ms | 646.00 us | -81.00 us | 128.00 us | -112.00 us | 354.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.38% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.93 ms | on_target | 970.00 us | 1.43 ms | 535.00 us | 69.00 us | 130.00 us | -75.00 us | 465.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 81.12% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.24 ms | aggregate_under_stage_targets | 969.00 us | 1.35 ms | 925.00 us | -244.00 us | 131.00 us | 0 ns | 75.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.75% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.12 ms | ccl_bound | 966.00 us | 1.45 ms | 705.00 us | -117.00 us | 134.00 us | -96.00 us | 295.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.08% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.95 ms | on_target | 986.00 us | 1.38 ms | 579.00 us | 49.00 us | 114.00 us | -34.00 us | 421.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.94% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.26 ms | aggregate_under_stage_targets | 991.00 us | 1.34 ms | 930.00 us | -261.00 us | 109.00 us | 12.00 us | 70.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.24% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.11 ms | aggregate_under_stage_targets | 970.00 us | 1.32 ms | 820.00 us | -107.00 us | 130.00 us | 33.00 us | 180.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.82% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.69 ms | on_target | 977.00 us | 1.39 ms | 323.00 us | 313.00 us | 123.00 us | -36.00 us | 677.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.61% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.97 ms | on_target | 994.00 us | 1.33 ms | 648.00 us | 27.00 us | 106.00 us | 20.00 us | 352.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 52.62% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.88 ms | on_target | 975.00 us | 1.29 ms | 613.00 us | 119.00 us | 125.00 us | 58.00 us | 387.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 55.30% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.42 ms | mixed | 974.00 us | 1.41 ms | 1.03 ms | -416.00 us | 126.00 us | -60.00 us | -31.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.76% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.17 ms | ccl_bound | 973.00 us | 1.42 ms | 777.00 us | -175.00 us | 127.00 us | -74.00 us | 223.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.98% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.06 ms | aggregate_under_stage_targets | 967.00 us | 1.26 ms | 827.00 us | -57.00 us | 133.00 us | 89.00 us | 173.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 70.61% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.92 ms | on_target | 998.00 us | 1.32 ms | 602.00 us | 78.00 us | 102.00 us | 29.00 us | 398.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 85.88% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 2.98 ms | on_target | 983.00 us | 1.38 ms | 622.00 us | 17.00 us | 117.00 us | -27.00 us | 378.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.77% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.86 ms | on_target | 971.00 us | 1.36 ms | 536.00 us | 136.00 us | 129.00 us | -6.00 us | 464.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.77% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 5.15 ms | mixed | 2.23 ms | 1.71 ms | 1.21 ms | -2.15 ms | -1.13 ms | -361.00 us | -211.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 82.57% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 3.40 ms | mixed | 1.45 ms | 1.50 ms | 455.00 us | -404.00 us | -353.00 us | -145.00 us | 545.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 68.13% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.20 ms | ccl_bound | 970.00 us | 1.48 ms | 755.00 us | -200.00 us | 130.00 us | -125.00 us | 245.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.79% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.08 ms | ccl_bound | 972.00 us | 1.46 ms | 646.00 us | -81.00 us | 128.00 us | -112.00 us | 354.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.38% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.88 ms | on_target | 963.00 us | 1.44 ms | 476.00 us | 117.00 us | 137.00 us | -93.00 us | 524.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.72% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.93 ms | on_target | 970.00 us | 1.43 ms | 535.00 us | 69.00 us | 130.00 us | -75.00 us | 465.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 81.12% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.12 ms | ccl_bound | 966.00 us | 1.45 ms | 705.00 us | -117.00 us | 134.00 us | -96.00 us | 295.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.08% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.42 ms | mixed | 974.00 us | 1.41 ms | 1.03 ms | -416.00 us | 126.00 us | -60.00 us | -31.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.76% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 2.98 ms | on_target | 983.00 us | 1.38 ms | 622.00 us | 17.00 us | 117.00 us | -27.00 us | 378.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.77% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.69 ms | on_target | 977.00 us | 1.39 ms | 323.00 us | 313.00 us | 123.00 us | -36.00 us | 677.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.61% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.17 ms | ccl_bound | 973.00 us | 1.42 ms | 777.00 us | -175.00 us | 127.00 us | -74.00 us | 223.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.98% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.15 ms | ccl_bound | 1.00 ms | 1.36 ms | 789.00 us | -149.00 us | 97.00 us | -6.00 us | 211.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.90% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.86 ms | on_target | 971.00 us | 1.36 ms | 536.00 us | 136.00 us | 129.00 us | -6.00 us | 464.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.77% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.95 ms | on_target | 986.00 us | 1.38 ms | 579.00 us | 49.00 us | 114.00 us | -34.00 us | 421.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.94% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.26 ms | aggregate_under_stage_targets | 991.00 us | 1.34 ms | 930.00 us | -261.00 us | 109.00 us | 12.00 us | 70.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.24% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.24 ms | aggregate_under_stage_targets | 969.00 us | 1.35 ms | 925.00 us | -244.00 us | 131.00 us | 0 ns | 75.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.75% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.97 ms | on_target | 994.00 us | 1.33 ms | 648.00 us | 27.00 us | 106.00 us | 20.00 us | 352.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 52.62% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.79 ms | on_target | 994.00 us | 1.30 ms | 499.00 us | 205.00 us | 106.00 us | 49.00 us | 501.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.34% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.92 ms | on_target | 998.00 us | 1.32 ms | 602.00 us | 78.00 us | 102.00 us | 29.00 us | 398.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 85.88% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.86 ms | on_target | 970.00 us | 1.29 ms | 596.00 us | 144.00 us | 130.00 us | 60.00 us | 404.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 71.30% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

