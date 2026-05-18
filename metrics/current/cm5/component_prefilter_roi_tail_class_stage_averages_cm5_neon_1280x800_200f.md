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
| estimated_total | 2.78 ms | 2.77 ms | 3.27 ms | 3.98 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 991.70 us | 1.13 ms | 1.46 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.14 ms | 1.12 ms | 1.38 ms | 1.67 ms |
| run_length_ccl_scan | 1.11 ms | 1.10 ms | 1.34 ms | 1.63 ms |
| run_length_ccl_finalize | 25.98 us | 25.57 us | 35.00 us | 42.83 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 25.98 us | 25.57 us | 35.00 us | 42.83 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 628.25 us | 611.09 us | 1.05 ms | 1.79 ms |
| roi_decode | 10.29 us | 9.81 us | 19.22 us | 28.63 us |
| roi_prefilter_candidate_decode_total | 639.06 us | 624.18 us | 1.06 ms | 1.80 ms |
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
| > 2.50 ms | 167 |
| > 3.00 ms | 40 |
| > 3.50 ms | 3 |
| > 4.00 ms | 0 |
| real max | 3.98 ms |
| diagnostic max without single slowest frame | 3.89 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 6 |
| ccl_bound | 4 |
| roi_bound | 10 |
| mixed | 2 |
| aggregate_under_stage_targets | 18 |
| total | 40 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 6 |
| ccl | 4 |
| roi | 10 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 18 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 40 |
| avg_zero_quad_area_share | 75.86% |
| avg_zero_quad_time_share | 70.22% |
| frames_zero_quad_area_ge_75pct | 24 |
| frames_zero_quad_time_ge_75pct | 18 |
| avg_zero_quad_rois | 7.60 |

| ROI Tail Class | Over-3ms Frames |
| --- | ---: |
| high_zero_quad | 15 |
| large_area | 3 |
| mixed_high_zero_quad_large_area | 3 |
| mixed_or_moderate | 19 |

| ROI Tail Class | mask_bound | ccl_bound | roi_bound | mixed | aggregate_under_stage_targets |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 3 | 3 | 2 | 2 | 5 |
| large_area | 0 | 0 | 1 | 0 | 2 |
| mixed_high_zero_quad_large_area | 0 | 0 | 2 | 0 | 1 |
| mixed_or_moderate | 3 | 1 | 5 | 0 | 10 |

| ROI Tail Class | Frames | Avg Total | Avg Mask | Avg CCL | Avg ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 15 | 3.22 ms | 1.06 ms | 1.26 ms | 895.00 us |
| large_area | 3 | 3.23 ms | 987.00 us | 1.24 ms | 1.00 ms |
| mixed_high_zero_quad_large_area | 3 | 3.47 ms | 1.01 ms | 1.18 ms | 1.28 ms |
| mixed_or_moderate | 19 | 3.17 ms | 1.05 ms | 1.21 ms | 908.00 us |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 6 | 9.33 | 25962.00 | 34474 | 157 | 7.17 | 80.45% | 73.56% | 85.50% | 7 | 3 |
| ccl_bound | 4 | 9.75 | 19184.50 | 21632 | 36 | 8.50 | 91.95% | 81.15% | 88.30% | 30 | 3 |
| roi_bound | 10 | 10.40 | 39773.50 | 57681 | 121 | 7.90 | 72.07% | 66.31% | 83.38% | 49 | 4 |
| mixed | 2 | 13.50 | 29478.50 | 30351 | 38 | 11.50 | 92.04% | 82.81% | 83.71% | 38 | 2 |
| aggregate_under_stage_targets | 18 | 9.72 | 28487.50 | 44015 | 124 | 6.94 | 71.06% | 67.46% | 84.35% | 116 | 6 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound max_area | mixed_or_moderate | 157 | 3.24 ms | 1.17 ms | 1.13 ms | 939.00 us | 16723 | 29.73% | 67.46% | 2.79% | 12 | 34474 | 12 | 34474 | 11520 | 7 | 65.89% | 59.63% | 4482 |
| mask_bound max_zero_quad_time | high_zero_quad | 7 | 3.30 ms | 1.38 ms | 1.05 ms | 876.00 us | 16830 | 19.76% | 77.62% | 2.60% | 10 | 30125 | 10 | 30125 | 13260 | 10 | 100.00% | 85.50% | 2854 |
| ccl_bound max_area | high_zero_quad | 36 | 3.18 ms | 1.03 ms | 1.38 ms | 775.00 us | 21869 | 28.91% | 68.73% | 2.35% | 11 | 21632 | 11 | 21632 | 3081 | 10 | 93.55% | 80.90% | 5786 |
| ccl_bound max_zero_quad_time | high_zero_quad | 30 | 3.10 ms | 982.00 us | 1.41 ms | 701.00 us | 22296 | 30.74% | 66.91% | 2.34% | 8 | 17452 | 8 | 17452 | 3420 | 8 | 100.00% | 88.30% | 6244 |
| roi_bound max_area | large_area | 121 | 3.40 ms | 974.00 us | 1.29 ms | 1.13 ms | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 6 | 88.21% | 72.78% | 5549 |
| roi_bound max_zero_quad_time | high_zero_quad | 49 | 3.33 ms | 977.00 us | 1.30 ms | 1.05 ms | 20388 | 28.40% | 69.14% | 2.44% | 11 | 30573 | 11 | 30573 | 5056 | 9 | 91.53% | 83.38% | 5247 |
| mixed max_area | high_zero_quad | 38 | 3.89 ms | 1.00 ms | 1.67 ms | 1.21 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 83.71% | 7905 |
| aggregate_under_stage_targets max_area | large_area | 124 | 3.27 ms | 987.00 us | 1.33 ms | 949.00 us | 20882 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 2 | 11.90% | 19.07% | 6118 |
| aggregate_under_stage_targets max_zero_quad_time | mixed_high_zero_quad_large_area | 116 | 3.17 ms | 985.00 us | 1.22 ms | 959.00 us | 18987 | 29.55% | 67.74% | 2.70% | 6 | 40701 | 6 | 40701 | 28270 | 6 | 100.00% | 84.35% | 5045 |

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
| total | 3 | 3.98 ms | 1.08 ms | 1.11 ms | 1.79 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 82.05% | 2748 |
| ccl | 38 | 3.89 ms | 1.00 ms | 1.67 ms | 1.21 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 83.71% | 7905 |
| roi | 3 | 3.98 ms | 1.08 ms | 1.11 ms | 1.79 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 82.05% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.98 ms | 1.11 ms | 1.79 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.89 ms | 1.67 ms | 1.21 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.98 ms | 1.11 ms | 1.79 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.98 ms | 1.08 ms | 1.11 ms | 1.79 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 82.05% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 20 | 3.53 ms | 1.07 ms | 1.22 ms | 1.24 ms | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 70.90% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 161 | 3.33 ms | 980.00 us | 1.14 ms | 1.21 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 41.54% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.21 ms | 980.00 us | 1.04 ms | 1.19 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 76.42% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.14 ms | 994.00 us | 1.04 ms | 1.10 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 66.63% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 150 | 3.01 ms | 995.00 us | 1.00 ms | 1.01 ms | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 74.37% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.79 ms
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
- roi_time: 1.79 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 433.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 24.20% | 25.59% |
| 2 | 392.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 21.91% | 31.60% |
| 3 | 114.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.37% | 7.12% |
| 4 | 90.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.03% | 5.47% |
| 5 | 86.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 4.80% | 5.21% |
| 6 | 65.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.63% | 4.01% |
| 7 | 62.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.46% | 4.05% |
| 8 | 60.00 us | 1974 | 415 | 21.02% | 92 | 372 | 2 | 40 | 0 | 3.35% | 3.81% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 71.85 ms | 81.52% | 367 | 16.29 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 88.14 ms | 64.00 us | 28 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.15 ms | 63.23% | 72 | 5.90 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 16.05 ms | 119.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.34 ms | 71.02% | 2 | 953.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.29 ms | 411.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 487.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 442.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.52% | 1.10% |
| 3 | 433.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.51% | 1.61% |
| 4 | 416.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 2.10% |
| 5 | 392.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.57% |
| 6 | 363.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.43% | 3.00% |
| 7 | 341.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.40% |
| 8 | 305.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.36% | 3.76% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.98 ms | 1.79 ms | 1.47 ms | 82.05% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 3.89 ms | 1.21 ms | 1.01 ms | 83.71% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 3.21 ms | 1.19 ms | 911.00 us | 76.42% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 20 | 3.53 ms | 1.24 ms | 882.00 us | 70.90% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 5 | 49 | 3.33 ms | 1.05 ms | 878.00 us | 83.38% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 6 | 27 | 3.41 ms | 1.02 ms | 838.00 us | 81.91% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 117 | 3.27 ms | 1.09 ms | 832.00 us | 76.40% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 8 | 121 | 3.40 ms | 1.13 ms | 821.00 us | 72.78% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 116 | 3.17 ms | 959.00 us | 809.00 us | 84.35% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 163 | 3.05 ms | 945.00 us | 775.00 us | 82.01% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 11 | 9 | 2.94 ms | 888.00 us | 757.00 us | 85.24% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |
| 12 | 70 | 3.00 ms | 900.00 us | 751.00 us | 83.44% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.47 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 1.01 ms | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 911.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 20 | 882.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 5 | 49 | 878.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 6 | 27 | 838.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 117 | 832.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 8 | 121 | 821.00 us | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.61 ms | 213.00 us | 83.00 us | 495.00 us |
| 4-7 | 125 | 672 | 1751330 | 53.65 ms | 429.00 us | 79.00 us | 832.00 us |
| 8-11 | 29 | 259 | 639834 | 20.23 ms | 697.00 us | 78.00 us | 1.47 ms |
| 12+ | 1 | 12 | 26041 | 838.00 us | 838.00 us | 69.00 us | 838.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 39.95 us | 36.00 us | 69.00 us | 243.00 us | 42.26 ms |
| background_clear | 1 ns | 0 ns | 0 ns | 1.00 us | 2.00 us |
| background_scan | 39.59 us | 36.00 us | 68.00 us | 243.00 us | 41.89 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 33.14 us | 30.00 us | 55.00 us | 229.00 us | 35.06 ms |
| quad_filter | 3.04 us | 3.00 us | 5.00 us | 26.00 us | 3.22 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2812 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 3.27 ms | 268.00 us | 987.00 us | 1.33 ms | 949.00 us | 113.00 us | 18.00 us | 51.00 us | 20882 | 8 | 44015 |
| 169 | 3.27 ms | 266.00 us | 987.00 us | 1.34 ms | 933.00 us | 113.00 us | 5.00 us | 67.00 us | 20835 | 12 | 29067 |
| 165 | 3.18 ms | 176.00 us | 1.09 ms | 1.10 ms | 986.00 us | 14.00 us | 247.00 us | 14.00 us | 15847 | 11 | 27423 |
| 116 | 3.17 ms | 166.00 us | 985.00 us | 1.22 ms | 959.00 us | 115.00 us | 129.00 us | 41.00 us | 18987 | 6 | 40701 |
| 153 | 3.14 ms | 140.00 us | 982.00 us | 1.21 ms | 948.00 us | 118.00 us | 141.00 us | 52.00 us | 18634 | 11 | 28666 |
| 34 | 3.13 ms | 132.00 us | 991.00 us | 1.35 ms | 791.00 us | 109.00 us | 1.00 us | 209.00 us | 21715 | 8 | 22403 |
| 168 | 3.13 ms | 130.00 us | 988.00 us | 1.31 ms | 826.00 us | 112.00 us | 36.00 us | 174.00 us | 20310 | 10 | 25278 |
| 19 | 3.12 ms | 115.00 us | 1.08 ms | 1.20 ms | 835.00 us | 22.00 us | 149.00 us | 165.00 us | 19270 | 9 | 26825 |
| 45 | 3.11 ms | 107.00 us | 991.00 us | 1.25 ms | 869.00 us | 109.00 us | 104.00 us | 131.00 us | 19890 | 11 | 24303 |
| 171 | 3.08 ms | 77.00 us | 981.00 us | 1.26 ms | 839.00 us | 119.00 us | 94.00 us | 161.00 us | 19474 | 9 | 23900 |
| 167 | 3.06 ms | 62.00 us | 998.00 us | 1.23 ms | 831.00 us | 102.00 us | 117.00 us | 169.00 us | 18612 | 11 | 23963 |
| 155 | 3.06 ms | 56.00 us | 993.00 us | 1.22 ms | 847.00 us | 107.00 us | 135.00 us | 153.00 us | 18632 | 10 | 27279 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 4 | 216.82 | 975 |
| mask_excess_over_stage_target_us | 0 | 27.57 | 358 |
| ccl_excess_over_stage_target_us | 0 | 16.73 | 322 |
| roi_excess_over_stage_target_us | 0 | 52.40 | 789 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 12 |
| ccl | 13 |
| roi | 15 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.98 ms | roi_bound | 1.08 ms | 1.11 ms | 1.79 ms | -975.00 us | 22.00 us | 242.00 us | -789.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.05% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 38 | 3.89 ms | mixed | 1.00 ms | 1.67 ms | 1.21 ms | -886.00 us | 97.00 us | -322.00 us | -210.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.71% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 3.53 ms | roi_bound | 1.07 ms | 1.22 ms | 1.24 ms | -534.00 us | 31.00 us | 131.00 us | -244.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.90% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 27 | 3.41 ms | mixed | 994.00 us | 1.39 ms | 1.02 ms | -412.00 us | 106.00 us | -44.00 us | -23.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.91% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 3.40 ms | roi_bound | 974.00 us | 1.29 ms | 1.13 ms | -398.00 us | 126.00 us | 55.00 us | -128.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.78% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 112 | 3.38 ms | mask_bound | 1.46 ms | 1.28 ms | 641.00 us | -382.00 us | -358.00 us | 67.00 us | 359.00 us | 5611 | 5 | 5 | 22176 | 3 | 70.93% | 70.82% | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 161 | 3.33 ms | roi_bound | 980.00 us | 1.14 ms | 1.21 ms | -329.00 us | 120.00 us | 215.00 us | -213.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.54% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 49 | 3.33 ms | roi_bound | 977.00 us | 1.30 ms | 1.05 ms | -328.00 us | 123.00 us | 53.00 us | -53.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.38% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 7 | 3.30 ms | mask_bound | 1.38 ms | 1.05 ms | 876.00 us | -299.00 us | -276.00 us | 304.00 us | 124.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 85.50% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 117 | 3.27 ms | roi_bound | 984.00 us | 1.20 ms | 1.09 ms | -273.00 us | 116.00 us | 151.00 us | -89.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.40% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 987.00 us | 1.33 ms | 949.00 us | -268.00 us | 113.00 us | 18.00 us | 51.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.07% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 987.00 us | 1.34 ms | 933.00 us | -266.00 us | 113.00 us | 5.00 us | 67.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.69% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 55 | 3.25 ms | mask_bound | 1.32 ms | 1.29 ms | 640.00 us | -255.00 us | -218.00 us | 55.00 us | 360.00 us | 5482 | 9 | 9 | 18187 | 7 | 83.48% | 76.09% | 2 | 1 | 19908 | 6051 | 13352 | 505 | 19083 | 14469 | 14469 | 0 | 0 | 612 | 569 |
| 0 | 3.24 ms | mask_bound | 1.25 ms | 1.20 ms | 786.00 us | -239.00 us | -150.00 us | 148.00 us | 214.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.91% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 157 | 3.24 ms | mask_bound | 1.17 ms | 1.13 ms | 939.00 us | -236.00 us | -69.00 us | 223.00 us | 61.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.63% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 28 | 3.22 ms | ccl_bound | 1.00 ms | 1.46 ms | 755.00 us | -222.00 us | 96.00 us | -112.00 us | 245.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.52% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 199 | 3.21 ms | roi_bound | 980.00 us | 1.04 ms | 1.19 ms | -210.00 us | 120.00 us | 313.00 us | -192.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.42% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 36 | 3.18 ms | ccl_bound | 1.03 ms | 1.38 ms | 775.00 us | -179.00 us | 74.00 us | -27.00 us | 225.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 80.90% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 160 | 3.18 ms | roi_bound | 978.00 us | 1.15 ms | 1.04 ms | -177.00 us | 122.00 us | 197.00 us | -45.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.66% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 165 | 3.18 ms | aggregate_under_stage_targets | 1.09 ms | 1.10 ms | 986.00 us | -176.00 us | 14.00 us | 247.00 us | 14.00 us | 4035 | 11 | 11 | 27423 | 7 | 65.87% | 63.69% | 4 | 2 | 15847 | 4556 | 10787 | 504 | 15028 | 11882 | 11882 | 0 | 0 | 591 | 521 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 112 | 3.38 ms | mask_bound | 1.46 ms | 1.28 ms | 641.00 us | -382.00 us | -358.00 us | 67.00 us | 359.00 us | 5611 | 5 | 5 | 22176 | 3 | 70.93% | 70.82% | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 7 | 3.30 ms | mask_bound | 1.38 ms | 1.05 ms | 876.00 us | -299.00 us | -276.00 us | 304.00 us | 124.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 85.50% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 55 | 3.25 ms | mask_bound | 1.32 ms | 1.29 ms | 640.00 us | -255.00 us | -218.00 us | 55.00 us | 360.00 us | 5482 | 9 | 9 | 18187 | 7 | 83.48% | 76.09% | 2 | 1 | 19908 | 6051 | 13352 | 505 | 19083 | 14469 | 14469 | 0 | 0 | 612 | 569 |
| 0 | 3.24 ms | mask_bound | 1.25 ms | 1.20 ms | 786.00 us | -239.00 us | -150.00 us | 148.00 us | 214.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.91% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 80 | 2.61 ms | on_target | 1.19 ms | 1.11 ms | 303.00 us | 392.00 us | -94.00 us | 239.00 us | 697.00 us | 4750 | 4 | 4 | 10333 | 2 | 53.02% | 57.75% | 2 | 1 | 16609 | 5184 | 11019 | 406 | 15796 | 11904 | 11904 | 0 | 0 | 479 | 434 |
| 157 | 3.24 ms | mask_bound | 1.17 ms | 1.13 ms | 939.00 us | -236.00 us | -69.00 us | 223.00 us | 61.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.63% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 2 | 2.71 ms | on_target | 1.15 ms | 1.10 ms | 457.00 us | 291.00 us | -47.00 us | 246.00 us | 543.00 us | 2968 | 6 | 6 | 12247 | 4 | 85.60% | 78.55% | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |
| 129 | 2.93 ms | on_target | 1.14 ms | 1.15 ms | 635.00 us | 70.00 us | -41.00 us | 196.00 us | 365.00 us | 3975 | 8 | 8 | 19659 | 5 | 58.85% | 64.25% | 3 | 2 | 16175 | 4483 | 11198 | 494 | 15348 | 12265 | 12265 | 0 | 0 | 573 | 508 |
| 93 | 2.59 ms | on_target | 1.14 ms | 1.19 ms | 263.00 us | 406.00 us | -40.00 us | 159.00 us | 737.00 us | 5188 | 4 | 4 | 10258 | 1 | 18.16% | 19.77% | 3 | 2 | 18169 | 5662 | 12065 | 442 | 17343 | 13012 | 13012 | 0 | 0 | 505 | 474 |
| 164 | 3.12 ms | mask_bound | 1.13 ms | 1.07 ms | 912.00 us | -116.00 us | -32.00 us | 280.00 us | 88.00 us | 4197 | 11 | 11 | 28866 | 9 | 81.06% | 75.43% | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |
| 73 | 2.56 ms | on_target | 1.13 ms | 1.07 ms | 357.00 us | 445.00 us | -29.00 us | 282.00 us | 643.00 us | 3700 | 5 | 5 | 10203 | 4 | 77.88% | 72.54% | 1 | 0 | 15085 | 4136 | 10537 | 412 | 14298 | 11424 | 11424 | 0 | 0 | 475 | 436 |
| 91 | 2.56 ms | on_target | 1.12 ms | 1.14 ms | 291.00 us | 443.00 us | -23.00 us | 207.00 us | 709.00 us | 4830 | 4 | 4 | 9908 | 2 | 55.65% | 49.82% | 2 | 1 | 17386 | 5258 | 11722 | 406 | 16554 | 12596 | 12596 | 0 | 0 | 468 | 428 |
| 165 | 3.18 ms | aggregate_under_stage_targets | 1.09 ms | 1.10 ms | 986.00 us | -176.00 us | 14.00 us | 247.00 us | 14.00 us | 4035 | 11 | 11 | 27423 | 7 | 65.87% | 63.69% | 4 | 2 | 15847 | 4556 | 10787 | 504 | 15028 | 11882 | 11882 | 0 | 0 | 591 | 521 |
| 3 | 3.98 ms | roi_bound | 1.08 ms | 1.11 ms | 1.79 ms | -975.00 us | 22.00 us | 242.00 us | -789.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.05% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 19 | 3.12 ms | aggregate_under_stage_targets | 1.08 ms | 1.20 ms | 835.00 us | -115.00 us | 22.00 us | 149.00 us | 165.00 us | 4210 | 9 | 9 | 26825 | 7 | 93.10% | 80.35% | 2 | 1 | 19270 | 4697 | 14125 | 448 | 18451 | 15118 | 15118 | 0 | 0 | 545 | 487 |
| 147 | 2.70 ms | on_target | 1.07 ms | 1.07 ms | 559.00 us | 299.00 us | 25.00 us | 284.00 us | 441.00 us | 3855 | 8 | 8 | 18767 | 6 | 63.83% | 62.96% | 2 | 2 | 15472 | 4431 | 10468 | 573 | 14661 | 11696 | 11696 | 0 | 0 | 655 | 576 |
| 20 | 3.53 ms | roi_bound | 1.07 ms | 1.22 ms | 1.24 ms | -534.00 us | 31.00 us | 131.00 us | -244.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.90% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 22 | 2.77 ms | on_target | 1.06 ms | 1.11 ms | 595.00 us | 234.00 us | 41.00 us | 238.00 us | 405.00 us | 3582 | 7 | 7 | 16498 | 7 | 100.00% | 87.56% | 0 | 0 | 17497 | 4163 | 12820 | 514 | 16695 | 13967 | 13967 | 0 | 0 | 633 | 581 |
| 37 | 3.16 ms | ccl_bound | 1.04 ms | 1.45 ms | 669.00 us | -160.00 us | 63.00 us | -102.00 us | 331.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.88% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 128 | 2.58 ms | on_target | 1.04 ms | 1.08 ms | 462.00 us | 419.00 us | 64.00 us | 268.00 us | 538.00 us | 4123 | 5 | 5 | 14079 | 4 | 73.15% | 72.07% | 1 | 1 | 16119 | 4606 | 11055 | 458 | 15301 | 12055 | 12055 | 0 | 0 | 542 | 483 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.89 ms | mixed | 1.00 ms | 1.67 ms | 1.21 ms | -886.00 us | 97.00 us | -322.00 us | -210.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.71% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.91 ms | on_target | 1.01 ms | 1.49 ms | 415.00 us | 87.00 us | 92.00 us | -139.00 us | 585.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.50% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.22 ms | ccl_bound | 1.00 ms | 1.46 ms | 755.00 us | -222.00 us | 96.00 us | -112.00 us | 245.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.52% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.16 ms | ccl_bound | 1.04 ms | 1.45 ms | 669.00 us | -160.00 us | 63.00 us | -102.00 us | 331.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.88% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.95 ms | on_target | 987.00 us | 1.44 ms | 525.00 us | 52.00 us | 113.00 us | -86.00 us | 475.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.57% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 2.92 ms | on_target | 1.01 ms | 1.43 ms | 477.00 us | 82.00 us | 91.00 us | -80.00 us | 523.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.13% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 30 | 3.10 ms | ccl_bound | 982.00 us | 1.41 ms | 701.00 us | -96.00 us | 118.00 us | -62.00 us | 299.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.30% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 32 | 2.73 ms | on_target | 995.00 us | 1.40 ms | 327.00 us | 275.00 us | 105.00 us | -52.00 us | 673.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.15% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 27 | 3.41 ms | mixed | 994.00 us | 1.39 ms | 1.02 ms | -412.00 us | 106.00 us | -44.00 us | -23.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.91% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.18 ms | ccl_bound | 1.03 ms | 1.38 ms | 775.00 us | -179.00 us | 74.00 us | -27.00 us | 225.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 80.90% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 35 | 2.98 ms | on_target | 984.00 us | 1.38 ms | 625.00 us | 15.00 us | 116.00 us | -26.00 us | 375.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.72% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 40 | 2.94 ms | on_target | 991.00 us | 1.38 ms | 574.00 us | 58.00 us | 109.00 us | -26.00 us | 426.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.03% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 33 | 2.88 ms | on_target | 982.00 us | 1.35 ms | 549.00 us | 117.00 us | 118.00 us | -1.00 us | 451.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.94% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 34 | 3.13 ms | aggregate_under_stage_targets | 991.00 us | 1.35 ms | 791.00 us | -132.00 us | 109.00 us | 1.00 us | 209.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.73% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 987.00 us | 1.34 ms | 933.00 us | -266.00 us | 113.00 us | 5.00 us | 67.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.69% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.89 ms | on_target | 980.00 us | 1.34 ms | 572.00 us | 107.00 us | 120.00 us | 10.00 us | 428.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.26% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 987.00 us | 1.33 ms | 949.00 us | -268.00 us | 113.00 us | 18.00 us | 51.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.07% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 111 | 2.94 ms | on_target | 1.00 ms | 1.32 ms | 613.00 us | 65.00 us | 96.00 us | 33.00 us | 387.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 70.30% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |
| 168 | 3.13 ms | aggregate_under_stage_targets | 988.00 us | 1.31 ms | 826.00 us | -130.00 us | 112.00 us | 36.00 us | 174.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.10% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 50 | 2.79 ms | on_target | 983.00 us | 1.31 ms | 498.00 us | 208.00 us | 117.00 us | 39.00 us | 502.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.29% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.98 ms | roi_bound | 1.08 ms | 1.11 ms | 1.79 ms | -975.00 us | 22.00 us | 242.00 us | -789.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.05% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 20 | 3.53 ms | roi_bound | 1.07 ms | 1.22 ms | 1.24 ms | -534.00 us | 31.00 us | 131.00 us | -244.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.90% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 161 | 3.33 ms | roi_bound | 980.00 us | 1.14 ms | 1.21 ms | -329.00 us | 120.00 us | 215.00 us | -213.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.54% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 3.89 ms | mixed | 1.00 ms | 1.67 ms | 1.21 ms | -886.00 us | 97.00 us | -322.00 us | -210.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.71% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 199 | 3.21 ms | roi_bound | 980.00 us | 1.04 ms | 1.19 ms | -210.00 us | 120.00 us | 313.00 us | -192.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.42% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 121 | 3.40 ms | roi_bound | 974.00 us | 1.29 ms | 1.13 ms | -398.00 us | 126.00 us | 55.00 us | -128.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.78% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 3.14 ms | roi_bound | 994.00 us | 1.04 ms | 1.10 ms | -136.00 us | 106.00 us | 312.00 us | -103.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.63% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.27 ms | roi_bound | 984.00 us | 1.20 ms | 1.09 ms | -273.00 us | 116.00 us | 151.00 us | -89.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.40% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 3.33 ms | roi_bound | 977.00 us | 1.30 ms | 1.05 ms | -328.00 us | 123.00 us | 53.00 us | -53.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.38% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 3.18 ms | roi_bound | 978.00 us | 1.15 ms | 1.04 ms | -177.00 us | 122.00 us | 197.00 us | -45.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.66% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.41 ms | mixed | 994.00 us | 1.39 ms | 1.02 ms | -412.00 us | 106.00 us | -44.00 us | -23.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.91% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 3.01 ms | roi_bound | 995.00 us | 1.00 ms | 1.01 ms | -6.00 us | 105.00 us | 347.00 us | -7.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 74.37% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 165 | 3.18 ms | aggregate_under_stage_targets | 1.09 ms | 1.10 ms | 986.00 us | -176.00 us | 14.00 us | 247.00 us | 14.00 us | 4035 | 11 | 11 | 27423 | 7 | 65.87% | 63.69% | 4 | 2 | 15847 | 4556 | 10787 | 504 | 15028 | 11882 | 11882 | 0 | 0 | 591 | 521 |
| 116 | 3.17 ms | aggregate_under_stage_targets | 985.00 us | 1.22 ms | 959.00 us | -166.00 us | 115.00 us | 129.00 us | 41.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.35% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 987.00 us | 1.33 ms | 949.00 us | -268.00 us | 113.00 us | 18.00 us | 51.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.07% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 153 | 3.14 ms | aggregate_under_stage_targets | 982.00 us | 1.21 ms | 948.00 us | -140.00 us | 118.00 us | 141.00 us | 52.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.67% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 163 | 3.05 ms | aggregate_under_stage_targets | 1.02 ms | 1.09 ms | 945.00 us | -52.00 us | 83.00 us | 261.00 us | 55.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 82.01% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 157 | 3.24 ms | mask_bound | 1.17 ms | 1.13 ms | 939.00 us | -236.00 us | -69.00 us | 223.00 us | 61.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.63% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 987.00 us | 1.34 ms | 933.00 us | -266.00 us | 113.00 us | 5.00 us | 67.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.69% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 77 | 2.89 ms | on_target | 991.00 us | 975.00 us | 926.00 us | 107.00 us | 109.00 us | 375.00 us | 74.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 78.72% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.40 ms | roi_bound | 974.00 us | 1.29 ms | 1.13 ms | -398.00 us | 126.00 us | 55.00 us | -128.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.78% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.98 ms | roi_bound | 1.08 ms | 1.11 ms | 1.79 ms | -975.00 us | 22.00 us | 242.00 us | -789.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.05% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.27 ms | roi_bound | 984.00 us | 1.20 ms | 1.09 ms | -273.00 us | 116.00 us | 151.00 us | -89.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.40% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 987.00 us | 1.33 ms | 949.00 us | -268.00 us | 113.00 us | 18.00 us | 51.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.07% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 3.02 ms | aggregate_under_stage_targets | 1.00 ms | 1.09 ms | 926.00 us | -21.00 us | 99.00 us | 257.00 us | 74.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 64.47% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.95 ms | on_target | 982.00 us | 1.14 ms | 832.00 us | 47.00 us | 118.00 us | 212.00 us | 168.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 57.45% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.17 ms | aggregate_under_stage_targets | 985.00 us | 1.22 ms | 959.00 us | -166.00 us | 115.00 us | 129.00 us | 41.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.35% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.33 ms | roi_bound | 980.00 us | 1.14 ms | 1.21 ms | -329.00 us | 120.00 us | 215.00 us | -213.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.54% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.84 ms | on_target | 1.01 ms | 1.03 ms | 796.00 us | 162.00 us | 86.00 us | 323.00 us | 204.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 62.18% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.21 ms | roi_bound | 980.00 us | 1.04 ms | 1.19 ms | -210.00 us | 120.00 us | 313.00 us | -192.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.42% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.18 ms | roi_bound | 978.00 us | 1.15 ms | 1.04 ms | -177.00 us | 122.00 us | 197.00 us | -45.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.66% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.14 ms | roi_bound | 994.00 us | 1.04 ms | 1.10 ms | -136.00 us | 106.00 us | 312.00 us | -103.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.63% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.24 ms | mask_bound | 1.17 ms | 1.13 ms | 939.00 us | -236.00 us | -69.00 us | 223.00 us | 61.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.63% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.53 ms | roi_bound | 1.07 ms | 1.22 ms | 1.24 ms | -534.00 us | 31.00 us | 131.00 us | -244.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.90% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.33 ms | roi_bound | 977.00 us | 1.30 ms | 1.05 ms | -328.00 us | 123.00 us | 53.00 us | -53.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.38% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.89 ms | mixed | 1.00 ms | 1.67 ms | 1.21 ms | -886.00 us | 97.00 us | -322.00 us | -210.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.71% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 3.30 ms | mask_bound | 1.38 ms | 1.05 ms | 876.00 us | -299.00 us | -276.00 us | 304.00 us | 124.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 85.50% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 3.01 ms | roi_bound | 995.00 us | 1.00 ms | 1.01 ms | -6.00 us | 105.00 us | 347.00 us | -7.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 74.37% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.75 ms | on_target | 982.00 us | 1.02 ms | 748.00 us | 245.00 us | 118.00 us | 326.00 us | 252.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 51.73% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 987.00 us | 1.34 ms | 933.00 us | -266.00 us | 113.00 us | 5.00 us | 67.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.69% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.89 ms | mixed | 1.00 ms | 1.67 ms | 1.21 ms | -886.00 us | 97.00 us | -322.00 us | -210.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.71% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.91 ms | on_target | 1.01 ms | 1.49 ms | 415.00 us | 87.00 us | 92.00 us | -139.00 us | 585.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.50% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.22 ms | ccl_bound | 1.00 ms | 1.46 ms | 755.00 us | -222.00 us | 96.00 us | -112.00 us | 245.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.52% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.92 ms | on_target | 1.01 ms | 1.43 ms | 477.00 us | 82.00 us | 91.00 us | -80.00 us | 523.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.13% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.16 ms | ccl_bound | 1.04 ms | 1.45 ms | 669.00 us | -160.00 us | 63.00 us | -102.00 us | 331.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.88% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.95 ms | on_target | 987.00 us | 1.44 ms | 525.00 us | 52.00 us | 113.00 us | -86.00 us | 475.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.57% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 987.00 us | 1.34 ms | 933.00 us | -266.00 us | 113.00 us | 5.00 us | 67.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.69% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.10 ms | ccl_bound | 982.00 us | 1.41 ms | 701.00 us | -96.00 us | 118.00 us | -62.00 us | 299.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.30% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.94 ms | on_target | 991.00 us | 1.38 ms | 574.00 us | 58.00 us | 109.00 us | -26.00 us | 426.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.03% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 987.00 us | 1.33 ms | 949.00 us | -268.00 us | 113.00 us | 18.00 us | 51.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.07% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.13 ms | aggregate_under_stage_targets | 988.00 us | 1.31 ms | 826.00 us | -130.00 us | 112.00 us | 36.00 us | 174.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.10% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.73 ms | on_target | 995.00 us | 1.40 ms | 327.00 us | 275.00 us | 105.00 us | -52.00 us | 673.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.15% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.89 ms | on_target | 980.00 us | 1.34 ms | 572.00 us | 107.00 us | 120.00 us | 10.00 us | 428.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.26% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.89 ms | on_target | 985.00 us | 1.29 ms | 615.00 us | 110.00 us | 115.00 us | 61.00 us | 385.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 54.63% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.41 ms | mixed | 994.00 us | 1.39 ms | 1.02 ms | -412.00 us | 106.00 us | -44.00 us | -23.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.91% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.18 ms | ccl_bound | 1.03 ms | 1.38 ms | 775.00 us | -179.00 us | 74.00 us | -27.00 us | 225.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 80.90% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.08 ms | aggregate_under_stage_targets | 981.00 us | 1.26 ms | 839.00 us | -77.00 us | 119.00 us | 94.00 us | 161.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 68.17% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.89 ms | on_target | 989.00 us | 1.31 ms | 593.00 us | 107.00 us | 111.00 us | 40.00 us | 407.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.67% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 2.98 ms | on_target | 984.00 us | 1.38 ms | 625.00 us | 15.00 us | 116.00 us | -26.00 us | 375.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.72% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.88 ms | on_target | 982.00 us | 1.35 ms | 549.00 us | 117.00 us | 118.00 us | -1.00 us | 451.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.94% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.89 ms | mixed | 1.00 ms | 1.67 ms | 1.21 ms | -886.00 us | 97.00 us | -322.00 us | -210.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.71% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.91 ms | on_target | 1.01 ms | 1.49 ms | 415.00 us | 87.00 us | 92.00 us | -139.00 us | 585.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.50% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.22 ms | ccl_bound | 1.00 ms | 1.46 ms | 755.00 us | -222.00 us | 96.00 us | -112.00 us | 245.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.52% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.16 ms | ccl_bound | 1.04 ms | 1.45 ms | 669.00 us | -160.00 us | 63.00 us | -102.00 us | 331.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.88% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.92 ms | on_target | 1.01 ms | 1.43 ms | 477.00 us | 82.00 us | 91.00 us | -80.00 us | 523.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.13% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.95 ms | on_target | 987.00 us | 1.44 ms | 525.00 us | 52.00 us | 113.00 us | -86.00 us | 475.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.57% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.10 ms | ccl_bound | 982.00 us | 1.41 ms | 701.00 us | -96.00 us | 118.00 us | -62.00 us | 299.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.30% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.41 ms | mixed | 994.00 us | 1.39 ms | 1.02 ms | -412.00 us | 106.00 us | -44.00 us | -23.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.91% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 2.98 ms | on_target | 984.00 us | 1.38 ms | 625.00 us | 15.00 us | 116.00 us | -26.00 us | 375.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.72% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.73 ms | on_target | 995.00 us | 1.40 ms | 327.00 us | 275.00 us | 105.00 us | -52.00 us | 673.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.15% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.18 ms | ccl_bound | 1.03 ms | 1.38 ms | 775.00 us | -179.00 us | 74.00 us | -27.00 us | 225.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 80.90% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.13 ms | aggregate_under_stage_targets | 991.00 us | 1.35 ms | 791.00 us | -132.00 us | 109.00 us | 1.00 us | 209.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.73% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.88 ms | on_target | 982.00 us | 1.35 ms | 549.00 us | 117.00 us | 118.00 us | -1.00 us | 451.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.94% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.94 ms | on_target | 991.00 us | 1.38 ms | 574.00 us | 58.00 us | 109.00 us | -26.00 us | 426.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.03% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 987.00 us | 1.33 ms | 949.00 us | -268.00 us | 113.00 us | 18.00 us | 51.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.07% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 987.00 us | 1.34 ms | 933.00 us | -266.00 us | 113.00 us | 5.00 us | 67.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.69% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.89 ms | on_target | 980.00 us | 1.34 ms | 572.00 us | 107.00 us | 120.00 us | 10.00 us | 428.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.26% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.79 ms | on_target | 983.00 us | 1.31 ms | 498.00 us | 208.00 us | 117.00 us | 39.00 us | 502.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.29% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.89 ms | on_target | 989.00 us | 1.31 ms | 593.00 us | 107.00 us | 111.00 us | 40.00 us | 407.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.67% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.94 ms | on_target | 1.00 ms | 1.32 ms | 613.00 us | 65.00 us | 96.00 us | 33.00 us | 387.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 70.30% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

