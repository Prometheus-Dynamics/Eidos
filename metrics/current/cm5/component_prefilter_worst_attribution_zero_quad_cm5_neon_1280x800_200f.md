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
| estimated_total | 2.81 ms | 2.76 ms | 3.40 ms | 3.95 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 983.98 us | 1.14 ms | 1.57 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.15 ms | 1.13 ms | 1.44 ms | 1.83 ms |
| run_length_ccl_scan | 1.12 ms | 1.10 ms | 1.40 ms | 1.80 ms |
| run_length_ccl_finalize | 27.18 us | 26.37 us | 37.09 us | 47.54 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 27.18 us | 26.37 us | 37.09 us | 47.54 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 642.43 us | 614.83 us | 1.14 ms | 1.61 ms |
| roi_decode | 10.94 us | 10.22 us | 19.43 us | 69.61 us |
| roi_prefilter_candidate_decode_total | 653.83 us | 628.04 us | 1.15 ms | 1.62 ms |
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
| > 3.00 ms | 44 |
| > 3.50 ms | 5 |
| > 4.00 ms | 0 |
| real max | 3.95 ms |
| diagnostic max without single slowest frame | 3.89 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 7 |
| ccl_bound | 8 |
| roi_bound | 10 |
| mixed | 5 |
| aggregate_under_stage_targets | 14 |
| total | 44 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 7 |
| ccl | 8 |
| roi | 10 |
| mask+ccl | 1 |
| mask+roi | 0 |
| ccl+roi | 4 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 14 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 49 | 3.95 ms | 972.00 us | 1.82 ms | 1.16 ms | 20388 | 28.40% | 69.14% | 2.44% | 11 | 30573 | 11 | 30573 | 5056 | 9 | 91.53% | 83.29% | 5247 |
| ccl | 110 | 3.43 ms | 989.00 us | 1.83 ms | 607.00 us | 19721 | 28.49% | 69.19% | 2.31% | 6 | 16649 | 6 | 16649 | 3696 | 4 | 59.91% | 57.33% | 5125 |
| roi | 3 | 3.68 ms | 990.00 us | 1.08 ms | 1.61 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.43% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 49 | 3.95 ms | 1.82 ms | 1.16 ms | 20388 | 5792 | 14098 | 498 | 28.40% | 69.14% | 2.44% | 11 | 30573 | 11 | 30573 | 5056 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 110 | 3.43 ms | 1.83 ms | 607.00 us | 19721 | 5619 | 13645 | 457 | 28.49% | 69.19% | 2.31% | 6 | 16649 | 6 | 16649 | 3696 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.68 ms | 1.08 ms | 1.61 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.68 ms | 990.00 us | 1.08 ms | 1.61 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.43% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.39 ms | 996.00 us | 1.17 ms | 1.23 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 41.35% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 68 | 3.39 ms | 989.00 us | 1.19 ms | 1.21 ms | 9 | 19327 | 9 | 19327 | 2147 | 3600 | 7 | 81.28% | 86.04% | 2 | 5284 | 18358 | 31.22% | 66.36% | 2.40% |
| 199 | 3.21 ms | 985.00 us | 1.02 ms | 1.20 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 76.53% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.28 ms | 1.01 ms | 1.08 ms | 1.19 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 65.90% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.61 ms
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
- roi_time: 1.61 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 395.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.48% | 31.60% |
| 2 | 341.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.14% | 25.59% |
| 3 | 115.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.12% | 7.12% |
| 4 | 90.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.57% | 5.47% |
| 5 | 87.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.39% | 5.21% |
| 6 | 65.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.02% | 4.01% |
| 7 | 61.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.78% | 4.05% |
| 8 | 60.00 us | 1974 | 415 | 21.02% | 92 | 372 | 2 | 40 | 0 | 3.71% | 3.81% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 74.17 ms | 81.83% | 367 | 16.47 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 90.63 ms | 66.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.11 ms | 62.93% | 72 | 5.95 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 16.06 ms | 119.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.40 ms | 71.44% | 2 | 959.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.36 ms | 419.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 653.00 us | 3600 | 804 | 22.33% | 205 | 902 | 2 | 48 | 0.75% | 0.75% |
| 2 | 637.00 us | 3420 | 819 | 23.94% | 213 | 886 | 0 | 57 | 0.73% | 1.48% |
| 3 | 489.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.56% | 2.05% |
| 4 | 461.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.53% | 2.58% |
| 5 | 437.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 3.08% |
| 6 | 395.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.45% | 3.54% |
| 7 | 369.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 3.97% |
| 8 | 355.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 4.37% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.68 ms | 1.61 ms | 1.38 ms | 85.43% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 30 | 3.62 ms | 1.23 ms | 1.15 ms | 93.09% | 17452 | 100.00% | 8 | 8 | 17452 | 0 |
| 3 | 38 | 3.89 ms | 1.27 ms | 1.07 ms | 83.98% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 68 | 3.39 ms | 1.21 ms | 1.04 ms | 86.04% | 15709 | 81.28% | 7 | 9 | 19327 | 2 |
| 5 | 49 | 3.95 ms | 1.16 ms | 967.00 us | 83.29% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 6 | 199 | 3.21 ms | 1.20 ms | 920.00 us | 76.53% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 7 | 121 | 3.42 ms | 1.18 ms | 872.00 us | 74.02% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 8 | 27 | 3.41 ms | 1.03 ms | 846.00 us | 81.73% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 9 | 20 | 3.33 ms | 1.14 ms | 841.00 us | 73.90% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 10 | 117 | 3.26 ms | 1.08 ms | 823.00 us | 76.34% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 11 | 116 | 3.25 ms | 960.00 us | 807.00 us | 84.06% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 12 | 70 | 3.22 ms | 1.00 ms | 798.00 us | 79.48% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.38 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 30 | 1.15 ms | 8 | 17452 | 8 | 0 | 0 | small |
| 3 | 38 | 1.07 ms | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 68 | 1.04 ms | 7 | 15709 | 7 | 0 | 0 | small |
| 5 | 49 | 967.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 6 | 199 | 920.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 7 | 121 | 872.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 8 | 27 | 846.00 us | 12 | 26041 | 12 | 0 | 0 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.78 ms | 217.00 us | 85.00 us | 501.00 us |
| 4-7 | 125 | 672 | 1751330 | 54.97 ms | 439.00 us | 81.00 us | 1.04 ms |
| 8-11 | 29 | 259 | 639834 | 21.08 ms | 726.00 us | 81.00 us | 1.38 ms |
| 12+ | 1 | 12 | 26041 | 846.00 us | 846.00 us | 70.00 us | 846.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 41.66 us | 37.00 us | 72.00 us | 584.00 us | 44.07 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 41.28 us | 36.00 us | 71.00 us | 582.00 us | 43.68 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 33.55 us | 31.00 us | 55.00 us | 228.00 us | 35.50 ms |
| quad_filter | 2.93 us | 3.00 us | 5.00 us | 16.00 us | 3.10 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2667 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 169 | 3.30 ms | 302.00 us | 1.01 ms | 1.34 ms | 955.00 us | 91.00 us | 13.00 us | 45.00 us | 20835 | 12 | 29067 |
| 124 | 3.25 ms | 255.00 us | 975.00 us | 1.34 ms | 942.00 us | 125.00 us | 14.00 us | 58.00 us | 20882 | 8 | 44015 |
| 116 | 3.25 ms | 253.00 us | 1.05 ms | 1.24 ms | 960.00 us | 48.00 us | 110.00 us | 40.00 us | 18987 | 6 | 40701 |
| 153 | 3.18 ms | 184.00 us | 988.00 us | 1.24 ms | 959.00 us | 112.00 us | 115.00 us | 41.00 us | 18634 | 11 | 28666 |
| 155 | 3.14 ms | 141.00 us | 982.00 us | 1.22 ms | 933.00 us | 118.00 us | 126.00 us | 67.00 us | 18632 | 10 | 27279 |
| 171 | 3.10 ms | 97.00 us | 997.00 us | 1.26 ms | 842.00 us | 103.00 us | 93.00 us | 158.00 us | 19474 | 9 | 23900 |
| 45 | 3.08 ms | 77.00 us | 969.00 us | 1.24 ms | 868.00 us | 131.00 us | 111.00 us | 132.00 us | 19890 | 11 | 24303 |
| 167 | 3.06 ms | 63.00 us | 1.02 ms | 1.20 ms | 843.00 us | 81.00 us | 150.00 us | 157.00 us | 18612 | 11 | 23963 |
| 130 | 3.05 ms | 49.00 us | 1.04 ms | 1.07 ms | 935.00 us | 56.00 us | 281.00 us | 65.00 us | 15991 | 9 | 43921 |
| 62 | 3.04 ms | 42.00 us | 1.05 ms | 1.17 ms | 819.00 us | 47.00 us | 181.00 us | 181.00 us | 17764 | 10 | 21487 |
| 163 | 3.03 ms | 32.00 us | 972.00 us | 1.11 ms | 944.00 us | 128.00 us | 235.00 us | 56.00 us | 16354 | 10 | 28709 |
| 113 | 3.03 ms | 29.00 us | 1.02 ms | 1.26 ms | 753.00 us | 82.00 us | 94.00 us | 247.00 us | 19526 | 8 | 23637 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 5 | 274.66 | 951 |
| mask_excess_over_stage_target_us | 0 | 46.05 | 471 |
| ccl_excess_over_stage_target_us | 0 | 54.50 | 484 |
| roi_excess_over_stage_target_us | 0 | 58.73 | 613 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 12 |
| ccl | 16 |
| roi | 16 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 49 | 3.95 ms | mixed | 972.00 us | 1.82 ms | 1.16 ms | -951.00 us | 128.00 us | -467.00 us | -161.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.89 ms | mixed | 972.00 us | 1.64 ms | 1.27 ms | -890.00 us | 128.00 us | -294.00 us | -274.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 168 | 3.75 ms | ccl_bound | 993.00 us | 1.81 ms | 942.00 us | -748.00 us | 107.00 us | -462.00 us | 58.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 3 | 3.68 ms | roi_bound | 990.00 us | 1.08 ms | 1.61 ms | -682.00 us | 110.00 us | 273.00 us | -613.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 30 | 3.62 ms | mixed | 983.00 us | 1.40 ms | 1.23 ms | -619.00 us | 117.00 us | -54.00 us | -231.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 110 | 3.43 ms | ccl_bound | 989.00 us | 1.83 ms | 607.00 us | -432.00 us | 111.00 us | -484.00 us | 393.00 us | 5125 | 6 | 6 | 16649 | 2 | 1 | 19721 | 5619 | 13645 | 457 | 18884 | 14634 | 14634 | 0 | 0 | 532 | 494 |
| 121 | 3.42 ms | roi_bound | 974.00 us | 1.27 ms | 1.18 ms | -424.00 us | 126.00 us | 79.00 us | -178.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 27 | 3.41 ms | mixed | 989.00 us | 1.39 ms | 1.03 ms | -411.00 us | 111.00 us | -37.00 us | -35.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 12 | 3.40 ms | mask_bound | 1.57 ms | 1.18 ms | 657.00 us | -404.00 us | -471.00 us | 175.00 us | 343.00 us | 2932 | 7 | 7 | 19821 | 2 | 1 | 17044 | 3429 | 13182 | 433 | 16206 | 14158 | 14158 | 0 | 0 | 543 | 497 |
| 170 | 3.40 ms | mask_bound | 1.45 ms | 1.28 ms | 666.00 us | -403.00 us | -352.00 us | 66.00 us | 334.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 161 | 3.39 ms | roi_bound | 996.00 us | 1.17 ms | 1.23 ms | -394.00 us | 104.00 us | 178.00 us | -226.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 68 | 3.39 ms | roi_bound | 989.00 us | 1.19 ms | 1.21 ms | -392.00 us | 111.00 us | 158.00 us | -211.00 us | 5284 | 9 | 9 | 19327 | 2 | 1 | 18358 | 5732 | 12184 | 442 | 17522 | 13124 | 13124 | 0 | 0 | 498 | 448 |
| 112 | 3.35 ms | mask_bound | 1.40 ms | 1.30 ms | 647.00 us | -355.00 us | -304.00 us | 47.00 us | 353.00 us | 5611 | 5 | 5 | 22176 | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 129 | 3.35 ms | mask_bound | 1.56 ms | 1.15 ms | 638.00 us | -349.00 us | -457.00 us | 196.00 us | 362.00 us | 3975 | 8 | 8 | 19659 | 3 | 2 | 16175 | 4483 | 11198 | 494 | 15348 | 12265 | 12265 | 0 | 0 | 573 | 508 |
| 20 | 3.33 ms | roi_bound | 981.00 us | 1.21 ms | 1.14 ms | -328.00 us | 119.00 us | 142.00 us | -138.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 169 | 3.30 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 955.00 us | -302.00 us | 91.00 us | 13.00 us | 45.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 13 | 3.28 ms | roi_bound | 1.01 ms | 1.08 ms | 1.19 ms | -280.00 us | 86.00 us | 273.00 us | -188.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.26 ms | roi_bound | 979.00 us | 1.20 ms | 1.08 ms | -260.00 us | 121.00 us | 148.00 us | -78.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 51 | 3.26 ms | mask_bound | 1.31 ms | 1.27 ms | 666.00 us | -256.00 us | -215.00 us | 77.00 us | 334.00 us | 5086 | 8 | 8 | 18143 | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 975.00 us | 1.34 ms | 942.00 us | -255.00 us | 125.00 us | 14.00 us | 58.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 12 | 3.40 ms | mask_bound | 1.57 ms | 1.18 ms | 657.00 us | -404.00 us | -471.00 us | 175.00 us | 343.00 us | 2932 | 7 | 7 | 19821 | 2 | 1 | 17044 | 3429 | 13182 | 433 | 16206 | 14158 | 14158 | 0 | 0 | 543 | 497 |
| 129 | 3.35 ms | mask_bound | 1.56 ms | 1.15 ms | 638.00 us | -349.00 us | -457.00 us | 196.00 us | 362.00 us | 3975 | 8 | 8 | 19659 | 3 | 2 | 16175 | 4483 | 11198 | 494 | 15348 | 12265 | 12265 | 0 | 0 | 573 | 508 |
| 188 | 2.96 ms | on_target | 1.53 ms | 1.13 ms | 301.00 us | 37.00 us | -427.00 us | 216.00 us | 699.00 us | 3792 | 4 | 4 | 11980 | 2 | 2 | 16131 | 4335 | 11275 | 521 | 15307 | 12422 | 12422 | 0 | 0 | 626 | 543 |
| 170 | 3.40 ms | mask_bound | 1.45 ms | 1.28 ms | 666.00 us | -403.00 us | -352.00 us | 66.00 us | 334.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 112 | 3.35 ms | mask_bound | 1.40 ms | 1.30 ms | 647.00 us | -355.00 us | -304.00 us | 47.00 us | 353.00 us | 5611 | 5 | 5 | 22176 | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 51 | 3.26 ms | mask_bound | 1.31 ms | 1.27 ms | 666.00 us | -256.00 us | -215.00 us | 77.00 us | 334.00 us | 5086 | 8 | 8 | 18143 | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 0 | 3.25 ms | mask_bound | 1.27 ms | 1.19 ms | 792.00 us | -251.00 us | -168.00 us | 160.00 us | 208.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 190 | 2.81 ms | on_target | 1.25 ms | 1.07 ms | 487.00 us | 191.00 us | -153.00 us | 282.00 us | 513.00 us | 3520 | 5 | 5 | 16176 | 2 | 2 | 15737 | 4050 | 11165 | 522 | 14912 | 12302 | 12302 | 0 | 0 | 615 | 530 |
| 91 | 2.69 ms | on_target | 1.23 ms | 1.17 ms | 293.00 us | 309.00 us | -130.00 us | 182.00 us | 707.00 us | 4830 | 4 | 4 | 9908 | 2 | 1 | 17386 | 5258 | 11722 | 406 | 16554 | 12596 | 12596 | 0 | 0 | 468 | 428 |
| 31 | 3.13 ms | mixed | 1.14 ms | 1.44 ms | 541.00 us | -128.00 us | -42.00 us | -94.00 us | 459.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 69 | 2.97 ms | on_target | 1.14 ms | 1.17 ms | 664.00 us | 30.00 us | -38.00 us | 183.00 us | 336.00 us | 4947 | 8 | 8 | 18015 | 2 | 0 | 17774 | 5382 | 11951 | 441 | 16963 | 12884 | 12884 | 0 | 0 | 492 | 435 |
| 150 | 3.19 ms | mask_bound | 1.12 ms | 1.08 ms | 999.00 us | -194.00 us | -17.00 us | 272.00 us | 1.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 131 | 2.92 ms | on_target | 1.09 ms | 1.02 ms | 805.00 us | 84.00 us | 6.00 us | 334.00 us | 195.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 50 | 2.91 ms | on_target | 1.08 ms | 1.31 ms | 519.00 us | 91.00 us | 19.00 us | 42.00 us | 481.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 136 | 2.42 ms | on_target | 1.07 ms | 892.00 us | 456.00 us | 583.00 us | 32.00 us | 458.00 us | 544.00 us | 2593 | 6 | 6 | 15262 | 3 | 2 | 13254 | 3042 | 9760 | 452 | 12443 | 10722 | 10722 | 0 | 0 | 510 | 449 |
| 195 | 2.88 ms | on_target | 1.06 ms | 1.13 ms | 683.00 us | 121.00 us | 36.00 us | 218.00 us | 317.00 us | 4303 | 8 | 8 | 23796 | 3 | 2 | 17697 | 4852 | 12302 | 543 | 16857 | 13485 | 13485 | 0 | 0 | 640 | 549 |
| 4 | 2.72 ms | on_target | 1.06 ms | 1.07 ms | 589.00 us | 283.00 us | 41.00 us | 281.00 us | 411.00 us | 2664 | 8 | 8 | 15958 | 2 | 0 | 17673 | 3174 | 14009 | 490 | 16826 | 15081 | 15081 | 0 | 0 | 582 | 510 |
| 93 | 2.50 ms | on_target | 1.06 ms | 1.17 ms | 264.00 us | 504.00 us | 43.00 us | 176.00 us | 736.00 us | 5188 | 4 | 4 | 10258 | 3 | 2 | 18169 | 5662 | 12065 | 442 | 17343 | 13012 | 13012 | 0 | 0 | 505 | 474 |
| 75 | 2.52 ms | on_target | 1.05 ms | 1.00 ms | 468.00 us | 478.00 us | 46.00 us | 350.00 us | 532.00 us | 3722 | 6 | 6 | 13668 | 1 | 1 | 15065 | 4224 | 10374 | 467 | 14243 | 11393 | 11393 | 0 | 0 | 552 | 502 |
| 62 | 3.04 ms | aggregate_under_stage_targets | 1.05 ms | 1.17 ms | 819.00 us | -42.00 us | 47.00 us | 181.00 us | 181.00 us | 4471 | 10 | 10 | 21487 | 2 | 2 | 17764 | 4928 | 12400 | 436 | 16959 | 13341 | 13341 | 0 | 0 | 505 | 457 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 110 | 3.43 ms | ccl_bound | 989.00 us | 1.83 ms | 607.00 us | -432.00 us | 111.00 us | -484.00 us | 393.00 us | 5125 | 6 | 6 | 16649 | 2 | 1 | 19721 | 5619 | 13645 | 457 | 18884 | 14634 | 14634 | 0 | 0 | 532 | 494 |
| 49 | 3.95 ms | mixed | 972.00 us | 1.82 ms | 1.16 ms | -951.00 us | 128.00 us | -467.00 us | -161.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 168 | 3.75 ms | ccl_bound | 993.00 us | 1.81 ms | 942.00 us | -748.00 us | 107.00 us | -462.00 us | 58.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 38 | 3.89 ms | mixed | 972.00 us | 1.64 ms | 1.27 ms | -890.00 us | 128.00 us | -294.00 us | -274.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 32 | 2.95 ms | on_target | 1.02 ms | 1.51 ms | 413.00 us | 50.00 us | 80.00 us | -165.00 us | 587.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 89 | 3.03 ms | ccl_bound | 974.00 us | 1.50 ms | 554.00 us | -30.00 us | 126.00 us | -151.00 us | 446.00 us | 3515 | 6 | 6 | 15225 | 2 | 2 | 15013 | 3927 | 10704 | 382 | 14207 | 11537 | 11537 | 0 | 0 | 451 | 412 |
| 39 | 2.90 ms | on_target | 979.00 us | 1.48 ms | 450.00 us | 95.00 us | 121.00 us | -125.00 us | 550.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.21 ms | ccl_bound | 978.00 us | 1.47 ms | 762.00 us | -213.00 us | 122.00 us | -122.00 us | 238.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.94 ms | on_target | 967.00 us | 1.47 ms | 501.00 us | 60.00 us | 133.00 us | -121.00 us | 499.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 3.13 ms | mixed | 1.14 ms | 1.44 ms | 541.00 us | -128.00 us | -42.00 us | -94.00 us | 459.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 37 | 3.10 ms | ccl_bound | 977.00 us | 1.44 ms | 680.00 us | -96.00 us | 123.00 us | -89.00 us | 320.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 36 | 3.23 ms | ccl_bound | 973.00 us | 1.43 ms | 831.00 us | -230.00 us | 127.00 us | -76.00 us | 169.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 30 | 3.62 ms | mixed | 983.00 us | 1.40 ms | 1.23 ms | -619.00 us | 117.00 us | -54.00 us | -231.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 35 | 3.01 ms | ccl_bound | 980.00 us | 1.40 ms | 635.00 us | -11.00 us | 120.00 us | -46.00 us | 365.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 27 | 3.41 ms | mixed | 989.00 us | 1.39 ms | 1.03 ms | -411.00 us | 111.00 us | -37.00 us | -35.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 33 | 2.94 ms | on_target | 992.00 us | 1.39 ms | 555.00 us | 65.00 us | 108.00 us | -37.00 us | 445.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 34 | 3.17 ms | ccl_bound | 992.00 us | 1.37 ms | 806.00 us | -171.00 us | 108.00 us | -22.00 us | 194.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 40 | 2.95 ms | on_target | 977.00 us | 1.36 ms | 608.00 us | 48.00 us | 123.00 us | -15.00 us | 392.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 169 | 3.30 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 955.00 us | -302.00 us | 91.00 us | 13.00 us | 45.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 975.00 us | 1.34 ms | 942.00 us | -255.00 us | 125.00 us | 14.00 us | 58.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.68 ms | roi_bound | 990.00 us | 1.08 ms | 1.61 ms | -682.00 us | 110.00 us | 273.00 us | -613.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 38 | 3.89 ms | mixed | 972.00 us | 1.64 ms | 1.27 ms | -890.00 us | 128.00 us | -294.00 us | -274.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 30 | 3.62 ms | mixed | 983.00 us | 1.40 ms | 1.23 ms | -619.00 us | 117.00 us | -54.00 us | -231.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 161 | 3.39 ms | roi_bound | 996.00 us | 1.17 ms | 1.23 ms | -394.00 us | 104.00 us | 178.00 us | -226.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 68 | 3.39 ms | roi_bound | 989.00 us | 1.19 ms | 1.21 ms | -392.00 us | 111.00 us | 158.00 us | -211.00 us | 5284 | 9 | 9 | 19327 | 2 | 1 | 18358 | 5732 | 12184 | 442 | 17522 | 13124 | 13124 | 0 | 0 | 498 | 448 |
| 199 | 3.21 ms | roi_bound | 985.00 us | 1.02 ms | 1.20 ms | -210.00 us | 115.00 us | 329.00 us | -202.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 13 | 3.28 ms | roi_bound | 1.01 ms | 1.08 ms | 1.19 ms | -280.00 us | 86.00 us | 273.00 us | -188.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 121 | 3.42 ms | roi_bound | 974.00 us | 1.27 ms | 1.18 ms | -424.00 us | 126.00 us | 79.00 us | -178.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 3.95 ms | mixed | 972.00 us | 1.82 ms | 1.16 ms | -951.00 us | 128.00 us | -467.00 us | -161.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 20 | 3.33 ms | roi_bound | 981.00 us | 1.21 ms | 1.14 ms | -328.00 us | 119.00 us | 142.00 us | -138.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 117 | 3.26 ms | roi_bound | 979.00 us | 1.20 ms | 1.08 ms | -260.00 us | 121.00 us | 148.00 us | -78.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 3.20 ms | roi_bound | 1.00 ms | 1.15 ms | 1.04 ms | -198.00 us | 98.00 us | 200.00 us | -45.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.41 ms | mixed | 989.00 us | 1.39 ms | 1.03 ms | -411.00 us | 111.00 us | -37.00 us | -35.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 70 | 3.22 ms | roi_bound | 1.03 ms | 1.19 ms | 1.00 ms | -217.00 us | 74.00 us | 165.00 us | -4.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 150 | 3.19 ms | mask_bound | 1.12 ms | 1.08 ms | 999.00 us | -194.00 us | -17.00 us | 272.00 us | 1.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 116 | 3.25 ms | aggregate_under_stage_targets | 1.05 ms | 1.24 ms | 960.00 us | -253.00 us | 48.00 us | 110.00 us | 40.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 3.18 ms | aggregate_under_stage_targets | 988.00 us | 1.24 ms | 959.00 us | -184.00 us | 112.00 us | 115.00 us | 41.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 151 | 3.00 ms | on_target | 1.05 ms | 997.00 us | 956.00 us | 0 ns | 53.00 us | 353.00 us | 44.00 us | 3166 | 12 | 12 | 26367 | 4 | 1 | 14787 | 3689 | 10583 | 515 | 13977 | 11698 | 11698 | 0 | 0 | 600 | 523 |
| 169 | 3.30 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 955.00 us | -302.00 us | 91.00 us | 13.00 us | 45.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 157 | 3.03 ms | aggregate_under_stage_targets | 976.00 us | 1.10 ms | 949.00 us | -29.00 us | 124.00 us | 248.00 us | 51.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.42 ms | roi_bound | 974.00 us | 1.27 ms | 1.18 ms | -424.00 us | 126.00 us | 79.00 us | -178.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.68 ms | roi_bound | 990.00 us | 1.08 ms | 1.61 ms | -682.00 us | 110.00 us | 273.00 us | -613.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.26 ms | roi_bound | 979.00 us | 1.20 ms | 1.08 ms | -260.00 us | 121.00 us | 148.00 us | -78.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 975.00 us | 1.34 ms | 942.00 us | -255.00 us | 125.00 us | 14.00 us | 58.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 3.05 ms | aggregate_under_stage_targets | 1.04 ms | 1.07 ms | 935.00 us | -49.00 us | 56.00 us | 281.00 us | 65.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.96 ms | on_target | 975.00 us | 1.13 ms | 850.00 us | 43.00 us | 125.00 us | 220.00 us | 150.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.25 ms | aggregate_under_stage_targets | 1.05 ms | 1.24 ms | 960.00 us | -253.00 us | 48.00 us | 110.00 us | 40.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.39 ms | roi_bound | 996.00 us | 1.17 ms | 1.23 ms | -394.00 us | 104.00 us | 178.00 us | -226.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.92 ms | on_target | 1.09 ms | 1.02 ms | 805.00 us | 84.00 us | 6.00 us | 334.00 us | 195.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.21 ms | roi_bound | 985.00 us | 1.02 ms | 1.20 ms | -210.00 us | 115.00 us | 329.00 us | -202.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.20 ms | roi_bound | 1.00 ms | 1.15 ms | 1.04 ms | -198.00 us | 98.00 us | 200.00 us | -45.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.28 ms | roi_bound | 1.01 ms | 1.08 ms | 1.19 ms | -280.00 us | 86.00 us | 273.00 us | -188.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.03 ms | aggregate_under_stage_targets | 976.00 us | 1.10 ms | 949.00 us | -29.00 us | 124.00 us | 248.00 us | 51.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.33 ms | roi_bound | 981.00 us | 1.21 ms | 1.14 ms | -328.00 us | 119.00 us | 142.00 us | -138.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.95 ms | mixed | 972.00 us | 1.82 ms | 1.16 ms | -951.00 us | 128.00 us | -467.00 us | -161.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.89 ms | mixed | 972.00 us | 1.64 ms | 1.27 ms | -890.00 us | 128.00 us | -294.00 us | -274.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.89 ms | on_target | 976.00 us | 1.03 ms | 881.00 us | 109.00 us | 124.00 us | 317.00 us | 119.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 3.19 ms | mask_bound | 1.12 ms | 1.08 ms | 999.00 us | -194.00 us | -17.00 us | 272.00 us | 1.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.75 ms | on_target | 974.00 us | 1.03 ms | 744.00 us | 247.00 us | 126.00 us | 315.00 us | 256.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.30 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 955.00 us | -302.00 us | 91.00 us | 13.00 us | 45.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.89 ms | mixed | 972.00 us | 1.64 ms | 1.27 ms | -890.00 us | 128.00 us | -294.00 us | -274.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.90 ms | on_target | 979.00 us | 1.48 ms | 450.00 us | 95.00 us | 121.00 us | -125.00 us | 550.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.21 ms | ccl_bound | 978.00 us | 1.47 ms | 762.00 us | -213.00 us | 122.00 us | -122.00 us | 238.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.94 ms | on_target | 967.00 us | 1.47 ms | 501.00 us | 60.00 us | 133.00 us | -121.00 us | 499.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.10 ms | ccl_bound | 977.00 us | 1.44 ms | 680.00 us | -96.00 us | 123.00 us | -89.00 us | 320.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 3.13 ms | mixed | 1.14 ms | 1.44 ms | 541.00 us | -128.00 us | -42.00 us | -94.00 us | 459.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.30 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 955.00 us | -302.00 us | 91.00 us | 13.00 us | 45.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.62 ms | mixed | 983.00 us | 1.40 ms | 1.23 ms | -619.00 us | 117.00 us | -54.00 us | -231.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.95 ms | on_target | 977.00 us | 1.36 ms | 608.00 us | 48.00 us | 123.00 us | -15.00 us | 392.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 975.00 us | 1.34 ms | 942.00 us | -255.00 us | 125.00 us | 14.00 us | 58.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.75 ms | ccl_bound | 993.00 us | 1.81 ms | 942.00 us | -748.00 us | 107.00 us | -462.00 us | 58.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.95 ms | on_target | 1.02 ms | 1.51 ms | 413.00 us | 50.00 us | 80.00 us | -165.00 us | 587.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.88 ms | on_target | 984.00 us | 1.32 ms | 575.00 us | 122.00 us | 116.00 us | 32.00 us | 425.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 3.40 ms | mask_bound | 1.45 ms | 1.28 ms | 666.00 us | -403.00 us | -352.00 us | 66.00 us | 334.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.41 ms | mixed | 989.00 us | 1.39 ms | 1.03 ms | -411.00 us | 111.00 us | -37.00 us | -35.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.23 ms | ccl_bound | 973.00 us | 1.43 ms | 831.00 us | -230.00 us | 127.00 us | -76.00 us | 169.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.10 ms | aggregate_under_stage_targets | 997.00 us | 1.26 ms | 842.00 us | -97.00 us | 103.00 us | 93.00 us | 158.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.87 ms | on_target | 975.00 us | 1.30 ms | 596.00 us | 126.00 us | 125.00 us | 48.00 us | 404.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.01 ms | ccl_bound | 980.00 us | 1.40 ms | 635.00 us | -11.00 us | 120.00 us | -46.00 us | 365.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.94 ms | on_target | 992.00 us | 1.39 ms | 555.00 us | 65.00 us | 108.00 us | -37.00 us | 445.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.89 ms | mixed | 972.00 us | 1.64 ms | 1.27 ms | -890.00 us | 128.00 us | -294.00 us | -274.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.90 ms | on_target | 979.00 us | 1.48 ms | 450.00 us | 95.00 us | 121.00 us | -125.00 us | 550.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.21 ms | ccl_bound | 978.00 us | 1.47 ms | 762.00 us | -213.00 us | 122.00 us | -122.00 us | 238.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.10 ms | ccl_bound | 977.00 us | 1.44 ms | 680.00 us | -96.00 us | 123.00 us | -89.00 us | 320.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.94 ms | on_target | 967.00 us | 1.47 ms | 501.00 us | 60.00 us | 133.00 us | -121.00 us | 499.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 3.13 ms | mixed | 1.14 ms | 1.44 ms | 541.00 us | -128.00 us | -42.00 us | -94.00 us | 459.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.62 ms | mixed | 983.00 us | 1.40 ms | 1.23 ms | -619.00 us | 117.00 us | -54.00 us | -231.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.41 ms | mixed | 989.00 us | 1.39 ms | 1.03 ms | -411.00 us | 111.00 us | -37.00 us | -35.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.01 ms | ccl_bound | 980.00 us | 1.40 ms | 635.00 us | -11.00 us | 120.00 us | -46.00 us | 365.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.95 ms | on_target | 1.02 ms | 1.51 ms | 413.00 us | 50.00 us | 80.00 us | -165.00 us | 587.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.23 ms | ccl_bound | 973.00 us | 1.43 ms | 831.00 us | -230.00 us | 127.00 us | -76.00 us | 169.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.17 ms | ccl_bound | 992.00 us | 1.37 ms | 806.00 us | -171.00 us | 108.00 us | -22.00 us | 194.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.94 ms | on_target | 992.00 us | 1.39 ms | 555.00 us | 65.00 us | 108.00 us | -37.00 us | 445.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.95 ms | on_target | 977.00 us | 1.36 ms | 608.00 us | 48.00 us | 123.00 us | -15.00 us | 392.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 975.00 us | 1.34 ms | 942.00 us | -255.00 us | 125.00 us | 14.00 us | 58.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.30 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 955.00 us | -302.00 us | 91.00 us | 13.00 us | 45.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.88 ms | on_target | 984.00 us | 1.32 ms | 575.00 us | 122.00 us | 116.00 us | 32.00 us | 425.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.91 ms | on_target | 1.08 ms | 1.31 ms | 519.00 us | 91.00 us | 19.00 us | 42.00 us | 481.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.87 ms | on_target | 975.00 us | 1.30 ms | 596.00 us | 126.00 us | 125.00 us | 48.00 us | 404.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.96 ms | on_target | 1.04 ms | 1.30 ms | 619.00 us | 43.00 us | 60.00 us | 53.00 us | 381.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

