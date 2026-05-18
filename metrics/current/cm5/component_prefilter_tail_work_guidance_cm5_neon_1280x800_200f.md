# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw`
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
| estimated_total | 2.79 ms | 2.78 ms | 3.28 ms | 3.98 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 991.50 us | 1.12 ms | 1.50 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.14 ms | 1.13 ms | 1.39 ms | 1.66 ms |
| run_length_ccl_scan | 1.11 ms | 1.10 ms | 1.35 ms | 1.62 ms |
| run_length_ccl_finalize | 26.24 us | 25.68 us | 35.13 us | 49.44 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.24 us | 25.68 us | 35.13 us | 49.44 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 637.17 us | 614.85 us | 1.06 ms | 1.68 ms |
| roi_decode | 10.37 us | 9.54 us | 18.78 us | 26.93 us |
| roi_prefilter_candidate_decode_total | 648.03 us | 627.28 us | 1.09 ms | 1.69 ms |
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
| > 3.00 ms | 39 |
| > 3.50 ms | 4 |
| > 4.00 ms | 0 |
| real max | 3.98 ms |
| diagnostic max without single slowest frame | 3.83 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 5 |
| ccl_bound | 6 |
| roi_bound | 7 |
| mixed | 5 |
| aggregate_under_stage_targets | 16 |
| total | 39 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 5 |
| ccl | 6 |
| roi | 7 |
| mask+ccl | 0 |
| mask+roi | 2 |
| ccl+roi | 2 |
| mask+ccl+roi | 1 |
| aggregate_under_stage_targets | 16 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 39 |
| avg_zero_quad_area_share | 75.56% |
| avg_zero_quad_time_share | 70.96% |
| frames_zero_quad_area_ge_75pct | 23 |
| frames_zero_quad_time_ge_75pct | 19 |
| avg_zero_quad_rois | 7.26 |

| Cause | Frames | Avg ROIs | Avg Merged Area | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 5 | 7.20 | 16588.00 | 5.80 | 80.36% | 73.31% | 2 |
| ccl_bound | 6 | 8.83 | 17505.00 | 7.17 | 86.09% | 77.99% | 4 |
| roi_bound | 7 | 9.71 | 33623.71 | 7.14 | 70.26% | 69.09% | 4 |
| mixed | 5 | 11.60 | 41570.00 | 9.40 | 80.93% | 72.88% | 3 |
| aggregate_under_stage_targets | 16 | 9.94 | 28266.75 | 7.12 | 70.75% | 67.81% | 6 |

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
| total | 3 | 3.98 ms | 1.12 ms | 1.17 ms | 1.68 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 83.96% | 2748 |
| ccl | 38 | 3.83 ms | 982.00 us | 1.66 ms | 1.18 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.58% | 7905 |
| roi | 3 | 3.98 ms | 1.12 ms | 1.17 ms | 1.68 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 83.96% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.98 ms | 1.17 ms | 1.68 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | 1.66 ms | 1.18 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.98 ms | 1.17 ms | 1.68 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.98 ms | 1.12 ms | 1.17 ms | 1.68 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 83.96% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 78 | 3.42 ms | 984.00 us | 1.02 ms | 1.41 ms | 7 | 16200 | 7 | 16200 | 2314 | 3154 | 5 | 70.03% | 88.26% | 2 | 3990 | 15185 | 29.02% | 68.37% | 2.60% |
| 199 | 3.32 ms | 1.03 ms | 1.06 ms | 1.23 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 75.58% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.15 ms | 984.00 us | 1.05 ms | 1.11 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 66.93% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.68 ms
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
- roi_time: 1.68 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 395.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 23.45% | 31.60% |
| 2 | 375.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 22.26% | 25.59% |
| 3 | 115.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.82% | 7.12% |
| 4 | 90.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.34% | 5.47% |
| 5 | 87.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.16% | 5.21% |
| 6 | 66.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.91% | 4.01% |
| 7 | 61.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.62% | 4.05% |
| 8 | 60.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.56% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 73.65 ms | 81.75% | 367 | 16.43 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 90.08 ms | 66.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.09 ms | 62.96% | 72 | 5.93 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 16.02 ms | 119.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.35 ms | 70.83% | 2 | 969.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.32 ms | 415.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 926.00 us | 2346 | 523 | 22.29% | 76 | 361 | 0 | 34 | 1.07% | 1.07% |
| 2 | 490.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.56% | 1.64% |
| 3 | 430.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.49% | 2.14% |
| 4 | 418.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.48% | 2.62% |
| 5 | 395.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.45% | 3.08% |
| 6 | 375.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.43% | 3.52% |
| 7 | 363.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 3.94% |
| 8 | 343.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.39% | 4.34% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.98 ms | 1.68 ms | 1.41 ms | 83.96% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 78 | 3.42 ms | 1.41 ms | 1.24 ms | 88.26% | 11346 | 70.03% | 5 | 7 | 16200 | 2 |
| 3 | 38 | 3.83 ms | 1.18 ms | 999.00 us | 84.58% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 199 | 3.32 ms | 1.23 ms | 929.00 us | 75.58% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 5 | 49 | 3.34 ms | 1.06 ms | 883.00 us | 83.53% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 6 | 27 | 3.44 ms | 1.04 ms | 848.00 us | 81.85% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 20 | 3.35 ms | 1.14 ms | 841.00 us | 73.57% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 8 | 121 | 3.75 ms | 1.15 ms | 832.00 us | 72.47% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 117 | 3.28 ms | 1.08 ms | 827.00 us | 76.71% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 10 | 116 | 3.17 ms | 949.00 us | 800.00 us | 84.29% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 163 | 3.04 ms | 945.00 us | 776.00 us | 82.11% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 150 | 2.97 ms | 992.00 us | 764.00 us | 77.01% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.41 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 78 | 1.24 ms | 5 | 11346 | 5 | 0 | 0 | small |
| 3 | 38 | 999.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 199 | 929.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 5 | 49 | 883.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 6 | 27 | 848.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 20 | 841.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 8 | 121 | 832.00 us | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.75 ms | 216.00 us | 84.00 us | 496.00 us |
| 4-7 | 125 | 672 | 1751330 | 55.20 ms | 441.00 us | 82.00 us | 1.24 ms |
| 8-11 | 29 | 259 | 639834 | 20.30 ms | 699.00 us | 78.00 us | 1.41 ms |
| 12+ | 1 | 12 | 26041 | 848.00 us | 848.00 us | 70.00 us | 848.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 41.19 us | 36.00 us | 71.00 us | 891.00 us | 43.58 ms |
| background_clear | 1 ns | 0 ns | 0 ns | 1.00 us | 2.00 us |
| background_scan | 40.81 us | 36.00 us | 71.00 us | 890.00 us | 43.18 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 33.42 us | 31.00 us | 55.00 us | 230.00 us | 35.36 ms |
| quad_filter | 2.97 us | 3.00 us | 5.00 us | 22.00 us | 3.14 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2601 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 3.27 ms | 274.00 us | 989.00 us | 1.33 ms | 956.00 us | 111.00 us | 23.00 us | 44.00 us | 20882 | 8 | 44015 |
| 169 | 3.26 ms | 260.00 us | 982.00 us | 1.33 ms | 946.00 us | 118.00 us | 20.00 us | 54.00 us | 20835 | 12 | 29067 |
| 116 | 3.17 ms | 166.00 us | 995.00 us | 1.22 ms | 949.00 us | 105.00 us | 129.00 us | 51.00 us | 18987 | 6 | 40701 |
| 153 | 3.16 ms | 156.00 us | 982.00 us | 1.22 ms | 954.00 us | 118.00 us | 131.00 us | 46.00 us | 18634 | 11 | 28666 |
| 168 | 3.13 ms | 132.00 us | 984.00 us | 1.30 ms | 850.00 us | 116.00 us | 53.00 us | 150.00 us | 20310 | 10 | 25278 |
| 34 | 3.13 ms | 128.00 us | 985.00 us | 1.35 ms | 795.00 us | 115.00 us | 3.00 us | 205.00 us | 21715 | 8 | 22403 |
| 45 | 3.11 ms | 108.00 us | 992.00 us | 1.24 ms | 872.00 us | 108.00 us | 107.00 us | 128.00 us | 19890 | 11 | 24303 |
| 171 | 3.07 ms | 70.00 us | 986.00 us | 1.26 ms | 827.00 us | 114.00 us | 94.00 us | 173.00 us | 19474 | 9 | 23900 |
| 155 | 3.06 ms | 63.00 us | 983.00 us | 1.23 ms | 854.00 us | 117.00 us | 125.00 us | 146.00 us | 18632 | 10 | 27279 |
| 159 | 3.04 ms | 45.00 us | 995.00 us | 1.15 ms | 898.00 us | 105.00 us | 199.00 us | 102.00 us | 17262 | 12 | 26828 |
| 163 | 3.04 ms | 40.00 us | 1.00 ms | 1.09 ms | 945.00 us | 95.00 us | 261.00 us | 55.00 us | 16354 | 10 | 28709 |
| 56 | 3.04 ms | 35.00 us | 991.00 us | 1.29 ms | 752.00 us | 109.00 us | 59.00 us | 248.00 us | 19243 | 10 | 20519 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 12 | 226.33 | 979 |
| mask_excess_over_stage_target_us | 0 | 40.38 | 400 |
| ccl_excess_over_stage_target_us | 0 | 22.85 | 314 |
| roi_excess_over_stage_target_us | 0 | 60.79 | 684 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 10 |
| ccl | 15 |
| roi | 14 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.98 ms | mixed | 1.12 ms | 1.17 ms | 1.68 ms | -979.00 us | -22.00 us | 179.00 us | -684.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 83.96% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 38 | 3.83 ms | mixed | 982.00 us | 1.66 ms | 1.18 ms | -828.00 us | 118.00 us | -314.00 us | -181.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.58% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 161 | 3.81 ms | mixed | 1.43 ms | 1.15 ms | 1.24 ms | -814.00 us | -326.00 us | 200.00 us | -236.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.58% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 121 | 3.75 ms | mixed | 1.25 ms | 1.35 ms | 1.15 ms | -751.00 us | -146.00 us | -5.00 us | -148.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.47% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 27 | 3.44 ms | mixed | 1.01 ms | 1.39 ms | 1.04 ms | -439.00 us | 86.00 us | -38.00 us | -36.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.85% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 78 | 3.42 ms | roi_bound | 984.00 us | 1.02 ms | 1.41 ms | -416.00 us | 116.00 us | 325.00 us | -406.00 us | 3990 | 7 | 7 | 16200 | 5 | 70.03% | 88.26% | 2 | 1 | 15185 | 4407 | 10383 | 395 | 14372 | 11246 | 11246 | 0 | 0 | 468 | 417 |
| 20 | 3.35 ms | roi_bound | 989.00 us | 1.22 ms | 1.14 ms | -349.00 us | 111.00 us | 134.00 us | -143.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.57% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.34 ms | roi_bound | 983.00 us | 1.30 ms | 1.06 ms | -337.00 us | 117.00 us | 54.00 us | -57.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.53% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 199 | 3.32 ms | roi_bound | 1.03 ms | 1.06 ms | 1.23 ms | -323.00 us | 66.00 us | 292.00 us | -229.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 75.58% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 117 | 3.28 ms | roi_bound | 998.00 us | 1.20 ms | 1.08 ms | -276.00 us | 102.00 us | 152.00 us | -78.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.71% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 989.00 us | 1.33 ms | 956.00 us | -274.00 us | 111.00 us | 23.00 us | 44.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.82% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 982.00 us | 1.33 ms | 946.00 us | -260.00 us | 118.00 us | 20.00 us | 54.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.13% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 160 | 3.26 ms | roi_bound | 1.04 ms | 1.16 ms | 1.06 ms | -259.00 us | 62.00 us | 189.00 us | -60.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.05% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 28 | 3.22 ms | ccl_bound | 995.00 us | 1.46 ms | 763.00 us | -216.00 us | 105.00 us | -107.00 us | 237.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.73% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 0 | 3.21 ms | mask_bound | 1.23 ms | 1.19 ms | 792.00 us | -215.00 us | -132.00 us | 160.00 us | 208.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.86% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 36 | 3.18 ms | ccl_bound | 1.05 ms | 1.36 ms | 763.00 us | -176.00 us | 50.00 us | -12.00 us | 237.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.56% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 116 | 3.17 ms | aggregate_under_stage_targets | 995.00 us | 1.22 ms | 949.00 us | -166.00 us | 105.00 us | 129.00 us | 51.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.29% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 3.16 ms | aggregate_under_stage_targets | 982.00 us | 1.22 ms | 954.00 us | -156.00 us | 118.00 us | 131.00 us | 46.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 69.07% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 13 | 3.15 ms | roi_bound | 984.00 us | 1.05 ms | 1.11 ms | -145.00 us | 116.00 us | 302.00 us | -113.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.93% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 60 | 3.13 ms | mask_bound | 1.30 ms | 1.28 ms | 549.00 us | -132.00 us | -203.00 us | 71.00 us | 451.00 us | 4761 | 6 | 6 | 15492 | 4 | 78.01% | 72.67% | 2 | 0 | 18562 | 5319 | 12719 | 524 | 17750 | 13844 | 13844 | 0 | 0 | 601 | 558 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 41 | 3.12 ms | mask_bound | 1.50 ms | 1.29 ms | 334.00 us | -124.00 us | -400.00 us | 61.00 us | 666.00 us | 5428 | 5 | 5 | 8385 | 5 | 100.00% | 85.92% | 0 | 0 | 20105 | 5976 | 13624 | 505 | 19281 | 14713 | 14713 | 0 | 0 | 584 | 548 |
| 161 | 3.81 ms | mixed | 1.43 ms | 1.15 ms | 1.24 ms | -814.00 us | -326.00 us | 200.00 us | -236.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.58% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 180 | 3.13 ms | mask_bound | 1.42 ms | 1.21 ms | 494.00 us | -131.00 us | -323.00 us | 137.00 us | 506.00 us | 4521 | 7 | 7 | 16894 | 5 | 50.16% | 54.25% | 2 | 2 | 18469 | 5159 | 12707 | 603 | 17646 | 14023 | 14023 | 0 | 0 | 713 | 638 |
| 80 | 2.79 ms | on_target | 1.38 ms | 1.09 ms | 310.00 us | 214.00 us | -280.00 us | 256.00 us | 690.00 us | 4750 | 4 | 4 | 10333 | 2 | 53.02% | 58.06% | 2 | 1 | 16609 | 5184 | 11019 | 406 | 15796 | 11904 | 11904 | 0 | 0 | 479 | 434 |
| 60 | 3.13 ms | mask_bound | 1.30 ms | 1.28 ms | 549.00 us | -132.00 us | -203.00 us | 71.00 us | 451.00 us | 4761 | 6 | 6 | 15492 | 4 | 78.01% | 72.67% | 2 | 0 | 18562 | 5319 | 12719 | 524 | 17750 | 13844 | 13844 | 0 | 0 | 601 | 558 |
| 121 | 3.75 ms | mixed | 1.25 ms | 1.35 ms | 1.15 ms | -751.00 us | -146.00 us | -5.00 us | -148.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.47% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 0 | 3.21 ms | mask_bound | 1.23 ms | 1.19 ms | 792.00 us | -215.00 us | -132.00 us | 160.00 us | 208.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.86% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 64 | 2.51 ms | on_target | 1.12 ms | 1.11 ms | 277.00 us | 486.00 us | -25.00 us | 240.00 us | 723.00 us | 4211 | 4 | 4 | 7817 | 3 | 74.09% | 71.11% | 1 | 1 | 16941 | 4684 | 11801 | 456 | 16109 | 12772 | 12772 | 0 | 0 | 515 | 473 |
| 21 | 3.06 ms | mask_bound | 1.12 ms | 1.17 ms | 765.00 us | -58.00 us | -23.00 us | 180.00 us | 235.00 us | 3923 | 9 | 9 | 20225 | 8 | 92.24% | 79.86% | 1 | 0 | 18320 | 4481 | 13335 | 504 | 17511 | 14438 | 14438 | 0 | 0 | 599 | 558 |
| 3 | 3.98 ms | mixed | 1.12 ms | 1.17 ms | 1.68 ms | -979.00 us | -22.00 us | 179.00 us | -684.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 83.96% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 178 | 2.93 ms | on_target | 1.07 ms | 1.14 ms | 728.00 us | 69.00 us | 33.00 us | 215.00 us | 272.00 us | 3958 | 10 | 10 | 22828 | 6 | 49.90% | 58.51% | 4 | 1 | 17335 | 4538 | 12256 | 541 | 16506 | 13452 | 13452 | 0 | 0 | 655 | 580 |
| 104 | 2.54 ms | on_target | 1.06 ms | 987.00 us | 490.00 us | 460.00 us | 37.00 us | 363.00 us | 510.00 us | 3583 | 6 | 6 | 16331 | 3 | 43.04% | 50.00% | 3 | 1 | 14762 | 3981 | 10401 | 380 | 13942 | 11217 | 11217 | 0 | 0 | 436 | 398 |
| 59 | 2.60 ms | on_target | 1.06 ms | 1.18 ms | 359.00 us | 398.00 us | 39.00 us | 168.00 us | 641.00 us | 4254 | 5 | 5 | 9566 | 3 | 64.39% | 61.55% | 2 | 0 | 17434 | 4738 | 12237 | 459 | 16621 | 13230 | 13230 | 0 | 0 | 534 | 484 |
| 82 | 2.40 ms | on_target | 1.05 ms | 1.02 ms | 328.00 us | 597.00 us | 47.00 us | 329.00 us | 672.00 us | 4197 | 4 | 4 | 9370 | 3 | 73.85% | 68.59% | 1 | 1 | 15321 | 4623 | 10308 | 390 | 14543 | 11166 | 11166 | 0 | 0 | 468 | 426 |
| 106 | 2.74 ms | on_target | 1.05 ms | 1.08 ms | 606.00 us | 261.00 us | 47.00 us | 271.00 us | 394.00 us | 3997 | 8 | 8 | 20583 | 4 | 47.12% | 50.49% | 4 | 0 | 15893 | 4487 | 10938 | 468 | 15056 | 11943 | 11943 | 0 | 0 | 537 | 490 |
| 36 | 3.18 ms | ccl_bound | 1.05 ms | 1.36 ms | 763.00 us | -176.00 us | 50.00 us | -12.00 us | 237.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.56% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 55 | 2.99 ms | on_target | 1.05 ms | 1.29 ms | 645.00 us | 14.00 us | 51.00 us | 59.00 us | 355.00 us | 5482 | 9 | 9 | 18187 | 7 | 83.48% | 77.20% | 2 | 1 | 19908 | 6051 | 13352 | 505 | 19083 | 14469 | 14469 | 0 | 0 | 612 | 569 |
| 179 | 2.89 ms | on_target | 1.04 ms | 1.12 ms | 724.00 us | 106.00 us | 56.00 us | 225.00 us | 276.00 us | 4054 | 9 | 9 | 23237 | 6 | 57.29% | 61.46% | 3 | 2 | 17531 | 4647 | 12306 | 578 | 16691 | 13556 | 13556 | 0 | 0 | 672 | 593 |
| 79 | 2.49 ms | on_target | 1.04 ms | 1.08 ms | 367.00 us | 510.00 us | 61.00 us | 267.00 us | 633.00 us | 4592 | 5 | 5 | 11854 | 3 | 58.23% | 61.30% | 2 | 2 | 16154 | 4989 | 10788 | 377 | 15343 | 11606 | 11606 | 0 | 0 | 441 | 397 |
| 140 | 2.67 ms | on_target | 1.04 ms | 1.26 ms | 376.00 us | 329.00 us | 61.00 us | 94.00 us | 624.00 us | 5605 | 4 | 4 | 11681 | 3 | 60.00% | 63.82% | 1 | 1 | 18954 | 6177 | 12229 | 548 | 18182 | 13405 | 13405 | 0 | 0 | 628 | 572 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 982.00 us | 1.66 ms | 1.18 ms | -828.00 us | 118.00 us | -314.00 us | -181.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.58% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 58 | 3.11 ms | ccl_bound | 983.00 us | 1.56 ms | 568.00 us | -114.00 us | 117.00 us | -212.00 us | 432.00 us | 4394 | 6 | 6 | 11564 | 4 | 71.28% | 70.24% | 2 | 1 | 17710 | 4902 | 12327 | 481 | 16913 | 13370 | 13370 | 0 | 0 | 562 | 508 |
| 39 | 3.00 ms | on_target | 1.00 ms | 1.55 ms | 443.00 us | 1.00 us | 97.00 us | -202.00 us | 557.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.36% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.22 ms | ccl_bound | 995.00 us | 1.46 ms | 763.00 us | -216.00 us | 105.00 us | -107.00 us | 237.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.73% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.08 ms | ccl_bound | 1.01 ms | 1.44 ms | 628.00 us | -82.00 us | 90.00 us | -93.00 us | 372.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.22% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.94 ms | on_target | 985.00 us | 1.43 ms | 526.00 us | 57.00 us | 115.00 us | -81.00 us | 474.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.41% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 2.91 ms | on_target | 1.00 ms | 1.42 ms | 482.00 us | 90.00 us | 95.00 us | -71.00 us | 518.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.32% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 40 | 3.03 ms | ccl_bound | 1.02 ms | 1.41 ms | 594.00 us | -26.00 us | 76.00 us | -57.00 us | 406.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.35% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 30 | 3.09 ms | ccl_bound | 982.00 us | 1.40 ms | 701.00 us | -88.00 us | 118.00 us | -53.00 us | 299.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.87% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 32 | 2.70 ms | on_target | 984.00 us | 1.39 ms | 326.00 us | 296.00 us | 116.00 us | -42.00 us | 674.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 88.03% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 27 | 3.44 ms | mixed | 1.01 ms | 1.39 ms | 1.04 ms | -439.00 us | 86.00 us | -38.00 us | -36.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.85% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.00 ms | on_target | 997.00 us | 1.37 ms | 627.00 us | 2.00 us | 103.00 us | -23.00 us | 373.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.78% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 36 | 3.18 ms | ccl_bound | 1.05 ms | 1.36 ms | 763.00 us | -176.00 us | 50.00 us | -12.00 us | 237.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.56% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 121 | 3.75 ms | mixed | 1.25 ms | 1.35 ms | 1.15 ms | -751.00 us | -146.00 us | -5.00 us | -148.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.47% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 33 | 2.87 ms | on_target | 980.00 us | 1.35 ms | 536.00 us | 135.00 us | 120.00 us | 2.00 us | 464.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.77% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 34 | 3.13 ms | aggregate_under_stage_targets | 985.00 us | 1.35 ms | 795.00 us | -128.00 us | 115.00 us | 3.00 us | 205.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.91% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 123 | 2.92 ms | on_target | 1.00 ms | 1.34 ms | 581.00 us | 75.00 us | 99.00 us | 9.00 us | 419.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.38% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 120 | 2.97 ms | on_target | 1.02 ms | 1.34 ms | 612.00 us | 30.00 us | 81.00 us | 12.00 us | 388.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 85.45% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 982.00 us | 1.33 ms | 946.00 us | -260.00 us | 118.00 us | 20.00 us | 54.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.13% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 989.00 us | 1.33 ms | 956.00 us | -274.00 us | 111.00 us | 23.00 us | 44.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.82% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.98 ms | mixed | 1.12 ms | 1.17 ms | 1.68 ms | -979.00 us | -22.00 us | 179.00 us | -684.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 83.96% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 78 | 3.42 ms | roi_bound | 984.00 us | 1.02 ms | 1.41 ms | -416.00 us | 116.00 us | 325.00 us | -406.00 us | 3990 | 7 | 7 | 16200 | 5 | 70.03% | 88.26% | 2 | 1 | 15185 | 4407 | 10383 | 395 | 14372 | 11246 | 11246 | 0 | 0 | 468 | 417 |
| 161 | 3.81 ms | mixed | 1.43 ms | 1.15 ms | 1.24 ms | -814.00 us | -326.00 us | 200.00 us | -236.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.58% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.32 ms | roi_bound | 1.03 ms | 1.06 ms | 1.23 ms | -323.00 us | 66.00 us | 292.00 us | -229.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 75.58% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.83 ms | mixed | 982.00 us | 1.66 ms | 1.18 ms | -828.00 us | 118.00 us | -314.00 us | -181.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.58% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 3.75 ms | mixed | 1.25 ms | 1.35 ms | 1.15 ms | -751.00 us | -146.00 us | -5.00 us | -148.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.47% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 3.35 ms | roi_bound | 989.00 us | 1.22 ms | 1.14 ms | -349.00 us | 111.00 us | 134.00 us | -143.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.57% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 3.15 ms | roi_bound | 984.00 us | 1.05 ms | 1.11 ms | -145.00 us | 116.00 us | 302.00 us | -113.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.93% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.28 ms | roi_bound | 998.00 us | 1.20 ms | 1.08 ms | -276.00 us | 102.00 us | 152.00 us | -78.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.71% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 3.26 ms | roi_bound | 1.04 ms | 1.16 ms | 1.06 ms | -259.00 us | 62.00 us | 189.00 us | -60.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.05% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 49 | 3.34 ms | roi_bound | 983.00 us | 1.30 ms | 1.06 ms | -337.00 us | 117.00 us | 54.00 us | -57.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.53% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 3.44 ms | mixed | 1.01 ms | 1.39 ms | 1.04 ms | -439.00 us | 86.00 us | -38.00 us | -36.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.85% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 2.97 ms | on_target | 982.00 us | 999.00 us | 992.00 us | 26.00 us | 118.00 us | 351.00 us | 8.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.01% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 989.00 us | 1.33 ms | 956.00 us | -274.00 us | 111.00 us | 23.00 us | 44.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.82% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 153 | 3.16 ms | aggregate_under_stage_targets | 982.00 us | 1.22 ms | 954.00 us | -156.00 us | 118.00 us | 131.00 us | 46.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 69.07% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 3.17 ms | aggregate_under_stage_targets | 995.00 us | 1.22 ms | 949.00 us | -166.00 us | 105.00 us | 129.00 us | 51.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.29% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 982.00 us | 1.33 ms | 946.00 us | -260.00 us | 118.00 us | 20.00 us | 54.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.13% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 163 | 3.04 ms | aggregate_under_stage_targets | 1.00 ms | 1.09 ms | 945.00 us | -40.00 us | 95.00 us | 261.00 us | 55.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 82.11% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 130 | 2.99 ms | on_target | 986.00 us | 1.06 ms | 942.00 us | 11.00 us | 114.00 us | 290.00 us | 58.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 65.92% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 157 | 3.02 ms | aggregate_under_stage_targets | 981.00 us | 1.10 ms | 936.00 us | -21.00 us | 119.00 us | 247.00 us | 64.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 60.04% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.75 ms | mixed | 1.25 ms | 1.35 ms | 1.15 ms | -751.00 us | -146.00 us | -5.00 us | -148.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.47% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.98 ms | mixed | 1.12 ms | 1.17 ms | 1.68 ms | -979.00 us | -22.00 us | 179.00 us | -684.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 83.96% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.28 ms | roi_bound | 998.00 us | 1.20 ms | 1.08 ms | -276.00 us | 102.00 us | 152.00 us | -78.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.71% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 989.00 us | 1.33 ms | 956.00 us | -274.00 us | 111.00 us | 23.00 us | 44.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.82% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.99 ms | on_target | 986.00 us | 1.06 ms | 942.00 us | 11.00 us | 114.00 us | 290.00 us | 58.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 65.92% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.96 ms | on_target | 990.00 us | 1.13 ms | 835.00 us | 42.00 us | 110.00 us | 218.00 us | 165.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 57.72% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.17 ms | aggregate_under_stage_targets | 995.00 us | 1.22 ms | 949.00 us | -166.00 us | 105.00 us | 129.00 us | 51.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.29% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.81 ms | mixed | 1.43 ms | 1.15 ms | 1.24 ms | -814.00 us | -326.00 us | 200.00 us | -236.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.58% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.79 ms | on_target | 989.00 us | 1.01 ms | 789.00 us | 212.00 us | 111.00 us | 340.00 us | 211.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 62.86% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.32 ms | roi_bound | 1.03 ms | 1.06 ms | 1.23 ms | -323.00 us | 66.00 us | 292.00 us | -229.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 75.58% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.26 ms | roi_bound | 1.04 ms | 1.16 ms | 1.06 ms | -259.00 us | 62.00 us | 189.00 us | -60.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.05% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.15 ms | roi_bound | 984.00 us | 1.05 ms | 1.11 ms | -145.00 us | 116.00 us | 302.00 us | -113.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.93% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.02 ms | aggregate_under_stage_targets | 981.00 us | 1.10 ms | 936.00 us | -21.00 us | 119.00 us | 247.00 us | 64.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 60.04% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.35 ms | roi_bound | 989.00 us | 1.22 ms | 1.14 ms | -349.00 us | 111.00 us | 134.00 us | -143.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.57% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.34 ms | roi_bound | 983.00 us | 1.30 ms | 1.06 ms | -337.00 us | 117.00 us | 54.00 us | -57.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.53% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.83 ms | mixed | 982.00 us | 1.66 ms | 1.18 ms | -828.00 us | 118.00 us | -314.00 us | -181.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.58% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.90 ms | on_target | 983.00 us | 1.04 ms | 875.00 us | 104.00 us | 117.00 us | 312.00 us | 125.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 86.05% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.97 ms | on_target | 982.00 us | 999.00 us | 992.00 us | 26.00 us | 118.00 us | 351.00 us | 8.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.01% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.75 ms | on_target | 984.00 us | 1.03 ms | 738.00 us | 251.00 us | 116.00 us | 324.00 us | 262.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 52.98% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 982.00 us | 1.33 ms | 946.00 us | -260.00 us | 118.00 us | 20.00 us | 54.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.13% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 982.00 us | 1.66 ms | 1.18 ms | -828.00 us | 118.00 us | -314.00 us | -181.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.58% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 3.00 ms | on_target | 1.00 ms | 1.55 ms | 443.00 us | 1.00 us | 97.00 us | -202.00 us | 557.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.36% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.22 ms | ccl_bound | 995.00 us | 1.46 ms | 763.00 us | -216.00 us | 105.00 us | -107.00 us | 237.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.73% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.91 ms | on_target | 1.00 ms | 1.42 ms | 482.00 us | 90.00 us | 95.00 us | -71.00 us | 518.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.32% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.08 ms | ccl_bound | 1.01 ms | 1.44 ms | 628.00 us | -82.00 us | 90.00 us | -93.00 us | 372.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.22% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.94 ms | on_target | 985.00 us | 1.43 ms | 526.00 us | 57.00 us | 115.00 us | -81.00 us | 474.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.41% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 982.00 us | 1.33 ms | 946.00 us | -260.00 us | 118.00 us | 20.00 us | 54.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.13% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.09 ms | ccl_bound | 982.00 us | 1.40 ms | 701.00 us | -88.00 us | 118.00 us | -53.00 us | 299.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.87% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 3.03 ms | ccl_bound | 1.02 ms | 1.41 ms | 594.00 us | -26.00 us | 76.00 us | -57.00 us | 406.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.35% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 989.00 us | 1.33 ms | 956.00 us | -274.00 us | 111.00 us | 23.00 us | 44.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.82% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.13 ms | aggregate_under_stage_targets | 984.00 us | 1.30 ms | 850.00 us | -132.00 us | 116.00 us | 53.00 us | 150.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 67.05% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.70 ms | on_target | 984.00 us | 1.39 ms | 326.00 us | 296.00 us | 116.00 us | -42.00 us | 674.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 88.03% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.92 ms | on_target | 1.00 ms | 1.34 ms | 581.00 us | 75.00 us | 99.00 us | 9.00 us | 419.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.38% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.88 ms | on_target | 987.00 us | 1.28 ms | 618.00 us | 115.00 us | 113.00 us | 71.00 us | 382.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 55.01% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.44 ms | mixed | 1.01 ms | 1.39 ms | 1.04 ms | -439.00 us | 86.00 us | -38.00 us | -36.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.85% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.18 ms | ccl_bound | 1.05 ms | 1.36 ms | 763.00 us | -176.00 us | 50.00 us | -12.00 us | 237.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.56% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.07 ms | aggregate_under_stage_targets | 986.00 us | 1.26 ms | 827.00 us | -70.00 us | 114.00 us | 94.00 us | 173.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.89% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.97 ms | on_target | 1.02 ms | 1.34 ms | 612.00 us | 30.00 us | 81.00 us | 12.00 us | 388.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 85.45% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.00 ms | on_target | 997.00 us | 1.37 ms | 627.00 us | 2.00 us | 103.00 us | -23.00 us | 373.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.78% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.87 ms | on_target | 980.00 us | 1.35 ms | 536.00 us | 135.00 us | 120.00 us | 2.00 us | 464.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.77% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 982.00 us | 1.66 ms | 1.18 ms | -828.00 us | 118.00 us | -314.00 us | -181.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.58% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 3.00 ms | on_target | 1.00 ms | 1.55 ms | 443.00 us | 1.00 us | 97.00 us | -202.00 us | 557.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.36% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.22 ms | ccl_bound | 995.00 us | 1.46 ms | 763.00 us | -216.00 us | 105.00 us | -107.00 us | 237.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.73% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.08 ms | ccl_bound | 1.01 ms | 1.44 ms | 628.00 us | -82.00 us | 90.00 us | -93.00 us | 372.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.22% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.91 ms | on_target | 1.00 ms | 1.42 ms | 482.00 us | 90.00 us | 95.00 us | -71.00 us | 518.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.32% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.94 ms | on_target | 985.00 us | 1.43 ms | 526.00 us | 57.00 us | 115.00 us | -81.00 us | 474.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.41% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.09 ms | ccl_bound | 982.00 us | 1.40 ms | 701.00 us | -88.00 us | 118.00 us | -53.00 us | 299.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.87% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.44 ms | mixed | 1.01 ms | 1.39 ms | 1.04 ms | -439.00 us | 86.00 us | -38.00 us | -36.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.85% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.00 ms | on_target | 997.00 us | 1.37 ms | 627.00 us | 2.00 us | 103.00 us | -23.00 us | 373.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.78% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.70 ms | on_target | 984.00 us | 1.39 ms | 326.00 us | 296.00 us | 116.00 us | -42.00 us | 674.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 88.03% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.18 ms | ccl_bound | 1.05 ms | 1.36 ms | 763.00 us | -176.00 us | 50.00 us | -12.00 us | 237.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.56% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.13 ms | aggregate_under_stage_targets | 985.00 us | 1.35 ms | 795.00 us | -128.00 us | 115.00 us | 3.00 us | 205.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.91% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.87 ms | on_target | 980.00 us | 1.35 ms | 536.00 us | 135.00 us | 120.00 us | 2.00 us | 464.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.77% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 3.03 ms | ccl_bound | 1.02 ms | 1.41 ms | 594.00 us | -26.00 us | 76.00 us | -57.00 us | 406.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.35% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 989.00 us | 1.33 ms | 956.00 us | -274.00 us | 111.00 us | 23.00 us | 44.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.82% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 982.00 us | 1.33 ms | 946.00 us | -260.00 us | 118.00 us | 20.00 us | 54.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.13% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.92 ms | on_target | 1.00 ms | 1.34 ms | 581.00 us | 75.00 us | 99.00 us | 9.00 us | 419.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.38% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.80 ms | on_target | 981.00 us | 1.31 ms | 503.00 us | 202.00 us | 119.00 us | 37.00 us | 497.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.35% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.97 ms | on_target | 1.02 ms | 1.34 ms | 612.00 us | 30.00 us | 81.00 us | 12.00 us | 388.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 85.45% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.89 ms | on_target | 984.00 us | 1.30 ms | 603.00 us | 114.00 us | 116.00 us | 53.00 us | 397.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 70.81% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

