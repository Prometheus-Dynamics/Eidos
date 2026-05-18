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
| estimated_total | 2.78 ms | 2.76 ms | 3.33 ms | 4.20 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 997.53 us | 975.98 us | 1.09 ms | 1.68 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.15 ms | 1.13 ms | 1.40 ms | 1.67 ms |
| run_length_ccl_scan | 1.12 ms | 1.10 ms | 1.36 ms | 1.62 ms |
| run_length_ccl_finalize | 27.83 us | 27.43 us | 37.56 us | 53.09 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 27.83 us | 27.43 us | 37.56 us | 53.09 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 636.99 us | 611.52 us | 1.07 ms | 2.16 ms |
| roi_decode | 10.02 us | 9.28 us | 18.54 us | 28.15 us |
| roi_prefilter_candidate_decode_total | 647.53 us | 613.85 us | 1.08 ms | 2.17 ms |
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
| > 2.50 ms | 161 |
| > 3.00 ms | 36 |
| > 3.50 ms | 4 |
| > 4.00 ms | 1 |
| real max | 4.20 ms |
| diagnostic max without single slowest frame | 3.82 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 5 |
| ccl_bound | 6 |
| roi_bound | 9 |
| mixed | 3 |
| aggregate_under_stage_targets | 13 |
| total | 36 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 5 |
| ccl | 6 |
| roi | 9 |
| mask+ccl | 0 |
| mask+roi | 1 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 13 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 36 |
| avg_zero_quad_area_share | 74.67% |
| avg_zero_quad_time_share | 69.36% |
| frames_zero_quad_area_ge_75pct | 20 |
| frames_zero_quad_time_ge_75pct | 16 |
| avg_zero_quad_rois | 7.47 |

| Cause | Frames | Avg Zero-Quad Area | Avg Zero-Quad Time | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: |
| mask_bound | 5 | 72.39% | 64.95% | 1 |
| ccl_bound | 6 | 88.09% | 77.97% | 4 |
| roi_bound | 9 | 69.65% | 66.66% | 4 |
| mixed | 3 | 93.55% | 83.62% | 3 |
| aggregate_under_stage_targets | 13 | 68.46% | 65.66% | 4 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 164 | 4.20 ms | 970.00 us | 1.07 ms | 2.16 ms | 16042 | 29.49% | 67.28% | 3.21% | 11 | 28866 | 11 | 28866 | 6900 | 9 | 81.06% | 89.12% | 4197 |
| ccl | 38 | 3.82 ms | 971.00 us | 1.67 ms | 1.18 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.88% | 7905 |
| roi | 164 | 4.20 ms | 970.00 us | 1.07 ms | 2.16 ms | 16042 | 29.49% | 67.28% | 3.21% | 11 | 28866 | 11 | 28866 | 6900 | 9 | 81.06% | 89.12% | 4197 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 164 | 4.20 ms | 1.07 ms | 2.16 ms | 16042 | 4732 | 10794 | 516 | 29.49% | 67.28% | 3.21% | 11 | 28866 | 11 | 28866 | 6900 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | 1.67 ms | 1.18 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 164 | 4.20 ms | 1.07 ms | 2.16 ms | 16042 | 4732 | 10794 | 516 | 29.49% | 67.28% | 3.21% | 11 | 28866 | 11 | 28866 | 6900 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 164 | 4.20 ms | 970.00 us | 1.07 ms | 2.16 ms | 11 | 28866 | 11 | 28866 | 2624 | 6900 | 9 | 81.06% | 89.12% | 2 | 4197 | 16042 | 29.49% | 67.28% | 3.21% |
| 3 | 3.82 ms | 1.11 ms | 1.11 ms | 1.60 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.51% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.34 ms | 963.00 us | 1.15 ms | 1.23 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 41.30% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.21 ms | 964.00 us | 1.03 ms | 1.21 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 76.38% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.15 ms | 990.00 us | 1.05 ms | 1.11 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 66.84% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 164
- roi_time: 2.16 ms
- merged_rois: 11
- merged_roi_area: 28866
- largest_roi_area: 6900

| Rank | ROI Area | Share |
| ---: | ---: | ---: |
| 1 | 6900 | 23.90% |
| 2 | 4416 | 15.29% |
| 3 | 3575 | 12.38% |
| 4 | 2808 | 9.72% |
| 5 | 2508 | 8.68% |
| 6 | 1890 | 6.54% |
| 7 | 1505 | 5.21% |
| 8 | 1392 | 4.82% |


## Worst ROI Frame Timing Breakdown

- frame: 164
- roi_time: 2.16 ms
- merged_rois: 11
- merged_roi_area: 28866

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 1.27 ms | 1360 | 394 | 28.97% | 72 | 445 | 2 | 32 | 0 | 58.65% | 4.71% |
| 2 | 158.00 us | 4416 | 1436 | 32.51% | 296 | 1408 | 0 | 69 | 0 | 7.31% | 15.29% |
| 3 | 120.00 us | 6900 | 1866 | 27.04% | 375 | 1623 | 2 | 67 | 0 | 5.55% | 23.90% |
| 4 | 88.00 us | 2808 | 935 | 33.29% | 208 | 668 | 0 | 72 | 0 | 4.07% | 9.72% |
| 5 | 79.00 us | 2508 | 904 | 36.04% | 193 | 648 | 0 | 57 | 0 | 3.65% | 8.68% |
| 6 | 62.00 us | 1505 | 443 | 29.43% | 94 | 496 | 0 | 35 | 0 | 2.87% | 5.21% |
| 7 | 57.00 us | 1288 | 427 | 33.15% | 121 | 364 | 0 | 46 | 0 | 2.63% | 4.46% |
| 8 | 53.00 us | 3575 | 1403 | 39.24% | 280 | 982 | 0 | 65 | 1 | 2.45% | 12.38% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 73.66 ms | 81.76% | 367 | 16.43 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 90.08 ms | 66.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.04 ms | 62.13% | 72 | 6.12 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 16.16 ms | 120.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.33 ms | 70.98% | 2 | 953.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.28 ms | 410.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 1.27 ms | 1360 | 394 | 28.97% | 72 | 445 | 2 | 32 | 1.47% | 1.47% |
| 2 | 488.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.56% | 2.04% |
| 3 | 428.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.49% | 2.53% |
| 4 | 427.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 3.03% |
| 5 | 393.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.45% | 3.49% |
| 6 | 361.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.41% | 3.91% |
| 7 | 341.00 us | 4085 | 858 | 21.00% | 251 | 955 | 0 | 95 | 0.39% | 4.30% |
| 8 | 341.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.39% | 4.70% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 164 | 4.20 ms | 2.16 ms | 1.93 ms | 89.12% | 23401 | 81.06% | 9 | 11 | 28866 | 2 |
| 2 | 3 | 3.82 ms | 1.60 ms | 1.37 ms | 85.51% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 3 | 38 | 3.82 ms | 1.18 ms | 1.00 ms | 84.88% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 199 | 3.21 ms | 1.21 ms | 925.00 us | 76.38% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 5 | 49 | 3.34 ms | 1.07 ms | 895.00 us | 83.72% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 6 | 27 | 3.46 ms | 1.05 ms | 845.00 us | 80.47% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 121 | 3.40 ms | 1.14 ms | 837.00 us | 73.42% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 8 | 20 | 3.33 ms | 1.13 ms | 837.00 us | 73.80% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 9 | 117 | 3.26 ms | 1.07 ms | 822.00 us | 76.60% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 10 | 116 | 3.16 ms | 945.00 us | 798.00 us | 84.44% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 163 | 2.99 ms | 934.00 us | 768.00 us | 82.22% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 7 | 3.48 ms | 883.00 us | 759.00 us | 85.95% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 164 | 1.93 ms | 9 | 23401 | 7 | 2 | 0 | small |
| 2 | 3 | 1.37 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 3 | 38 | 1.00 ms | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 199 | 925.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 5 | 49 | 895.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 6 | 27 | 845.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 121 | 837.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 8 | 20 | 837.00 us | 10 | 26715 | 9 | 1 | 0 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.88 ms | 219.00 us | 85.00 us | 525.00 us |
| 4-7 | 125 | 672 | 1751330 | 53.90 ms | 431.00 us | 80.00 us | 837.00 us |
| 8-11 | 29 | 259 | 639834 | 21.41 ms | 738.00 us | 82.00 us | 1.93 ms |
| 12+ | 1 | 12 | 26041 | 845.00 us | 845.00 us | 70.00 us | 845.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 41.66 us | 36.00 us | 71.00 us | 1.23 ms | 44.07 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 41.32 us | 36.00 us | 71.00 us | 1.23 ms | 43.71 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 33.07 us | 30.00 us | 54.00 us | 228.00 us | 34.99 ms |
| quad_filter | 2.95 us | 3.00 us | 5.00 us | 15.00 us | 3.12 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2316 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 3.29 ms | 291.00 us | 978.00 us | 1.35 ms | 965.00 us | 122.00 us | 4.00 us | 35.00 us | 20882 | 8 | 44015 |
| 169 | 3.24 ms | 241.00 us | 968.00 us | 1.34 ms | 931.00 us | 132.00 us | 9.00 us | 69.00 us | 20835 | 12 | 29067 |
| 116 | 3.16 ms | 160.00 us | 988.00 us | 1.23 ms | 945.00 us | 112.00 us | 123.00 us | 55.00 us | 18987 | 6 | 40701 |
| 45 | 3.15 ms | 148.00 us | 991.00 us | 1.28 ms | 872.00 us | 109.00 us | 65.00 us | 128.00 us | 19890 | 11 | 24303 |
| 168 | 3.14 ms | 141.00 us | 988.00 us | 1.31 ms | 841.00 us | 112.00 us | 39.00 us | 159.00 us | 20310 | 10 | 25278 |
| 153 | 3.14 ms | 137.00 us | 966.00 us | 1.21 ms | 961.00 us | 134.00 us | 141.00 us | 39.00 us | 18634 | 11 | 28666 |
| 44 | 3.08 ms | 80.00 us | 1.00 ms | 1.27 ms | 807.00 us | 98.00 us | 80.00 us | 193.00 us | 18720 | 7 | 18036 |
| 171 | 3.07 ms | 72.00 us | 981.00 us | 1.27 ms | 824.00 us | 119.00 us | 84.00 us | 176.00 us | 19474 | 9 | 23900 |
| 167 | 3.05 ms | 48.00 us | 986.00 us | 1.21 ms | 853.00 us | 114.00 us | 142.00 us | 147.00 us | 18612 | 11 | 23963 |
| 155 | 3.03 ms | 33.00 us | 965.00 us | 1.22 ms | 846.00 us | 135.00 us | 129.00 us | 154.00 us | 18632 | 10 | 27279 |
| 157 | 3.02 ms | 21.00 us | 976.00 us | 1.11 ms | 934.00 us | 124.00 us | 241.00 us | 66.00 us | 16723 | 12 | 34474 |
| 70 | 3.01 ms | 10.00 us | 986.00 us | 1.13 ms | 897.00 us | 114.00 us | 224.00 us | 103.00 us | 17116 | 10 | 25338 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 8 | 260.78 | 1199 |
| mask_excess_over_stage_target_us | 0 | 46.22 | 581 |
| ccl_excess_over_stage_target_us | 0 | 21.44 | 315 |
| roi_excess_over_stage_target_us | 0 | 83.25 | 1160 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 6 |
| ccl | 15 |
| roi | 15 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 164 | 4.20 ms | roi_bound | 970.00 us | 1.07 ms | 2.16 ms | -1.20 ms | 130.00 us | 282.00 us | -1.16 ms | 4197 | 11 | 11 | 28866 | 9 | 81.06% | 89.12% | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |
| 38 | 3.82 ms | mixed | 971.00 us | 1.67 ms | 1.18 ms | -822.00 us | 129.00 us | -315.00 us | -184.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.88% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.82 ms | mixed | 1.11 ms | 1.11 ms | 1.60 ms | -819.00 us | -7.00 us | 240.00 us | -602.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.51% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 5 | 3.55 ms | mask_bound | 1.68 ms | 1.12 ms | 751.00 us | -551.00 us | -581.00 us | 232.00 us | 249.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 63.64% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 7 | 3.48 ms | mask_bound | 1.53 ms | 1.07 ms | 883.00 us | -485.00 us | -433.00 us | 282.00 us | 117.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 85.95% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 27 | 3.46 ms | mixed | 1.01 ms | 1.41 ms | 1.05 ms | -464.00 us | 94.00 us | -58.00 us | -50.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.47% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 3.40 ms | roi_bound | 970.00 us | 1.29 ms | 1.14 ms | -397.00 us | 130.00 us | 64.00 us | -140.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.42% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 3.34 ms | roi_bound | 980.00 us | 1.29 ms | 1.07 ms | -343.00 us | 120.00 us | 57.00 us | -69.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.72% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 161 | 3.34 ms | roi_bound | 963.00 us | 1.15 ms | 1.23 ms | -338.00 us | 137.00 us | 205.00 us | -230.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.30% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 3.33 ms | roi_bound | 984.00 us | 1.22 ms | 1.13 ms | -334.00 us | 116.00 us | 135.00 us | -134.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.80% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 978.00 us | 1.35 ms | 965.00 us | -291.00 us | 122.00 us | 4.00 us | 35.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.75% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 126 | 3.29 ms | mask_bound | 1.24 ms | 1.21 ms | 844.00 us | -290.00 us | -138.00 us | 143.00 us | 156.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 56.87% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 117 | 3.26 ms | roi_bound | 983.00 us | 1.21 ms | 1.07 ms | -264.00 us | 117.00 us | 143.00 us | -73.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.60% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 0 | 3.26 ms | mask_bound | 1.27 ms | 1.20 ms | 794.00 us | -260.00 us | -168.00 us | 153.00 us | 206.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.17% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 28 | 3.26 ms | ccl_bound | 1.01 ms | 1.48 ms | 768.00 us | -256.00 us | 90.00 us | -126.00 us | 232.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 79.81% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 169 | 3.24 ms | aggregate_under_stage_targets | 968.00 us | 1.34 ms | 931.00 us | -241.00 us | 132.00 us | 9.00 us | 69.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.71% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 199 | 3.21 ms | roi_bound | 964.00 us | 1.03 ms | 1.21 ms | -205.00 us | 136.00 us | 321.00 us | -211.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.38% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.18 ms | roi_bound | 968.00 us | 1.17 ms | 1.04 ms | -176.00 us | 132.00 us | 180.00 us | -37.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.80% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 186 | 3.17 ms | mask_bound | 1.44 ms | 1.07 ms | 660.00 us | -171.00 us | -337.00 us | 277.00 us | 340.00 us | 3836 | 7 | 7 | 25638 | 3 | 42.10% | 45.15% | 4 | 1 | 16435 | 4382 | 11520 | 533 | 15635 | 12677 | 12677 | 0 | 0 | 624 | 546 |
| 34 | 3.16 ms | ccl_bound | 980.00 us | 1.38 ms | 799.00 us | -161.00 us | 120.00 us | -31.00 us | 201.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.08% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5 | 3.55 ms | mask_bound | 1.68 ms | 1.12 ms | 751.00 us | -551.00 us | -581.00 us | 232.00 us | 249.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 63.64% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 7 | 3.48 ms | mask_bound | 1.53 ms | 1.07 ms | 883.00 us | -485.00 us | -433.00 us | 282.00 us | 117.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 85.95% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 107 | 2.79 ms | on_target | 1.45 ms | 1.06 ms | 281.00 us | 206.00 us | -353.00 us | 291.00 us | 719.00 us | 3742 | 3 | 3 | 9519 | 2 | 62.81% | 63.34% | 1 | 1 | 15932 | 4191 | 11324 | 417 | 15082 | 12216 | 12216 | 0 | 0 | 475 | 449 |
| 186 | 3.17 ms | mask_bound | 1.44 ms | 1.07 ms | 660.00 us | -171.00 us | -337.00 us | 277.00 us | 340.00 us | 3836 | 7 | 7 | 25638 | 3 | 42.10% | 45.15% | 4 | 1 | 16435 | 4382 | 11520 | 533 | 15635 | 12677 | 12677 | 0 | 0 | 624 | 546 |
| 64 | 2.75 ms | on_target | 1.36 ms | 1.12 ms | 279.00 us | 245.00 us | -257.00 us | 231.00 us | 721.00 us | 4211 | 4 | 4 | 7817 | 3 | 74.09% | 69.89% | 1 | 1 | 16941 | 4684 | 11801 | 456 | 16109 | 12772 | 12772 | 0 | 0 | 515 | 473 |
| 0 | 3.26 ms | mask_bound | 1.27 ms | 1.20 ms | 794.00 us | -260.00 us | -168.00 us | 153.00 us | 206.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.17% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 126 | 3.29 ms | mask_bound | 1.24 ms | 1.21 ms | 844.00 us | -290.00 us | -138.00 us | 143.00 us | 156.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 56.87% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 166 | 2.98 ms | on_target | 1.15 ms | 1.15 ms | 674.00 us | 22.00 us | -53.00 us | 200.00 us | 326.00 us | 4317 | 9 | 8 | 20277 | 4 | 53.95% | 56.08% | 4 | 1 | 16937 | 4804 | 11671 | 462 | 16140 | 12686 | 12686 | 0 | 0 | 553 | 487 |
| 3 | 3.82 ms | mixed | 1.11 ms | 1.11 ms | 1.60 ms | -819.00 us | -7.00 us | 240.00 us | -602.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.51% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 6 | 2.63 ms | on_target | 1.09 ms | 1.06 ms | 480.00 us | 370.00 us | 8.00 us | 293.00 us | 520.00 us | 2692 | 5 | 5 | 16160 | 4 | 55.81% | 57.50% | 1 | 0 | 16975 | 3163 | 13370 | 442 | 16154 | 14339 | 14339 | 0 | 0 | 527 | 471 |
| 43 | 2.71 ms | on_target | 1.06 ms | 1.19 ms | 457.00 us | 295.00 us | 43.00 us | 160.00 us | 543.00 us | 4305 | 5 | 5 | 11738 | 4 | 91.05% | 80.52% | 1 | 0 | 18528 | 4837 | 13210 | 481 | 17697 | 14269 | 14269 | 0 | 0 | 578 | 532 |
| 2 | 2.58 ms | on_target | 1.04 ms | 1.09 ms | 439.00 us | 423.00 us | 55.00 us | 257.00 us | 561.00 us | 2968 | 6 | 6 | 12247 | 4 | 85.60% | 78.81% | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |
| 63 | 2.67 ms | on_target | 1.03 ms | 1.17 ms | 475.00 us | 327.00 us | 71.00 us | 182.00 us | 525.00 us | 4479 | 6 | 6 | 13541 | 4 | 74.60% | 71.78% | 2 | 1 | 17805 | 5007 | 12316 | 482 | 16993 | 13368 | 13368 | 0 | 0 | 570 | 528 |
| 33 | 2.98 ms | on_target | 1.03 ms | 1.40 ms | 550.00 us | 20.00 us | 74.00 us | -53.00 us | 450.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.72% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 127 | 2.50 ms | on_target | 1.02 ms | 1.09 ms | 390.00 us | 503.00 us | 80.00 us | 264.00 us | 610.00 us | 4076 | 5 | 5 | 13080 | 3 | 51.80% | 51.79% | 2 | 1 | 16233 | 4591 | 11156 | 486 | 15398 | 12215 | 12215 | 0 | 0 | 573 | 515 |
| 125 | 2.71 ms | on_target | 1.02 ms | 1.20 ms | 491.00 us | 293.00 us | 84.00 us | 150.00 us | 509.00 us | 4891 | 7 | 7 | 16518 | 3 | 41.13% | 43.99% | 4 | 0 | 18036 | 5437 | 12060 | 539 | 17196 | 13207 | 13207 | 0 | 0 | 608 | 546 |
| 184 | 2.55 ms | on_target | 1.01 ms | 1.12 ms | 417.00 us | 449.00 us | 85.00 us | 232.00 us | 583.00 us | 4119 | 5 | 5 | 14137 | 3 | 54.58% | 54.67% | 2 | 1 | 16974 | 4631 | 11844 | 499 | 16148 | 12923 | 12923 | 0 | 0 | 580 | 512 |
| 165 | 3.01 ms | aggregate_under_stage_targets | 1.01 ms | 1.08 ms | 919.00 us | -8.00 us | 88.00 us | 274.00 us | 81.00 us | 4035 | 11 | 11 | 27423 | 7 | 65.87% | 62.78% | 4 | 2 | 15847 | 4556 | 10787 | 504 | 15028 | 11882 | 11882 | 0 | 0 | 591 | 521 |
| 188 | 2.36 ms | on_target | 1.01 ms | 1.05 ms | 292.00 us | 643.00 us | 88.00 us | 298.00 us | 708.00 us | 3792 | 4 | 4 | 11980 | 2 | 30.93% | 40.75% | 2 | 2 | 16131 | 4335 | 11275 | 521 | 15307 | 12422 | 12422 | 0 | 0 | 626 | 543 |
| 28 | 3.26 ms | ccl_bound | 1.01 ms | 1.48 ms | 768.00 us | -256.00 us | 90.00 us | -126.00 us | 232.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 79.81% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 971.00 us | 1.67 ms | 1.18 ms | -822.00 us | 129.00 us | -315.00 us | -184.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.88% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.88 ms | on_target | 969.00 us | 1.50 ms | 413.00 us | 115.00 us | 131.00 us | -152.00 us | 587.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 67.07% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.26 ms | ccl_bound | 1.01 ms | 1.48 ms | 768.00 us | -256.00 us | 90.00 us | -126.00 us | 232.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 79.81% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.08 ms | ccl_bound | 974.00 us | 1.45 ms | 652.00 us | -76.00 us | 126.00 us | -99.00 us | 348.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.07% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.90 ms | on_target | 981.00 us | 1.44 ms | 482.00 us | 99.00 us | 119.00 us | -87.00 us | 518.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.12% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.95 ms | on_target | 995.00 us | 1.43 ms | 526.00 us | 48.00 us | 105.00 us | -80.00 us | 474.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.60% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 27 | 3.46 ms | mixed | 1.01 ms | 1.41 ms | 1.05 ms | -464.00 us | 94.00 us | -58.00 us | -50.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.47% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 30 | 3.10 ms | ccl_bound | 983.00 us | 1.41 ms | 705.00 us | -95.00 us | 117.00 us | -56.00 us | 295.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.36% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 33 | 2.98 ms | on_target | 1.03 ms | 1.40 ms | 550.00 us | 20.00 us | 74.00 us | -53.00 us | 450.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.72% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 32 | 2.94 ms | on_target | 965.00 us | 1.40 ms | 577.00 us | 55.00 us | 135.00 us | -52.00 us | 423.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 90.98% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 35 | 3.02 ms | ccl_bound | 992.00 us | 1.40 ms | 628.00 us | -18.00 us | 108.00 us | -47.00 us | 372.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.50% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 36 | 3.13 ms | ccl_bound | 972.00 us | 1.39 ms | 763.00 us | -126.00 us | 128.00 us | -40.00 us | 237.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.04% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.16 ms | ccl_bound | 980.00 us | 1.38 ms | 799.00 us | -161.00 us | 120.00 us | -31.00 us | 201.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.08% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 40 | 2.92 ms | on_target | 969.00 us | 1.38 ms | 569.00 us | 81.00 us | 131.00 us | -30.00 us | 431.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 71.00% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 978.00 us | 1.35 ms | 965.00 us | -291.00 us | 122.00 us | 4.00 us | 35.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.75% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.24 ms | aggregate_under_stage_targets | 968.00 us | 1.34 ms | 931.00 us | -241.00 us | 132.00 us | 9.00 us | 69.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.71% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 26 | 2.80 ms | on_target | 1.01 ms | 1.33 ms | 460.00 us | 196.00 us | 91.00 us | 15.00 us | 540.00 us | 4563 | 5 | 5 | 11035 | 4 | 86.67% | 68.04% | 1 | 0 | 19289 | 5125 | 13663 | 501 | 18460 | 14776 | 14776 | 0 | 0 | 612 | 562 |
| 123 | 2.87 ms | on_target | 967.00 us | 1.33 ms | 573.00 us | 131.00 us | 133.00 us | 21.00 us | 427.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.68% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 53 | 2.89 ms | on_target | 968.00 us | 1.32 ms | 603.00 us | 113.00 us | 132.00 us | 34.00 us | 397.00 us | 5421 | 8 | 8 | 16169 | 7 | 90.36% | 82.42% | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 120 | 2.90 ms | on_target | 975.00 us | 1.31 ms | 607.00 us | 103.00 us | 125.00 us | 35.00 us | 393.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.65% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 164 | 4.20 ms | roi_bound | 970.00 us | 1.07 ms | 2.16 ms | -1.20 ms | 130.00 us | 282.00 us | -1.16 ms | 4197 | 11 | 11 | 28866 | 9 | 81.06% | 89.12% | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |
| 3 | 3.82 ms | mixed | 1.11 ms | 1.11 ms | 1.60 ms | -819.00 us | -7.00 us | 240.00 us | -602.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.51% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.34 ms | roi_bound | 963.00 us | 1.15 ms | 1.23 ms | -338.00 us | 137.00 us | 205.00 us | -230.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.30% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.21 ms | roi_bound | 964.00 us | 1.03 ms | 1.21 ms | -205.00 us | 136.00 us | 321.00 us | -211.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.38% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.82 ms | mixed | 971.00 us | 1.67 ms | 1.18 ms | -822.00 us | 129.00 us | -315.00 us | -184.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.88% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 3.40 ms | roi_bound | 970.00 us | 1.29 ms | 1.14 ms | -397.00 us | 130.00 us | 64.00 us | -140.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.42% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 3.33 ms | roi_bound | 984.00 us | 1.22 ms | 1.13 ms | -334.00 us | 116.00 us | 135.00 us | -134.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.80% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 3.15 ms | roi_bound | 990.00 us | 1.05 ms | 1.11 ms | -148.00 us | 110.00 us | 300.00 us | -107.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.84% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.26 ms | roi_bound | 983.00 us | 1.21 ms | 1.07 ms | -264.00 us | 117.00 us | 143.00 us | -73.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.60% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 3.34 ms | roi_bound | 980.00 us | 1.29 ms | 1.07 ms | -343.00 us | 120.00 us | 57.00 us | -69.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.72% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 3.46 ms | mixed | 1.01 ms | 1.41 ms | 1.05 ms | -464.00 us | 94.00 us | -58.00 us | -50.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.47% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 160 | 3.18 ms | roi_bound | 968.00 us | 1.17 ms | 1.04 ms | -176.00 us | 132.00 us | 180.00 us | -37.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.80% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 150 | 2.98 ms | on_target | 994.00 us | 1.00 ms | 977.00 us | 23.00 us | 106.00 us | 345.00 us | 23.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.86% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 978.00 us | 1.35 ms | 965.00 us | -291.00 us | 122.00 us | 4.00 us | 35.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.75% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 153 | 3.14 ms | aggregate_under_stage_targets | 966.00 us | 1.21 ms | 961.00 us | -137.00 us | 134.00 us | 141.00 us | 39.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.05% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 3.16 ms | aggregate_under_stage_targets | 988.00 us | 1.23 ms | 945.00 us | -160.00 us | 112.00 us | 123.00 us | 55.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.44% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 157 | 3.02 ms | aggregate_under_stage_targets | 976.00 us | 1.11 ms | 934.00 us | -21.00 us | 124.00 us | 241.00 us | 66.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.74% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 163 | 2.99 ms | on_target | 963.00 us | 1.09 ms | 934.00 us | 11.00 us | 137.00 us | 259.00 us | 66.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 82.22% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 169 | 3.24 ms | aggregate_under_stage_targets | 968.00 us | 1.34 ms | 931.00 us | -241.00 us | 132.00 us | 9.00 us | 69.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.71% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 165 | 3.01 ms | aggregate_under_stage_targets | 1.01 ms | 1.08 ms | 919.00 us | -8.00 us | 88.00 us | 274.00 us | 81.00 us | 4035 | 11 | 11 | 27423 | 7 | 65.87% | 62.78% | 4 | 2 | 15847 | 4556 | 10787 | 504 | 15028 | 11882 | 11882 | 0 | 0 | 591 | 521 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.40 ms | roi_bound | 970.00 us | 1.29 ms | 1.14 ms | -397.00 us | 130.00 us | 64.00 us | -140.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.42% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.82 ms | mixed | 1.11 ms | 1.11 ms | 1.60 ms | -819.00 us | -7.00 us | 240.00 us | -602.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.51% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.26 ms | roi_bound | 983.00 us | 1.21 ms | 1.07 ms | -264.00 us | 117.00 us | 143.00 us | -73.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.60% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 978.00 us | 1.35 ms | 965.00 us | -291.00 us | 122.00 us | 4.00 us | 35.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.75% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.96 ms | on_target | 976.00 us | 1.07 ms | 917.00 us | 38.00 us | 124.00 us | 282.00 us | 83.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 65.21% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 3.29 ms | mask_bound | 1.24 ms | 1.21 ms | 844.00 us | -290.00 us | -138.00 us | 143.00 us | 156.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 56.87% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.16 ms | aggregate_under_stage_targets | 988.00 us | 1.23 ms | 945.00 us | -160.00 us | 112.00 us | 123.00 us | 55.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.44% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.34 ms | roi_bound | 963.00 us | 1.15 ms | 1.23 ms | -338.00 us | 137.00 us | 205.00 us | -230.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.30% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.77 ms | on_target | 971.00 us | 1.01 ms | 788.00 us | 226.00 us | 129.00 us | 336.00 us | 212.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 62.56% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.21 ms | roi_bound | 964.00 us | 1.03 ms | 1.21 ms | -205.00 us | 136.00 us | 321.00 us | -211.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.38% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.18 ms | roi_bound | 968.00 us | 1.17 ms | 1.04 ms | -176.00 us | 132.00 us | 180.00 us | -37.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.80% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.15 ms | roi_bound | 990.00 us | 1.05 ms | 1.11 ms | -148.00 us | 110.00 us | 300.00 us | -107.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.84% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.02 ms | aggregate_under_stage_targets | 976.00 us | 1.11 ms | 934.00 us | -21.00 us | 124.00 us | 241.00 us | 66.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.74% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.33 ms | roi_bound | 984.00 us | 1.22 ms | 1.13 ms | -334.00 us | 116.00 us | 135.00 us | -134.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.80% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.34 ms | roi_bound | 980.00 us | 1.29 ms | 1.07 ms | -343.00 us | 120.00 us | 57.00 us | -69.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.72% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.82 ms | mixed | 971.00 us | 1.67 ms | 1.18 ms | -822.00 us | 129.00 us | -315.00 us | -184.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.88% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 3.48 ms | mask_bound | 1.53 ms | 1.07 ms | 883.00 us | -485.00 us | -433.00 us | 282.00 us | 117.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 85.95% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.98 ms | on_target | 994.00 us | 1.00 ms | 977.00 us | 23.00 us | 106.00 us | 345.00 us | 23.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.86% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.74 ms | on_target | 972.00 us | 1.03 ms | 737.00 us | 259.00 us | 128.00 us | 319.00 us | 263.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 53.05% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.24 ms | aggregate_under_stage_targets | 968.00 us | 1.34 ms | 931.00 us | -241.00 us | 132.00 us | 9.00 us | 69.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.71% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 971.00 us | 1.67 ms | 1.18 ms | -822.00 us | 129.00 us | -315.00 us | -184.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.88% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.88 ms | on_target | 969.00 us | 1.50 ms | 413.00 us | 115.00 us | 131.00 us | -152.00 us | 587.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 67.07% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.26 ms | ccl_bound | 1.01 ms | 1.48 ms | 768.00 us | -256.00 us | 90.00 us | -126.00 us | 232.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 79.81% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.90 ms | on_target | 981.00 us | 1.44 ms | 482.00 us | 99.00 us | 119.00 us | -87.00 us | 518.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.12% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.08 ms | ccl_bound | 974.00 us | 1.45 ms | 652.00 us | -76.00 us | 126.00 us | -99.00 us | 348.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.07% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.95 ms | on_target | 995.00 us | 1.43 ms | 526.00 us | 48.00 us | 105.00 us | -80.00 us | 474.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.60% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.24 ms | aggregate_under_stage_targets | 968.00 us | 1.34 ms | 931.00 us | -241.00 us | 132.00 us | 9.00 us | 69.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.71% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.10 ms | ccl_bound | 983.00 us | 1.41 ms | 705.00 us | -95.00 us | 117.00 us | -56.00 us | 295.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.36% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.92 ms | on_target | 969.00 us | 1.38 ms | 569.00 us | 81.00 us | 131.00 us | -30.00 us | 431.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 71.00% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 978.00 us | 1.35 ms | 965.00 us | -291.00 us | 122.00 us | 4.00 us | 35.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.75% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.14 ms | aggregate_under_stage_targets | 988.00 us | 1.31 ms | 841.00 us | -141.00 us | 112.00 us | 39.00 us | 159.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.94% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.94 ms | on_target | 965.00 us | 1.40 ms | 577.00 us | 55.00 us | 135.00 us | -52.00 us | 423.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 90.98% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.87 ms | on_target | 967.00 us | 1.33 ms | 573.00 us | 131.00 us | 133.00 us | 21.00 us | 427.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.68% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.88 ms | on_target | 972.00 us | 1.29 ms | 617.00 us | 119.00 us | 128.00 us | 59.00 us | 383.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 55.10% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.46 ms | mixed | 1.01 ms | 1.41 ms | 1.05 ms | -464.00 us | 94.00 us | -58.00 us | -50.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.47% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.13 ms | ccl_bound | 972.00 us | 1.39 ms | 763.00 us | -126.00 us | 128.00 us | -40.00 us | 237.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.04% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.07 ms | aggregate_under_stage_targets | 981.00 us | 1.27 ms | 824.00 us | -72.00 us | 119.00 us | 84.00 us | 176.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.90% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.90 ms | on_target | 975.00 us | 1.31 ms | 607.00 us | 103.00 us | 125.00 us | 35.00 us | 393.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.65% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.02 ms | ccl_bound | 992.00 us | 1.40 ms | 628.00 us | -18.00 us | 108.00 us | -47.00 us | 372.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.50% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.98 ms | on_target | 1.03 ms | 1.40 ms | 550.00 us | 20.00 us | 74.00 us | -53.00 us | 450.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.72% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 971.00 us | 1.67 ms | 1.18 ms | -822.00 us | 129.00 us | -315.00 us | -184.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.88% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.88 ms | on_target | 969.00 us | 1.50 ms | 413.00 us | 115.00 us | 131.00 us | -152.00 us | 587.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 67.07% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.26 ms | ccl_bound | 1.01 ms | 1.48 ms | 768.00 us | -256.00 us | 90.00 us | -126.00 us | 232.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 79.81% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.08 ms | ccl_bound | 974.00 us | 1.45 ms | 652.00 us | -76.00 us | 126.00 us | -99.00 us | 348.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.07% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.90 ms | on_target | 981.00 us | 1.44 ms | 482.00 us | 99.00 us | 119.00 us | -87.00 us | 518.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.12% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.95 ms | on_target | 995.00 us | 1.43 ms | 526.00 us | 48.00 us | 105.00 us | -80.00 us | 474.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.60% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.10 ms | ccl_bound | 983.00 us | 1.41 ms | 705.00 us | -95.00 us | 117.00 us | -56.00 us | 295.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.36% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.46 ms | mixed | 1.01 ms | 1.41 ms | 1.05 ms | -464.00 us | 94.00 us | -58.00 us | -50.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.47% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.02 ms | ccl_bound | 992.00 us | 1.40 ms | 628.00 us | -18.00 us | 108.00 us | -47.00 us | 372.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.50% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.94 ms | on_target | 965.00 us | 1.40 ms | 577.00 us | 55.00 us | 135.00 us | -52.00 us | 423.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 90.98% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.13 ms | ccl_bound | 972.00 us | 1.39 ms | 763.00 us | -126.00 us | 128.00 us | -40.00 us | 237.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.04% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.16 ms | ccl_bound | 980.00 us | 1.38 ms | 799.00 us | -161.00 us | 120.00 us | -31.00 us | 201.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.08% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.98 ms | on_target | 1.03 ms | 1.40 ms | 550.00 us | 20.00 us | 74.00 us | -53.00 us | 450.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.72% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.92 ms | on_target | 969.00 us | 1.38 ms | 569.00 us | 81.00 us | 131.00 us | -30.00 us | 431.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 71.00% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 978.00 us | 1.35 ms | 965.00 us | -291.00 us | 122.00 us | 4.00 us | 35.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.75% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.24 ms | aggregate_under_stage_targets | 968.00 us | 1.34 ms | 931.00 us | -241.00 us | 132.00 us | 9.00 us | 69.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.71% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.87 ms | on_target | 967.00 us | 1.33 ms | 573.00 us | 131.00 us | 133.00 us | 21.00 us | 427.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.68% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.78 ms | on_target | 971.00 us | 1.30 ms | 499.00 us | 223.00 us | 129.00 us | 45.00 us | 501.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.54% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.90 ms | on_target | 975.00 us | 1.31 ms | 607.00 us | 103.00 us | 125.00 us | 35.00 us | 393.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.65% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.89 ms | on_target | 975.00 us | 1.31 ms | 600.00 us | 113.00 us | 125.00 us | 38.00 us | 400.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 70.66% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

