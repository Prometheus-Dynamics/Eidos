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
| estimated_total | 2.79 ms | 2.78 ms | 3.29 ms | 3.92 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 993.61 us | 1.07 ms | 1.43 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.14 ms | 1.13 ms | 1.39 ms | 1.66 ms |
| run_length_ccl_scan | 1.11 ms | 1.10 ms | 1.35 ms | 1.61 ms |
| run_length_ccl_finalize | 26.19 us | 25.69 us | 35.67 us | 42.80 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.19 us | 25.69 us | 35.67 us | 42.80 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 641.20 us | 624.18 us | 1.08 ms | 1.64 ms |
| roi_decode | 10.77 us | 9.89 us | 22.54 us | 41.63 us |
| roi_prefilter_candidate_decode_total | 652.44 us | 636.43 us | 1.09 ms | 1.65 ms |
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
| > 3.00 ms | 44 |
| > 3.50 ms | 3 |
| > 4.00 ms | 0 |
| real max | 3.92 ms |
| diagnostic max without single slowest frame | 3.74 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 3 |
| ccl_bound | 5 |
| roi_bound | 11 |
| mixed | 3 |
| aggregate_under_stage_targets | 22 |
| total | 44 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 3 |
| ccl | 5 |
| roi | 11 |
| mask+ccl | 1 |
| mask+roi | 0 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 22 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 44 |
| avg_zero_quad_area_share | 75.48% |
| avg_zero_quad_time_share | 69.99% |
| frames_zero_quad_area_ge_75pct | 27 |
| frames_zero_quad_time_ge_75pct | 23 |
| avg_zero_quad_rois | 7.43 |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 3 | 9.00 | 24116.67 | 29119 | 6.33 | 75.28% | 67.89% | 78.18% | 1 |
| ccl_bound | 5 | 9.40 | 19828.20 | 22403 | 8.00 | 88.20% | 77.66% | 88.64% | 4 |
| roi_bound | 11 | 10.36 | 39203.82 | 57681 | 7.73 | 72.75% | 66.51% | 85.75% | 5 |
| mixed | 3 | 12.33 | 25278.67 | 30351 | 10.33 | 90.53% | 81.08% | 83.70% | 3 |
| aggregate_under_stage_targets | 22 | 9.59 | 27713.41 | 44015 | 6.91 | 71.93% | 68.77% | 86.47% | 10 |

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
| total | 38 | 3.92 ms | 1.05 ms | 1.66 ms | 1.21 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 83.70% | 7905 |
| ccl | 38 | 3.92 ms | 1.05 ms | 1.66 ms | 1.21 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 83.70% | 7905 |
| roi | 3 | 3.74 ms | 1.02 ms | 1.08 ms | 1.64 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.75% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | 1.66 ms | 1.21 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | 1.66 ms | 1.21 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.74 ms | 1.08 ms | 1.64 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.74 ms | 1.02 ms | 1.08 ms | 1.64 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.75% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.38 ms | 999.00 us | 1.14 ms | 1.24 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 41.64% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.25 ms | 987.00 us | 1.03 ms | 1.23 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 76.50% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.17 ms | 984.00 us | 1.04 ms | 1.14 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 65.96% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.64 ms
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
- roi_time: 1.64 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 401.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.51% | 31.60% |
| 2 | 348.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.27% | 25.59% |
| 3 | 117.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.15% | 7.12% |
| 4 | 92.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.62% | 5.47% |
| 5 | 88.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.37% | 5.21% |
| 6 | 67.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.09% | 4.01% |
| 7 | 62.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.78% | 4.05% |
| 8 | 61.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.72% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 73.86 ms | 81.67% | 367 | 16.57 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 90.43 ms | 66.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.27 ms | 63.15% | 72 | 5.99 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 16.25 ms | 121.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.40 ms | 71.26% | 2 | 968.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.37 ms | 421.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 525.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.60% | 0.60% |
| 2 | 444.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.51% | 1.11% |
| 3 | 424.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 1.60% |
| 4 | 401.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.07% |
| 5 | 369.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.49% |
| 6 | 348.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 2.90% |
| 7 | 347.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.30% |
| 8 | 313.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.36% | 3.66% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.74 ms | 1.64 ms | 1.40 ms | 85.75% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 3.92 ms | 1.21 ms | 1.01 ms | 83.70% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 3.25 ms | 1.23 ms | 941.00 us | 76.50% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 3.35 ms | 1.08 ms | 909.00 us | 83.85% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 117 | 3.45 ms | 1.17 ms | 888.00 us | 75.70% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 6 | 27 | 3.51 ms | 1.06 ms | 869.00 us | 82.13% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 20 | 3.38 ms | 1.16 ms | 851.00 us | 73.67% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 8 | 121 | 3.42 ms | 1.15 ms | 840.00 us | 73.17% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 163 | 3.13 ms | 1.05 ms | 831.00 us | 79.44% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 10 | 116 | 3.29 ms | 976.00 us | 823.00 us | 84.32% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 7 | 2.91 ms | 892.00 us | 772.00 us | 86.54% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |
| 12 | 9 | 2.94 ms | 895.00 us | 765.00 us | 85.47% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.40 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 1.01 ms | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 941.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 909.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 117 | 888.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 6 | 27 | 869.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 20 | 851.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 8 | 121 | 840.00 us | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.84 ms | 218.00 us | 85.00 us | 503.00 us |
| 4-7 | 125 | 672 | 1751330 | 55.22 ms | 441.00 us | 82.00 us | 888.00 us |
| 8-11 | 29 | 259 | 639834 | 20.60 ms | 710.00 us | 79.00 us | 1.40 ms |
| 12+ | 1 | 12 | 26041 | 869.00 us | 869.00 us | 72.00 us | 869.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 42.11 us | 38.00 us | 72.00 us | 264.00 us | 44.55 ms |
| background_clear | 3 ns | 0 ns | 0 ns | 2.00 us | 4.00 us |
| background_scan | 41.78 us | 38.00 us | 72.00 us | 262.00 us | 44.20 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 32.89 us | 30.00 us | 54.00 us | 242.00 us | 34.80 ms |
| quad_filter | 3.04 us | 3.00 us | 6.00 us | 20.00 us | 3.22 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2898 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 116 | 3.29 ms | 288.00 us | 1.07 ms | 1.24 ms | 976.00 us | 30.00 us | 110.00 us | 24.00 us | 18987 | 6 | 40701 |
| 124 | 3.26 ms | 264.00 us | 985.00 us | 1.33 ms | 950.00 us | 115.00 us | 21.00 us | 50.00 us | 20882 | 8 | 44015 |
| 169 | 3.26 ms | 257.00 us | 986.00 us | 1.33 ms | 942.00 us | 114.00 us | 22.00 us | 58.00 us | 20835 | 12 | 29067 |
| 153 | 3.18 ms | 176.00 us | 978.00 us | 1.23 ms | 973.00 us | 122.00 us | 125.00 us | 27.00 us | 18634 | 11 | 28666 |
| 168 | 3.12 ms | 125.00 us | 983.00 us | 1.29 ms | 847.00 us | 117.00 us | 56.00 us | 153.00 us | 20310 | 10 | 25278 |
| 45 | 3.12 ms | 118.00 us | 1.00 ms | 1.24 ms | 870.00 us | 96.00 us | 107.00 us | 130.00 us | 19890 | 11 | 24303 |
| 171 | 3.11 ms | 106.00 us | 981.00 us | 1.25 ms | 871.00 us | 119.00 us | 97.00 us | 129.00 us | 19474 | 9 | 23900 |
| 19 | 3.10 ms | 96.00 us | 1.05 ms | 1.20 ms | 844.00 us | 46.00 us | 154.00 us | 156.00 us | 19270 | 9 | 26825 |
| 155 | 3.09 ms | 94.00 us | 999.00 us | 1.21 ms | 883.00 us | 101.00 us | 138.00 us | 117.00 us | 18632 | 10 | 27279 |
| 17 | 3.09 ms | 86.00 us | 1.05 ms | 1.09 ms | 950.00 us | 54.00 us | 261.00 us | 50.00 us | 17587 | 8 | 24167 |
| 70 | 3.08 ms | 78.00 us | 985.00 us | 1.17 ms | 925.00 us | 115.00 us | 183.00 us | 75.00 us | 17116 | 10 | 25338 |
| 113 | 3.07 ms | 73.00 us | 1.03 ms | 1.28 ms | 757.00 us | 70.00 us | 66.00 us | 243.00 us | 19526 | 8 | 23637 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 2 | 204.09 | 915 |
| mask_excess_over_stage_target_us | 0 | 13.57 | 329 |
| ccl_excess_over_stage_target_us | 0 | 17.86 | 308 |
| roi_excess_over_stage_target_us | 0 | 51.16 | 636 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 15 |
| ccl | 13 |
| roi | 16 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.05 ms | 1.66 ms | 1.21 ms | -915.00 us | 53.00 us | -308.00 us | -209.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.70% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.74 ms | roi_bound | 1.02 ms | 1.08 ms | 1.64 ms | -738.00 us | 79.00 us | 270.00 us | -636.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.75% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 27 | 3.51 ms | mixed | 1.03 ms | 1.42 ms | 1.06 ms | -507.00 us | 67.00 us | -66.00 us | -58.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.13% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 117 | 3.45 ms | roi_bound | 1.07 ms | 1.21 ms | 1.17 ms | -451.00 us | 32.00 us | 142.00 us | -173.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 75.70% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 121 | 3.42 ms | roi_bound | 986.00 us | 1.29 ms | 1.15 ms | -423.00 us | 114.00 us | 61.00 us | -148.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.17% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 36 | 3.38 ms | ccl_bound | 1.06 ms | 1.45 ms | 865.00 us | -381.00 us | 38.00 us | -103.00 us | 135.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 77.68% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 20 | 3.38 ms | roi_bound | 1.01 ms | 1.21 ms | 1.16 ms | -380.00 us | 86.00 us | 139.00 us | -155.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.67% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 161 | 3.38 ms | roi_bound | 999.00 us | 1.14 ms | 1.24 ms | -379.00 us | 101.00 us | 211.00 us | -239.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.64% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 49 | 3.35 ms | roi_bound | 980.00 us | 1.28 ms | 1.08 ms | -348.00 us | 120.00 us | 67.00 us | -84.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.85% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 116 | 3.29 ms | aggregate_under_stage_targets | 1.07 ms | 1.24 ms | 976.00 us | -288.00 us | 30.00 us | 110.00 us | 24.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.32% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 124 | 3.26 ms | aggregate_under_stage_targets | 985.00 us | 1.33 ms | 950.00 us | -264.00 us | 115.00 us | 21.00 us | 50.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.26% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 0 | 3.26 ms | mask_bound | 1.26 ms | 1.19 ms | 810.00 us | -262.00 us | -160.00 us | 159.00 us | 190.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.08% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 986.00 us | 1.33 ms | 942.00 us | -257.00 us | 114.00 us | 22.00 us | 58.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.68% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 176 | 3.25 ms | mask_bound | 1.43 ms | 1.06 ms | 759.00 us | -249.00 us | -329.00 us | 291.00 us | 241.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 52.43% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 157 | 3.25 ms | roi_bound | 1.04 ms | 1.13 ms | 1.08 ms | -248.00 us | 59.00 us | 223.00 us | -79.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 56.99% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 199 | 3.25 ms | roi_bound | 987.00 us | 1.03 ms | 1.23 ms | -245.00 us | 113.00 us | 323.00 us | -230.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.50% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 35 | 3.24 ms | mixed | 1.19 ms | 1.39 ms | 660.00 us | -241.00 us | -87.00 us | -43.00 us | 340.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 77.42% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 28 | 3.24 ms | ccl_bound | 987.00 us | 1.48 ms | 772.00 us | -236.00 us | 113.00 us | -126.00 us | 228.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.44% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 160 | 3.22 ms | roi_bound | 1.01 ms | 1.16 ms | 1.05 ms | -216.00 us | 94.00 us | 194.00 us | -54.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.97% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 153 | 3.18 ms | aggregate_under_stage_targets | 978.00 us | 1.23 ms | 973.00 us | -176.00 us | 122.00 us | 125.00 us | 27.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.34% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 176 | 3.25 ms | mask_bound | 1.43 ms | 1.06 ms | 759.00 us | -249.00 us | -329.00 us | 291.00 us | 241.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 52.43% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 75 | 2.78 ms | on_target | 1.28 ms | 1.02 ms | 479.00 us | 220.00 us | -183.00 us | 333.00 us | 521.00 us | 3722 | 6 | 6 | 13668 | 5 | 83.15% | 78.70% | 1 | 1 | 15065 | 4224 | 10374 | 467 | 14243 | 11393 | 11393 | 0 | 0 | 552 | 502 |
| 0 | 3.26 ms | mask_bound | 1.26 ms | 1.19 ms | 810.00 us | -262.00 us | -160.00 us | 159.00 us | 190.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.08% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 35 | 3.24 ms | mixed | 1.19 ms | 1.39 ms | 660.00 us | -241.00 us | -87.00 us | -43.00 us | 340.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 77.42% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 156 | 3.04 ms | mask_bound | 1.12 ms | 1.15 ms | 770.00 us | -41.00 us | -21.00 us | 201.00 us | 230.00 us | 4680 | 9 | 9 | 21287 | 8 | 87.82% | 78.18% | 1 | 0 | 17489 | 5256 | 11679 | 554 | 16661 | 12874 | 12874 | 0 | 0 | 641 | 576 |
| 73 | 2.49 ms | on_target | 1.09 ms | 1.02 ms | 367.00 us | 513.00 us | 6.00 us | 325.00 us | 633.00 us | 3700 | 5 | 5 | 10203 | 4 | 77.88% | 73.56% | 1 | 0 | 15085 | 4136 | 10537 | 412 | 14298 | 11424 | 11424 | 0 | 0 | 475 | 436 |
| 43 | 2.72 ms | on_target | 1.09 ms | 1.18 ms | 454.00 us | 277.00 us | 7.00 us | 175.00 us | 546.00 us | 4305 | 5 | 5 | 11738 | 4 | 91.05% | 82.37% | 1 | 0 | 18528 | 4837 | 13210 | 481 | 17697 | 14269 | 14269 | 0 | 0 | 578 | 532 |
| 195 | 2.93 ms | on_target | 1.09 ms | 1.16 ms | 687.00 us | 67.00 us | 14.00 us | 191.00 us | 313.00 us | 4303 | 8 | 8 | 23796 | 5 | 46.98% | 57.35% | 3 | 2 | 17697 | 4852 | 12302 | 543 | 16857 | 13485 | 13485 | 0 | 0 | 640 | 549 |
| 16 | 2.78 ms | on_target | 1.08 ms | 1.08 ms | 611.00 us | 223.00 us | 17.00 us | 268.00 us | 389.00 us | 3090 | 8 | 8 | 17698 | 8 | 100.00% | 86.74% | 0 | 0 | 16747 | 3600 | 12711 | 436 | 15931 | 13683 | 13683 | 0 | 0 | 536 | 510 |
| 116 | 3.29 ms | aggregate_under_stage_targets | 1.07 ms | 1.24 ms | 976.00 us | -288.00 us | 30.00 us | 110.00 us | 24.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.32% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 117 | 3.45 ms | roi_bound | 1.07 ms | 1.21 ms | 1.17 ms | -451.00 us | 32.00 us | 142.00 us | -173.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 75.70% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 36 | 3.38 ms | ccl_bound | 1.06 ms | 1.45 ms | 865.00 us | -381.00 us | 38.00 us | -103.00 us | 135.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 77.68% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 92 | 3.05 ms | aggregate_under_stage_targets | 1.05 ms | 1.20 ms | 793.00 us | -49.00 us | 45.00 us | 150.00 us | 207.00 us | 5019 | 8 | 8 | 23545 | 6 | 76.14% | 75.28% | 2 | 2 | 17707 | 5469 | 11817 | 421 | 16897 | 12728 | 12728 | 0 | 0 | 490 | 450 |
| 19 | 3.10 ms | aggregate_under_stage_targets | 1.05 ms | 1.20 ms | 844.00 us | -96.00 us | 46.00 us | 154.00 us | 156.00 us | 4210 | 9 | 9 | 26825 | 7 | 93.10% | 80.80% | 2 | 1 | 19270 | 4697 | 14125 | 448 | 18451 | 15118 | 15118 | 0 | 0 | 545 | 487 |
| 136 | 2.43 ms | on_target | 1.05 ms | 904.00 us | 471.00 us | 573.00 us | 49.00 us | 446.00 us | 529.00 us | 2593 | 6 | 6 | 15262 | 3 | 44.29% | 51.80% | 3 | 2 | 13254 | 3042 | 9760 | 452 | 12443 | 10722 | 10722 | 0 | 0 | 510 | 449 |
| 38 | 3.92 ms | mixed | 1.05 ms | 1.66 ms | 1.21 ms | -915.00 us | 53.00 us | -308.00 us | -209.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.70% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 17 | 3.09 ms | aggregate_under_stage_targets | 1.05 ms | 1.09 ms | 950.00 us | -86.00 us | 54.00 us | 261.00 us | 50.00 us | 3378 | 8 | 8 | 24167 | 6 | 79.76% | 76.52% | 2 | 0 | 17587 | 3849 | 13308 | 430 | 16765 | 14253 | 14253 | 0 | 0 | 515 | 471 |
| 5 | 2.88 ms | on_target | 1.04 ms | 1.08 ms | 750.00 us | 120.00 us | 55.00 us | 266.00 us | 250.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 64.40% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 118 | 2.67 ms | on_target | 1.04 ms | 1.29 ms | 333.00 us | 327.00 us | 55.00 us | 56.00 us | 667.00 us | 5604 | 4 | 4 | 10818 | 3 | 67.82% | 68.76% | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 74 | 2.83 ms | on_target | 1.04 ms | 997.00 us | 790.00 us | 169.00 us | 56.00 us | 353.00 us | 210.00 us | 3538 | 10 | 9 | 22669 | 7 | 81.31% | 76.96% | 2 | 0 | 14928 | 4004 | 10487 | 437 | 14112 | 11432 | 11432 | 0 | 0 | 508 | 466 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.05 ms | 1.66 ms | 1.21 ms | -915.00 us | 53.00 us | -308.00 us | -209.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.70% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.92 ms | on_target | 1.01 ms | 1.48 ms | 422.00 us | 84.00 us | 87.00 us | -131.00 us | 578.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.58% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.24 ms | ccl_bound | 987.00 us | 1.48 ms | 772.00 us | -236.00 us | 113.00 us | -126.00 us | 228.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.44% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 36 | 3.38 ms | ccl_bound | 1.06 ms | 1.45 ms | 865.00 us | -381.00 us | 38.00 us | -103.00 us | 135.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 77.68% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 37 | 3.13 ms | ccl_bound | 1.03 ms | 1.45 ms | 648.00 us | -126.00 us | 69.00 us | -96.00 us | 352.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.77% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.91 ms | on_target | 984.00 us | 1.44 ms | 486.00 us | 93.00 us | 116.00 us | -86.00 us | 514.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.48% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.95 ms | on_target | 984.00 us | 1.42 ms | 542.00 us | 54.00 us | 116.00 us | -69.00 us | 458.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.99% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 27 | 3.51 ms | mixed | 1.03 ms | 1.42 ms | 1.06 ms | -507.00 us | 67.00 us | -66.00 us | -58.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.13% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 30 | 3.10 ms | ccl_bound | 982.00 us | 1.39 ms | 722.00 us | -98.00 us | 118.00 us | -43.00 us | 278.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.64% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 35 | 3.24 ms | mixed | 1.19 ms | 1.39 ms | 660.00 us | -241.00 us | -87.00 us | -43.00 us | 340.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 77.42% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.69 ms | on_target | 984.00 us | 1.38 ms | 328.00 us | 308.00 us | 116.00 us | -28.00 us | 672.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.80% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 40 | 2.97 ms | on_target | 1.01 ms | 1.37 ms | 587.00 us | 31.00 us | 92.00 us | -23.00 us | 413.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.01% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 34 | 3.16 ms | ccl_bound | 1.00 ms | 1.35 ms | 807.00 us | -163.00 us | 96.00 us | -1.00 us | 193.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.79% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.91 ms | on_target | 1.01 ms | 1.35 ms | 546.00 us | 93.00 us | 91.00 us | 0 ns | 454.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.78% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 124 | 3.26 ms | aggregate_under_stage_targets | 985.00 us | 1.33 ms | 950.00 us | -264.00 us | 115.00 us | 21.00 us | 50.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.26% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 986.00 us | 1.33 ms | 942.00 us | -257.00 us | 114.00 us | 22.00 us | 58.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.68% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 120 | 2.92 ms | on_target | 989.00 us | 1.32 ms | 606.00 us | 81.00 us | 111.00 us | 27.00 us | 394.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.46% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 123 | 2.90 ms | on_target | 985.00 us | 1.32 ms | 593.00 us | 102.00 us | 115.00 us | 31.00 us | 407.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 60.20% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.81 ms | on_target | 989.00 us | 1.30 ms | 519.00 us | 191.00 us | 111.00 us | 50.00 us | 481.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.95% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 53 | 2.94 ms | on_target | 1.00 ms | 1.30 ms | 639.00 us | 56.00 us | 97.00 us | 50.00 us | 361.00 us | 5421 | 8 | 8 | 16169 | 7 | 90.36% | 81.69% | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.74 ms | roi_bound | 1.02 ms | 1.08 ms | 1.64 ms | -738.00 us | 79.00 us | 270.00 us | -636.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.75% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.38 ms | roi_bound | 999.00 us | 1.14 ms | 1.24 ms | -379.00 us | 101.00 us | 211.00 us | -239.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.64% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.25 ms | roi_bound | 987.00 us | 1.03 ms | 1.23 ms | -245.00 us | 113.00 us | 323.00 us | -230.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.50% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.92 ms | mixed | 1.05 ms | 1.66 ms | 1.21 ms | -915.00 us | 53.00 us | -308.00 us | -209.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.70% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 117 | 3.45 ms | roi_bound | 1.07 ms | 1.21 ms | 1.17 ms | -451.00 us | 32.00 us | 142.00 us | -173.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 75.70% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 20 | 3.38 ms | roi_bound | 1.01 ms | 1.21 ms | 1.16 ms | -380.00 us | 86.00 us | 139.00 us | -155.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.67% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 3.42 ms | roi_bound | 986.00 us | 1.29 ms | 1.15 ms | -423.00 us | 114.00 us | 61.00 us | -148.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.17% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 3.17 ms | roi_bound | 984.00 us | 1.04 ms | 1.14 ms | -165.00 us | 116.00 us | 309.00 us | -140.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 65.96% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 49 | 3.35 ms | roi_bound | 980.00 us | 1.28 ms | 1.08 ms | -348.00 us | 120.00 us | 67.00 us | -84.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.85% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 157 | 3.25 ms | roi_bound | 1.04 ms | 1.13 ms | 1.08 ms | -248.00 us | 59.00 us | 223.00 us | -79.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 56.99% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 27 | 3.51 ms | mixed | 1.03 ms | 1.42 ms | 1.06 ms | -507.00 us | 67.00 us | -66.00 us | -58.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.13% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 160 | 3.22 ms | roi_bound | 1.01 ms | 1.16 ms | 1.05 ms | -216.00 us | 94.00 us | 194.00 us | -54.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.97% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 163 | 3.13 ms | roi_bound | 985.00 us | 1.09 ms | 1.05 ms | -126.00 us | 115.00 us | 257.00 us | -46.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 79.44% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 150 | 3.01 ms | aggregate_under_stage_targets | 1.02 ms | 998.00 us | 989.00 us | -7.00 us | 80.00 us | 352.00 us | 11.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.04% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 116 | 3.29 ms | aggregate_under_stage_targets | 1.07 ms | 1.24 ms | 976.00 us | -288.00 us | 30.00 us | 110.00 us | 24.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.32% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 3.18 ms | aggregate_under_stage_targets | 978.00 us | 1.23 ms | 973.00 us | -176.00 us | 122.00 us | 125.00 us | 27.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.34% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 77 | 2.93 ms | on_target | 1.00 ms | 976.00 us | 951.00 us | 72.00 us | 99.00 us | 374.00 us | 49.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 78.96% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 17 | 3.09 ms | aggregate_under_stage_targets | 1.05 ms | 1.09 ms | 950.00 us | -86.00 us | 54.00 us | 261.00 us | 50.00 us | 3378 | 8 | 8 | 24167 | 6 | 79.76% | 76.52% | 2 | 0 | 17587 | 3849 | 13308 | 430 | 16765 | 14253 | 14253 | 0 | 0 | 515 | 471 |
| 124 | 3.26 ms | aggregate_under_stage_targets | 985.00 us | 1.33 ms | 950.00 us | -264.00 us | 115.00 us | 21.00 us | 50.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.26% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 986.00 us | 1.33 ms | 942.00 us | -257.00 us | 114.00 us | 22.00 us | 58.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.68% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.42 ms | roi_bound | 986.00 us | 1.29 ms | 1.15 ms | -423.00 us | 114.00 us | 61.00 us | -148.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.17% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.74 ms | roi_bound | 1.02 ms | 1.08 ms | 1.64 ms | -738.00 us | 79.00 us | 270.00 us | -636.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.75% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.45 ms | roi_bound | 1.07 ms | 1.21 ms | 1.17 ms | -451.00 us | 32.00 us | 142.00 us | -173.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 75.70% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.26 ms | aggregate_under_stage_targets | 985.00 us | 1.33 ms | 950.00 us | -264.00 us | 115.00 us | 21.00 us | 50.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.26% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.97 ms | on_target | 976.00 us | 1.06 ms | 929.00 us | 34.00 us | 124.00 us | 290.00 us | 71.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 65.44% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 3.00 ms | aggregate_under_stage_targets | 1.02 ms | 1.13 ms | 846.00 us | -2.00 us | 77.00 us | 219.00 us | 154.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 57.68% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.29 ms | aggregate_under_stage_targets | 1.07 ms | 1.24 ms | 976.00 us | -288.00 us | 30.00 us | 110.00 us | 24.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.32% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.38 ms | roi_bound | 999.00 us | 1.14 ms | 1.24 ms | -379.00 us | 101.00 us | 211.00 us | -239.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.64% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.81 ms | on_target | 996.00 us | 1.01 ms | 802.00 us | 190.00 us | 104.00 us | 339.00 us | 198.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 62.71% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.25 ms | roi_bound | 987.00 us | 1.03 ms | 1.23 ms | -245.00 us | 113.00 us | 323.00 us | -230.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.50% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.22 ms | roi_bound | 1.01 ms | 1.16 ms | 1.05 ms | -216.00 us | 94.00 us | 194.00 us | -54.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.97% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.17 ms | roi_bound | 984.00 us | 1.04 ms | 1.14 ms | -165.00 us | 116.00 us | 309.00 us | -140.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 65.96% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.25 ms | roi_bound | 1.04 ms | 1.13 ms | 1.08 ms | -248.00 us | 59.00 us | 223.00 us | -79.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 56.99% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.38 ms | roi_bound | 1.01 ms | 1.21 ms | 1.16 ms | -380.00 us | 86.00 us | 139.00 us | -155.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.67% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.35 ms | roi_bound | 980.00 us | 1.28 ms | 1.08 ms | -348.00 us | 120.00 us | 67.00 us | -84.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.85% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.92 ms | mixed | 1.05 ms | 1.66 ms | 1.21 ms | -915.00 us | 53.00 us | -308.00 us | -209.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.70% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.91 ms | on_target | 988.00 us | 1.03 ms | 892.00 us | 91.00 us | 112.00 us | 322.00 us | 108.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 86.54% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 3.01 ms | aggregate_under_stage_targets | 1.02 ms | 998.00 us | 989.00 us | -7.00 us | 80.00 us | 352.00 us | 11.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.04% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 3.25 ms | mask_bound | 1.43 ms | 1.06 ms | 759.00 us | -249.00 us | -329.00 us | 291.00 us | 241.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 52.43% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 986.00 us | 1.33 ms | 942.00 us | -257.00 us | 114.00 us | 22.00 us | 58.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.68% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.05 ms | 1.66 ms | 1.21 ms | -915.00 us | 53.00 us | -308.00 us | -209.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.70% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.92 ms | on_target | 1.01 ms | 1.48 ms | 422.00 us | 84.00 us | 87.00 us | -131.00 us | 578.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.58% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.24 ms | ccl_bound | 987.00 us | 1.48 ms | 772.00 us | -236.00 us | 113.00 us | -126.00 us | 228.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.44% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.91 ms | on_target | 984.00 us | 1.44 ms | 486.00 us | 93.00 us | 116.00 us | -86.00 us | 514.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.48% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.13 ms | ccl_bound | 1.03 ms | 1.45 ms | 648.00 us | -126.00 us | 69.00 us | -96.00 us | 352.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.77% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.95 ms | on_target | 984.00 us | 1.42 ms | 542.00 us | 54.00 us | 116.00 us | -69.00 us | 458.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.99% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 986.00 us | 1.33 ms | 942.00 us | -257.00 us | 114.00 us | 22.00 us | 58.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.68% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.10 ms | ccl_bound | 982.00 us | 1.39 ms | 722.00 us | -98.00 us | 118.00 us | -43.00 us | 278.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.64% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.97 ms | on_target | 1.01 ms | 1.37 ms | 587.00 us | 31.00 us | 92.00 us | -23.00 us | 413.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.01% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.26 ms | aggregate_under_stage_targets | 985.00 us | 1.33 ms | 950.00 us | -264.00 us | 115.00 us | 21.00 us | 50.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.26% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.12 ms | aggregate_under_stage_targets | 983.00 us | 1.29 ms | 847.00 us | -125.00 us | 117.00 us | 56.00 us | 153.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 67.06% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.69 ms | on_target | 984.00 us | 1.38 ms | 328.00 us | 308.00 us | 116.00 us | -28.00 us | 672.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.80% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.90 ms | on_target | 985.00 us | 1.32 ms | 593.00 us | 102.00 us | 115.00 us | 31.00 us | 407.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 60.20% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.88 ms | on_target | 976.00 us | 1.28 ms | 624.00 us | 123.00 us | 124.00 us | 74.00 us | 376.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 55.28% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.51 ms | mixed | 1.03 ms | 1.42 ms | 1.06 ms | -507.00 us | 67.00 us | -66.00 us | -58.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.13% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.38 ms | ccl_bound | 1.06 ms | 1.45 ms | 865.00 us | -381.00 us | 38.00 us | -103.00 us | 135.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 77.68% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.11 ms | aggregate_under_stage_targets | 981.00 us | 1.25 ms | 871.00 us | -106.00 us | 119.00 us | 97.00 us | 129.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 68.19% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.92 ms | on_target | 989.00 us | 1.32 ms | 606.00 us | 81.00 us | 111.00 us | 27.00 us | 394.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.46% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.24 ms | mixed | 1.19 ms | 1.39 ms | 660.00 us | -241.00 us | -87.00 us | -43.00 us | 340.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 77.42% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.91 ms | on_target | 1.01 ms | 1.35 ms | 546.00 us | 93.00 us | 91.00 us | 0 ns | 454.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.78% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.05 ms | 1.66 ms | 1.21 ms | -915.00 us | 53.00 us | -308.00 us | -209.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.70% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.92 ms | on_target | 1.01 ms | 1.48 ms | 422.00 us | 84.00 us | 87.00 us | -131.00 us | 578.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.58% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.24 ms | ccl_bound | 987.00 us | 1.48 ms | 772.00 us | -236.00 us | 113.00 us | -126.00 us | 228.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.44% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.13 ms | ccl_bound | 1.03 ms | 1.45 ms | 648.00 us | -126.00 us | 69.00 us | -96.00 us | 352.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.77% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.91 ms | on_target | 984.00 us | 1.44 ms | 486.00 us | 93.00 us | 116.00 us | -86.00 us | 514.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.48% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.95 ms | on_target | 984.00 us | 1.42 ms | 542.00 us | 54.00 us | 116.00 us | -69.00 us | 458.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.99% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.10 ms | ccl_bound | 982.00 us | 1.39 ms | 722.00 us | -98.00 us | 118.00 us | -43.00 us | 278.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.64% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.51 ms | mixed | 1.03 ms | 1.42 ms | 1.06 ms | -507.00 us | 67.00 us | -66.00 us | -58.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.13% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.24 ms | mixed | 1.19 ms | 1.39 ms | 660.00 us | -241.00 us | -87.00 us | -43.00 us | 340.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 77.42% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.69 ms | on_target | 984.00 us | 1.38 ms | 328.00 us | 308.00 us | 116.00 us | -28.00 us | 672.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.80% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.38 ms | ccl_bound | 1.06 ms | 1.45 ms | 865.00 us | -381.00 us | 38.00 us | -103.00 us | 135.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 77.68% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.16 ms | ccl_bound | 1.00 ms | 1.35 ms | 807.00 us | -163.00 us | 96.00 us | -1.00 us | 193.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.79% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.91 ms | on_target | 1.01 ms | 1.35 ms | 546.00 us | 93.00 us | 91.00 us | 0 ns | 454.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.78% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.97 ms | on_target | 1.01 ms | 1.37 ms | 587.00 us | 31.00 us | 92.00 us | -23.00 us | 413.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.01% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.26 ms | aggregate_under_stage_targets | 985.00 us | 1.33 ms | 950.00 us | -264.00 us | 115.00 us | 21.00 us | 50.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.26% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 986.00 us | 1.33 ms | 942.00 us | -257.00 us | 114.00 us | 22.00 us | 58.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.68% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.90 ms | on_target | 985.00 us | 1.32 ms | 593.00 us | 102.00 us | 115.00 us | 31.00 us | 407.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 60.20% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.81 ms | on_target | 989.00 us | 1.30 ms | 519.00 us | 191.00 us | 111.00 us | 50.00 us | 481.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.95% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.92 ms | on_target | 989.00 us | 1.32 ms | 606.00 us | 81.00 us | 111.00 us | 27.00 us | 394.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.46% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.90 ms | on_target | 988.00 us | 1.30 ms | 609.00 us | 102.00 us | 112.00 us | 50.00 us | 391.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 70.93% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

