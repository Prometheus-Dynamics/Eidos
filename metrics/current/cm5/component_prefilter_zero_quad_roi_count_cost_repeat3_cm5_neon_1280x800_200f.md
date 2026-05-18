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
| estimated_total | 2.79 ms | 2.77 ms | 3.26 ms | 8.02 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 998.78 us | 984.13 us | 1.06 ms | 1.56 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.15 ms | 1.13 ms | 1.39 ms | 1.67 ms |
| run_length_ccl_scan | 1.12 ms | 1.10 ms | 1.36 ms | 1.62 ms |
| run_length_ccl_finalize | 27.74 us | 26.83 us | 37.57 us | 45.81 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 27.74 us | 26.83 us | 37.57 us | 45.81 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 641.99 us | 603.89 us | 1.05 ms | 5.39 ms |
| roi_decode | 10.63 us | 9.72 us | 20.63 us | 44.69 us |
| roi_prefilter_candidate_decode_total | 652.95 us | 612.54 us | 1.06 ms | 5.40 ms |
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
| > 2.50 ms | 159 |
| > 3.00 ms | 35 |
| > 3.50 ms | 3 |
| > 4.00 ms | 1 |
| real max | 8.02 ms |
| diagnostic max without single slowest frame | 3.82 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 2 |
| ccl_bound | 4 |
| roi_bound | 9 |
| mixed | 4 |
| aggregate_under_stage_targets | 16 |
| total | 35 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 2 |
| ccl | 4 |
| roi | 9 |
| mask+ccl | 1 |
| mask+roi | 1 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 16 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 14 | 8.02 ms | 1.56 ms | 1.06 ms | 5.39 ms | 16538 | 20.53% | 76.82% | 2.63% | 9 | 26186 | 9 | 26186 | 5986 | 2919 |
| ccl | 38 | 3.82 ms | 987.00 us | 1.67 ms | 1.17 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| roi | 14 | 8.02 ms | 1.56 ms | 1.06 ms | 5.39 ms | 16538 | 20.53% | 76.82% | 2.63% | 9 | 26186 | 9 | 26186 | 5986 | 2919 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 14 | 8.02 ms | 1.06 ms | 5.39 ms | 16538 | 3396 | 12706 | 436 | 20.53% | 76.82% | 2.63% | 9 | 26186 | 9 | 26186 | 5986 | 1 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | 1.67 ms | 1.17 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 14 | 8.02 ms | 1.06 ms | 5.39 ms | 16538 | 3396 | 12706 | 436 | 20.53% | 76.82% | 2.63% | 9 | 26186 | 9 | 26186 | 5986 | 1 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 14 | 8.02 ms | 1.56 ms | 1.06 ms | 5.39 ms | 9 | 26186 | 9 | 26186 | 5986 | 1 | 2919 | 16538 | 20.53% | 76.82% | 2.63% |
| 3 | 3.68 ms | 998.00 us | 1.09 ms | 1.59 ms | 13 | 51782 | 13 | 51782 | 16368 | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.34 ms | 979.00 us | 1.15 ms | 1.21 ms | 10 | 39430 | 10 | 39430 | 19153 | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.22 ms | 1.00 ms | 1.03 ms | 1.19 ms | 12 | 38466 | 12 | 38466 | 7176 | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.13 ms | 978.00 us | 1.05 ms | 1.10 ms | 9 | 35425 | 9 | 35425 | 11934 | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 14
- roi_time: 5.39 ms
- merged_rois: 9
- merged_roi_area: 26186
- largest_roi_area: 5986

| Rank | ROI Area | Share |
| ---: | ---: | ---: |
| 1 | 5986 | 22.85% |
| 2 | 4268 | 16.29% |
| 3 | 3726 | 14.22% |
| 4 | 3096 | 11.82% |
| 5 | 2856 | 10.90% |
| 6 | 2050 | 7.82% |
| 7 | 1620 | 6.18% |
| 8 | 1598 | 6.10% |


## Worst ROI Frame Timing Breakdown

- frame: 14
- roi_time: 5.39 ms
- merged_rois: 9
- merged_roi_area: 26186

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 4.59 ms | 3096 | 685 | 22.12% | 130 | 658 | 0 | 36 | 0 | 85.05% | 11.82% |
| 2 | 110.00 us | 4268 | 791 | 18.53% | 121 | 652 | 1 | 43 | 0 | 2.03% | 16.29% |
| 3 | 106.00 us | 3726 | 673 | 18.06% | 115 | 553 | 2 | 52 | 0 | 1.96% | 14.22% |
| 4 | 97.00 us | 5986 | 1639 | 27.38% | 366 | 1561 | 1 | 72 | 1 | 1.79% | 22.85% |
| 5 | 94.00 us | 2856 | 615 | 21.53% | 166 | 633 | 0 | 84 | 0 | 1.74% | 10.90% |
| 6 | 65.00 us | 1598 | 489 | 30.60% | 138 | 477 | 4 | 30 | 0 | 1.20% | 6.10% |
| 7 | 65.00 us | 2050 | 398 | 19.41% | 97 | 403 | 2 | 48 | 0 | 1.20% | 7.82% |
| 8 | 61.00 us | 1620 | 615 | 37.96% | 113 | 540 | 0 | 36 | 0 | 1.13% | 6.18% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 75.96 ms | 82.70% | 367 | 15.88 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 91.84 ms | 67.00 us | 30 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 9.96 ms | 63.24% | 72 | 5.79 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 15.75 ms | 117.00 us | 20 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.34 ms | 71.05% | 2 | 955.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.30 ms | 412.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 4.59 ms | 3096 | 685 | 22.12% | 130 | 658 | 0 | 36 | 5.19% | 5.19% |
| 2 | 491.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.55% | 5.75% |
| 3 | 429.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.48% | 6.24% |
| 4 | 419.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.47% | 6.71% |
| 5 | 393.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.44% | 7.15% |
| 6 | 374.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 7.58% |
| 7 | 343.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.38% | 7.97% |
| 8 | 341.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.38% | 8.35% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 14 | 8.02 ms | 5.39 ms | 5.13 ms | 95.12% | 20200 | 77.14% | 8 | 9 | 26186 | 1 |
| 2 | 3 | 3.68 ms | 1.59 ms | 1.37 ms | 85.94% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 3 | 38 | 3.82 ms | 1.17 ms | 989.00 us | 84.81% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 199 | 3.22 ms | 1.19 ms | 908.00 us | 76.49% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 5 | 49 | 3.35 ms | 1.05 ms | 875.00 us | 83.33% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 6 | 20 | 3.34 ms | 1.12 ms | 831.00 us | 73.99% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 7 | 27 | 3.41 ms | 1.02 ms | 831.00 us | 81.71% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 8 | 121 | 3.40 ms | 1.12 ms | 823.00 us | 73.28% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 117 | 3.26 ms | 1.07 ms | 819.00 us | 76.54% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 10 | 116 | 3.18 ms | 948.00 us | 796.00 us | 83.96% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 163 | 3.02 ms | 926.00 us | 763.00 us | 82.39% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 7 | 2.90 ms | 872.00 us | 751.00 us | 86.12% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 14 | 5.13 ms | 8 | 20200 | 7 | 1 | 0 | small |
| 2 | 3 | 1.37 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 3 | 38 | 989.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 199 | 908.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 5 | 49 | 875.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 6 | 20 | 831.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 7 | 27 | 831.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 8 | 121 | 823.00 us | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.62 ms | 213.00 us | 83.00 us | 505.00 us |
| 4-7 | 125 | 672 | 1751330 | 53.39 ms | 427.00 us | 79.00 us | 823.00 us |
| 8-11 | 29 | 259 | 639834 | 24.43 ms | 842.00 us | 94.00 us | 5.13 ms |
| 12+ | 1 | 12 | 26041 | 831.00 us | 831.00 us | 69.00 us | 831.00 us |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.1128 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 153 | 3.25 ms | 253.00 us | 1.05 ms | 1.25 ms | 952.00 us | 47.00 us | 102.00 us | 48.00 us | 18634 | 11 | 28666 |
| 124 | 3.25 ms | 249.00 us | 979.00 us | 1.34 ms | 927.00 us | 121.00 us | 8.00 us | 73.00 us | 20882 | 8 | 44015 |
| 169 | 3.24 ms | 240.00 us | 976.00 us | 1.34 ms | 922.00 us | 124.00 us | 8.00 us | 78.00 us | 20835 | 12 | 29067 |
| 116 | 3.18 ms | 178.00 us | 989.00 us | 1.24 ms | 948.00 us | 111.00 us | 110.00 us | 52.00 us | 18987 | 6 | 40701 |
| 155 | 3.11 ms | 109.00 us | 995.00 us | 1.26 ms | 851.00 us | 105.00 us | 88.00 us | 149.00 us | 18632 | 10 | 27279 |
| 171 | 3.10 ms | 102.00 us | 985.00 us | 1.28 ms | 840.00 us | 115.00 us | 73.00 us | 160.00 us | 19474 | 9 | 23900 |
| 168 | 3.10 ms | 98.00 us | 976.00 us | 1.31 ms | 814.00 us | 124.00 us | 42.00 us | 186.00 us | 20310 | 10 | 25278 |
| 45 | 3.09 ms | 89.00 us | 992.00 us | 1.25 ms | 841.00 us | 108.00 us | 95.00 us | 159.00 us | 19890 | 11 | 24303 |
| 113 | 3.08 ms | 83.00 us | 1.06 ms | 1.28 ms | 738.00 us | 40.00 us | 66.00 us | 262.00 us | 19526 | 8 | 23637 |
| 157 | 3.04 ms | 42.00 us | 981.00 us | 1.12 ms | 943.00 us | 119.00 us | 233.00 us | 57.00 us | 16723 | 12 | 34474 |
| 154 | 3.04 ms | 39.00 us | 1.01 ms | 1.28 ms | 749.00 us | 89.00 us | 72.00 us | 251.00 us | 19032 | 7 | 20709 |
| 92 | 3.03 ms | 29.00 us | 1.05 ms | 1.18 ms | 805.00 us | 54.00 us | 173.00 us | 195.00 us | 17707 | 8 | 23545 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 6 | 342.37 | 5018 |
| mask_excess_over_stage_target_us | 0 | 20.57 | 464 |
| ccl_excess_over_stage_target_us | 0 | 20.80 | 317 |
| roi_excess_over_stage_target_us | 0 | 173.43 | 4394 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 8 |
| ccl | 13 |
| roi | 14 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 14 | 8.02 ms | mixed | 1.56 ms | 1.06 ms | 5.39 ms | -5.02 ms | -464.00 us | 291.00 us | -4.39 ms | 2919 | 9 | 9 | 26186 | 1 | 0 | 16538 | 3396 | 12706 | 436 | 15723 | 13676 | 13676 | 0 | 0 | 534 | 477 |
| 38 | 3.82 ms | mixed | 987.00 us | 1.67 ms | 1.17 ms | -821.00 us | 113.00 us | -317.00 us | -166.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.68 ms | roi_bound | 998.00 us | 1.09 ms | 1.59 ms | -683.00 us | 102.00 us | 260.00 us | -594.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 27 | 3.41 ms | mixed | 977.00 us | 1.41 ms | 1.02 ms | -408.00 us | 123.00 us | -63.00 us | -17.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 3.40 ms | roi_bound | 972.00 us | 1.31 ms | 1.12 ms | -403.00 us | 128.00 us | 43.00 us | -123.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 3.35 ms | roi_bound | 990.00 us | 1.31 ms | 1.05 ms | -351.00 us | 110.00 us | 40.00 us | -50.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 161 | 3.34 ms | roi_bound | 979.00 us | 1.15 ms | 1.21 ms | -338.00 us | 121.00 us | 202.00 us | -210.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 3.34 ms | roi_bound | 990.00 us | 1.22 ms | 1.12 ms | -336.00 us | 110.00 us | 127.00 us | -123.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 34 | 3.30 ms | mixed | 1.14 ms | 1.37 ms | 789.00 us | -300.00 us | -41.00 us | -20.00 us | 211.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 117 | 3.26 ms | roi_bound | 982.00 us | 1.21 ms | 1.07 ms | -264.00 us | 118.00 us | 138.00 us | -70.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 153 | 3.25 ms | aggregate_under_stage_targets | 1.05 ms | 1.25 ms | 952.00 us | -253.00 us | 47.00 us | 102.00 us | 48.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 979.00 us | 1.34 ms | 927.00 us | -249.00 us | 121.00 us | 8.00 us | 73.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 173 | 3.24 ms | mask_bound | 1.17 ms | 1.21 ms | 865.00 us | -243.00 us | -65.00 us | 138.00 us | 135.00 us | 4671 | 12 | 12 | 27959 | 5 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |
| 169 | 3.24 ms | aggregate_under_stage_targets | 976.00 us | 1.34 ms | 922.00 us | -240.00 us | 124.00 us | 8.00 us | 78.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 0 | 3.24 ms | mask_bound | 1.25 ms | 1.21 ms | 779.00 us | -236.00 us | -150.00 us | 144.00 us | 221.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 199 | 3.22 ms | roi_bound | 1.00 ms | 1.03 ms | 1.19 ms | -221.00 us | 98.00 us | 318.00 us | -187.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 28 | 3.21 ms | ccl_bound | 974.00 us | 1.49 ms | 749.00 us | -214.00 us | 126.00 us | -140.00 us | 251.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 116 | 3.18 ms | aggregate_under_stage_targets | 989.00 us | 1.24 ms | 948.00 us | -178.00 us | 111.00 us | 110.00 us | 52.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 160 | 3.18 ms | roi_bound | 979.00 us | 1.17 ms | 1.03 ms | -176.00 us | 121.00 us | 185.00 us | -31.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.13 ms | roi_bound | 978.00 us | 1.05 ms | 1.10 ms | -135.00 us | 122.00 us | 299.00 us | -105.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 14 | 8.02 ms | mixed | 1.56 ms | 1.06 ms | 5.39 ms | -5.02 ms | -464.00 us | 291.00 us | -4.39 ms | 2919 | 9 | 9 | 26186 | 1 | 0 | 16538 | 3396 | 12706 | 436 | 15723 | 13676 | 13676 | 0 | 0 | 534 | 477 |
| 194 | 2.91 ms | on_target | 1.33 ms | 1.16 ms | 415.00 us | 88.00 us | -232.00 us | 186.00 us | 585.00 us | 3853 | 5 | 5 | 15395 | 2 | 2 | 16914 | 4426 | 11932 | 556 | 16090 | 13145 | 13145 | 0 | 0 | 657 | 573 |
| 0 | 3.24 ms | mask_bound | 1.25 ms | 1.21 ms | 779.00 us | -236.00 us | -150.00 us | 144.00 us | 221.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 173 | 3.24 ms | mask_bound | 1.17 ms | 1.21 ms | 865.00 us | -243.00 us | -65.00 us | 138.00 us | 135.00 us | 4671 | 12 | 12 | 27959 | 5 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |
| 52 | 2.86 ms | on_target | 1.16 ms | 1.32 ms | 376.00 us | 138.00 us | -63.00 us | 28.00 us | 624.00 us | 5111 | 6 | 6 | 10659 | 3 | 0 | 19970 | 5638 | 13860 | 472 | 19176 | 14902 | 14902 | 0 | 0 | 570 | 527 |
| 34 | 3.30 ms | mixed | 1.14 ms | 1.37 ms | 789.00 us | -300.00 us | -41.00 us | -20.00 us | 211.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 94 | 2.85 ms | on_target | 1.10 ms | 1.17 ms | 576.00 us | 147.00 us | -3.00 us | 177.00 us | 424.00 us | 5112 | 7 | 7 | 17698 | 2 | 2 | 17680 | 5571 | 11674 | 435 | 16868 | 12616 | 12616 | 0 | 0 | 507 | 459 |
| 72 | 2.65 ms | on_target | 1.08 ms | 1.10 ms | 472.00 us | 350.00 us | 24.00 us | 249.00 us | 528.00 us | 3794 | 7 | 7 | 13922 | 2 | 1 | 15065 | 4215 | 10437 | 413 | 14234 | 11316 | 11316 | 0 | 0 | 466 | 421 |
| 113 | 3.08 ms | aggregate_under_stage_targets | 1.06 ms | 1.28 ms | 738.00 us | -83.00 us | 40.00 us | 66.00 us | 262.00 us | 5440 | 8 | 8 | 23637 | 3 | 1 | 19526 | 5999 | 13027 | 500 | 18698 | 14124 | 14124 | 0 | 0 | 597 | 559 |
| 47 | 3.01 ms | aggregate_under_stage_targets | 1.06 ms | 1.27 ms | 680.00 us | -6.00 us | 44.00 us | 81.00 us | 320.00 us | 4780 | 8 | 8 | 20622 | 2 | 1 | 19770 | 5274 | 14038 | 458 | 18978 | 15042 | 15042 | 0 | 0 | 546 | 494 |
| 4 | 2.71 ms | on_target | 1.05 ms | 1.08 ms | 574.00 us | 294.00 us | 45.00 us | 273.00 us | 426.00 us | 2664 | 8 | 8 | 15958 | 2 | 0 | 17673 | 3174 | 14009 | 490 | 16826 | 15081 | 15081 | 0 | 0 | 582 | 510 |
| 192 | 2.47 ms | on_target | 1.05 ms | 1.06 ms | 357.00 us | 527.00 us | 45.00 us | 289.00 us | 643.00 us | 3474 | 5 | 5 | 14664 | 2 | 2 | 16089 | 4005 | 11578 | 506 | 15249 | 12692 | 12692 | 0 | 0 | 608 | 531 |
| 153 | 3.25 ms | aggregate_under_stage_targets | 1.05 ms | 1.25 ms | 952.00 us | -253.00 us | 47.00 us | 102.00 us | 48.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 92 | 3.03 ms | aggregate_under_stage_targets | 1.05 ms | 1.18 ms | 805.00 us | -29.00 us | 54.00 us | 173.00 us | 195.00 us | 5019 | 8 | 8 | 23545 | 2 | 2 | 17707 | 5469 | 11817 | 421 | 16897 | 12728 | 12728 | 0 | 0 | 490 | 450 |
| 32 | 2.78 ms | on_target | 1.04 ms | 1.41 ms | 330.00 us | 218.00 us | 58.00 us | -59.00 us | 670.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 132 | 2.38 ms | on_target | 1.03 ms | 964.00 us | 390.00 us | 615.00 us | 70.00 us | 386.00 us | 610.00 us | 3074 | 5 | 5 | 13836 | 2 | 2 | 13915 | 3556 | 9893 | 466 | 13109 | 10893 | 10893 | 0 | 0 | 534 | 482 |
| 172 | 2.81 ms | on_target | 1.03 ms | 1.20 ms | 578.00 us | 191.00 us | 71.00 us | 149.00 us | 422.00 us | 5044 | 7 | 7 | 19249 | 3 | 1 | 18059 | 5558 | 11969 | 532 | 17264 | 13101 | 13101 | 0 | 0 | 600 | 514 |
| 73 | 2.39 ms | on_target | 1.02 ms | 1.02 ms | 347.00 us | 610.00 us | 77.00 us | 332.00 us | 653.00 us | 3700 | 5 | 5 | 10203 | 1 | 0 | 15085 | 4136 | 10537 | 412 | 14298 | 11424 | 11424 | 0 | 0 | 475 | 436 |
| 188 | 2.36 ms | on_target | 1.02 ms | 1.05 ms | 284.00 us | 640.00 us | 77.00 us | 299.00 us | 716.00 us | 3792 | 4 | 4 | 11980 | 2 | 2 | 16131 | 4335 | 11275 | 521 | 15307 | 12422 | 12422 | 0 | 0 | 626 | 543 |
| 51 | 3.00 ms | on_target | 1.02 ms | 1.32 ms | 657.00 us | 2.00 us | 78.00 us | 32.00 us | 343.00 us | 5086 | 8 | 8 | 18143 | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 987.00 us | 1.67 ms | 1.17 ms | -821.00 us | 113.00 us | -317.00 us | -166.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.90 ms | on_target | 1.00 ms | 1.49 ms | 406.00 us | 99.00 us | 97.00 us | -141.00 us | 594.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.21 ms | ccl_bound | 974.00 us | 1.49 ms | 749.00 us | -214.00 us | 126.00 us | -140.00 us | 251.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.07 ms | ccl_bound | 996.00 us | 1.45 ms | 618.00 us | -69.00 us | 104.00 us | -104.00 us | 382.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.89 ms | on_target | 976.00 us | 1.45 ms | 471.00 us | 107.00 us | 124.00 us | -95.00 us | 529.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.92 ms | on_target | 976.00 us | 1.43 ms | 514.00 us | 76.00 us | 124.00 us | -83.00 us | 486.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 27 | 3.41 ms | mixed | 977.00 us | 1.41 ms | 1.02 ms | -408.00 us | 123.00 us | -63.00 us | -17.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 30 | 3.09 ms | ccl_bound | 981.00 us | 1.41 ms | 702.00 us | -93.00 us | 119.00 us | -59.00 us | 298.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 32 | 2.78 ms | on_target | 1.04 ms | 1.41 ms | 330.00 us | 218.00 us | 58.00 us | -59.00 us | 670.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 35 | 3.00 ms | on_target | 984.00 us | 1.39 ms | 623.00 us | 0 ns | 116.00 us | -43.00 us | 377.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 40 | 2.95 ms | on_target | 997.00 us | 1.39 ms | 565.00 us | 52.00 us | 103.00 us | -35.00 us | 435.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 36 | 3.10 ms | ccl_bound | 981.00 us | 1.38 ms | 742.00 us | -100.00 us | 119.00 us | -25.00 us | 258.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 33 | 2.91 ms | on_target | 1.01 ms | 1.37 ms | 536.00 us | 86.00 us | 94.00 us | -21.00 us | 464.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 34 | 3.30 ms | mixed | 1.14 ms | 1.37 ms | 789.00 us | -300.00 us | -41.00 us | -20.00 us | 211.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 50 | 2.84 ms | on_target | 985.00 us | 1.34 ms | 514.00 us | 157.00 us | 115.00 us | 8.00 us | 486.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 979.00 us | 1.34 ms | 927.00 us | -249.00 us | 121.00 us | 8.00 us | 73.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.24 ms | aggregate_under_stage_targets | 976.00 us | 1.34 ms | 922.00 us | -240.00 us | 124.00 us | 8.00 us | 78.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.90 ms | on_target | 980.00 us | 1.34 ms | 582.00 us | 99.00 us | 120.00 us | 12.00 us | 418.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 120 | 2.90 ms | on_target | 981.00 us | 1.33 ms | 588.00 us | 101.00 us | 119.00 us | 20.00 us | 412.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 52 | 2.86 ms | on_target | 1.16 ms | 1.32 ms | 376.00 us | 138.00 us | -63.00 us | 28.00 us | 624.00 us | 5111 | 6 | 6 | 10659 | 3 | 0 | 19970 | 5638 | 13860 | 472 | 19176 | 14902 | 14902 | 0 | 0 | 570 | 527 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 14 | 8.02 ms | mixed | 1.56 ms | 1.06 ms | 5.39 ms | -5.02 ms | -464.00 us | 291.00 us | -4.39 ms | 2919 | 9 | 9 | 26186 | 1 | 0 | 16538 | 3396 | 12706 | 436 | 15723 | 13676 | 13676 | 0 | 0 | 534 | 477 |
| 3 | 3.68 ms | roi_bound | 998.00 us | 1.09 ms | 1.59 ms | -683.00 us | 102.00 us | 260.00 us | -594.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.34 ms | roi_bound | 979.00 us | 1.15 ms | 1.21 ms | -338.00 us | 121.00 us | 202.00 us | -210.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.22 ms | roi_bound | 1.00 ms | 1.03 ms | 1.19 ms | -221.00 us | 98.00 us | 318.00 us | -187.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.82 ms | mixed | 987.00 us | 1.67 ms | 1.17 ms | -821.00 us | 113.00 us | -317.00 us | -166.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 3.34 ms | roi_bound | 990.00 us | 1.22 ms | 1.12 ms | -336.00 us | 110.00 us | 127.00 us | -123.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 3.40 ms | roi_bound | 972.00 us | 1.31 ms | 1.12 ms | -403.00 us | 128.00 us | 43.00 us | -123.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 3.13 ms | roi_bound | 978.00 us | 1.05 ms | 1.10 ms | -135.00 us | 122.00 us | 299.00 us | -105.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.26 ms | roi_bound | 982.00 us | 1.21 ms | 1.07 ms | -264.00 us | 118.00 us | 138.00 us | -70.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 3.35 ms | roi_bound | 990.00 us | 1.31 ms | 1.05 ms | -351.00 us | 110.00 us | 40.00 us | -50.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 3.18 ms | roi_bound | 979.00 us | 1.17 ms | 1.03 ms | -176.00 us | 121.00 us | 185.00 us | -31.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.41 ms | mixed | 977.00 us | 1.41 ms | 1.02 ms | -408.00 us | 123.00 us | -63.00 us | -17.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 2.95 ms | on_target | 979.00 us | 1.01 ms | 968.00 us | 46.00 us | 121.00 us | 343.00 us | 32.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 3.25 ms | aggregate_under_stage_targets | 1.05 ms | 1.25 ms | 952.00 us | -253.00 us | 47.00 us | 102.00 us | 48.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 3.18 ms | aggregate_under_stage_targets | 989.00 us | 1.24 ms | 948.00 us | -178.00 us | 111.00 us | 110.00 us | 52.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 981.00 us | 1.12 ms | 943.00 us | -42.00 us | 119.00 us | 233.00 us | 57.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 979.00 us | 1.34 ms | 927.00 us | -249.00 us | 121.00 us | 8.00 us | 73.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 163 | 3.02 ms | aggregate_under_stage_targets | 991.00 us | 1.10 ms | 926.00 us | -16.00 us | 109.00 us | 253.00 us | 74.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 169 | 3.24 ms | aggregate_under_stage_targets | 976.00 us | 1.34 ms | 922.00 us | -240.00 us | 124.00 us | 8.00 us | 78.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 130 | 2.96 ms | on_target | 977.00 us | 1.07 ms | 909.00 us | 41.00 us | 123.00 us | 278.00 us | 91.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.40 ms | roi_bound | 972.00 us | 1.31 ms | 1.12 ms | -403.00 us | 128.00 us | 43.00 us | -123.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.68 ms | roi_bound | 998.00 us | 1.09 ms | 1.59 ms | -683.00 us | 102.00 us | 260.00 us | -594.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.26 ms | roi_bound | 982.00 us | 1.21 ms | 1.07 ms | -264.00 us | 118.00 us | 138.00 us | -70.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 979.00 us | 1.34 ms | 927.00 us | -249.00 us | 121.00 us | 8.00 us | 73.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.96 ms | on_target | 977.00 us | 1.07 ms | 909.00 us | 41.00 us | 123.00 us | 278.00 us | 91.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.96 ms | on_target | 988.00 us | 1.14 ms | 826.00 us | 42.00 us | 112.00 us | 207.00 us | 174.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.18 ms | aggregate_under_stage_targets | 989.00 us | 1.24 ms | 948.00 us | -178.00 us | 111.00 us | 110.00 us | 52.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.34 ms | roi_bound | 979.00 us | 1.15 ms | 1.21 ms | -338.00 us | 121.00 us | 202.00 us | -210.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.81 ms | on_target | 991.00 us | 1.02 ms | 794.00 us | 194.00 us | 109.00 us | 330.00 us | 206.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.22 ms | roi_bound | 1.00 ms | 1.03 ms | 1.19 ms | -221.00 us | 98.00 us | 318.00 us | -187.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.18 ms | roi_bound | 979.00 us | 1.17 ms | 1.03 ms | -176.00 us | 121.00 us | 185.00 us | -31.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.13 ms | roi_bound | 978.00 us | 1.05 ms | 1.10 ms | -135.00 us | 122.00 us | 299.00 us | -105.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 981.00 us | 1.12 ms | 943.00 us | -42.00 us | 119.00 us | 233.00 us | 57.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.34 ms | roi_bound | 990.00 us | 1.22 ms | 1.12 ms | -336.00 us | 110.00 us | 127.00 us | -123.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.35 ms | roi_bound | 990.00 us | 1.31 ms | 1.05 ms | -351.00 us | 110.00 us | 40.00 us | -50.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.82 ms | mixed | 987.00 us | 1.67 ms | 1.17 ms | -821.00 us | 113.00 us | -317.00 us | -166.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.90 ms | on_target | 985.00 us | 1.04 ms | 872.00 us | 103.00 us | 115.00 us | 310.00 us | 128.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.95 ms | on_target | 979.00 us | 1.01 ms | 968.00 us | 46.00 us | 121.00 us | 343.00 us | 32.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.77 ms | on_target | 989.00 us | 1.04 ms | 747.00 us | 227.00 us | 111.00 us | 313.00 us | 253.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.24 ms | aggregate_under_stage_targets | 976.00 us | 1.34 ms | 922.00 us | -240.00 us | 124.00 us | 8.00 us | 78.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 987.00 us | 1.67 ms | 1.17 ms | -821.00 us | 113.00 us | -317.00 us | -166.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.90 ms | on_target | 1.00 ms | 1.49 ms | 406.00 us | 99.00 us | 97.00 us | -141.00 us | 594.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.21 ms | ccl_bound | 974.00 us | 1.49 ms | 749.00 us | -214.00 us | 126.00 us | -140.00 us | 251.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.89 ms | on_target | 976.00 us | 1.45 ms | 471.00 us | 107.00 us | 124.00 us | -95.00 us | 529.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.07 ms | ccl_bound | 996.00 us | 1.45 ms | 618.00 us | -69.00 us | 104.00 us | -104.00 us | 382.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.92 ms | on_target | 976.00 us | 1.43 ms | 514.00 us | 76.00 us | 124.00 us | -83.00 us | 486.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.24 ms | aggregate_under_stage_targets | 976.00 us | 1.34 ms | 922.00 us | -240.00 us | 124.00 us | 8.00 us | 78.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.09 ms | ccl_bound | 981.00 us | 1.41 ms | 702.00 us | -93.00 us | 119.00 us | -59.00 us | 298.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.95 ms | on_target | 997.00 us | 1.39 ms | 565.00 us | 52.00 us | 103.00 us | -35.00 us | 435.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 979.00 us | 1.34 ms | 927.00 us | -249.00 us | 121.00 us | 8.00 us | 73.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.10 ms | aggregate_under_stage_targets | 976.00 us | 1.31 ms | 814.00 us | -98.00 us | 124.00 us | 42.00 us | 186.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.78 ms | on_target | 1.04 ms | 1.41 ms | 330.00 us | 218.00 us | 58.00 us | -59.00 us | 670.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.90 ms | on_target | 980.00 us | 1.34 ms | 582.00 us | 99.00 us | 120.00 us | 12.00 us | 418.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.89 ms | on_target | 992.00 us | 1.29 ms | 606.00 us | 108.00 us | 108.00 us | 57.00 us | 394.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.41 ms | mixed | 977.00 us | 1.41 ms | 1.02 ms | -408.00 us | 123.00 us | -63.00 us | -17.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.10 ms | ccl_bound | 981.00 us | 1.38 ms | 742.00 us | -100.00 us | 119.00 us | -25.00 us | 258.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.10 ms | aggregate_under_stage_targets | 985.00 us | 1.28 ms | 840.00 us | -102.00 us | 115.00 us | 73.00 us | 160.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.90 ms | on_target | 981.00 us | 1.33 ms | 588.00 us | 101.00 us | 119.00 us | 20.00 us | 412.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.00 ms | on_target | 984.00 us | 1.39 ms | 623.00 us | 0 ns | 116.00 us | -43.00 us | 377.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.91 ms | on_target | 1.01 ms | 1.37 ms | 536.00 us | 86.00 us | 94.00 us | -21.00 us | 464.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 987.00 us | 1.67 ms | 1.17 ms | -821.00 us | 113.00 us | -317.00 us | -166.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.90 ms | on_target | 1.00 ms | 1.49 ms | 406.00 us | 99.00 us | 97.00 us | -141.00 us | 594.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.21 ms | ccl_bound | 974.00 us | 1.49 ms | 749.00 us | -214.00 us | 126.00 us | -140.00 us | 251.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.07 ms | ccl_bound | 996.00 us | 1.45 ms | 618.00 us | -69.00 us | 104.00 us | -104.00 us | 382.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.89 ms | on_target | 976.00 us | 1.45 ms | 471.00 us | 107.00 us | 124.00 us | -95.00 us | 529.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.92 ms | on_target | 976.00 us | 1.43 ms | 514.00 us | 76.00 us | 124.00 us | -83.00 us | 486.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.09 ms | ccl_bound | 981.00 us | 1.41 ms | 702.00 us | -93.00 us | 119.00 us | -59.00 us | 298.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.41 ms | mixed | 977.00 us | 1.41 ms | 1.02 ms | -408.00 us | 123.00 us | -63.00 us | -17.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.00 ms | on_target | 984.00 us | 1.39 ms | 623.00 us | 0 ns | 116.00 us | -43.00 us | 377.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.78 ms | on_target | 1.04 ms | 1.41 ms | 330.00 us | 218.00 us | 58.00 us | -59.00 us | 670.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.10 ms | ccl_bound | 981.00 us | 1.38 ms | 742.00 us | -100.00 us | 119.00 us | -25.00 us | 258.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.30 ms | mixed | 1.14 ms | 1.37 ms | 789.00 us | -300.00 us | -41.00 us | -20.00 us | 211.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.91 ms | on_target | 1.01 ms | 1.37 ms | 536.00 us | 86.00 us | 94.00 us | -21.00 us | 464.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.95 ms | on_target | 997.00 us | 1.39 ms | 565.00 us | 52.00 us | 103.00 us | -35.00 us | 435.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 979.00 us | 1.34 ms | 927.00 us | -249.00 us | 121.00 us | 8.00 us | 73.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.24 ms | aggregate_under_stage_targets | 976.00 us | 1.34 ms | 922.00 us | -240.00 us | 124.00 us | 8.00 us | 78.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.90 ms | on_target | 980.00 us | 1.34 ms | 582.00 us | 99.00 us | 120.00 us | 12.00 us | 418.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.84 ms | on_target | 985.00 us | 1.34 ms | 514.00 us | 157.00 us | 115.00 us | 8.00 us | 486.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.90 ms | on_target | 981.00 us | 1.33 ms | 588.00 us | 101.00 us | 119.00 us | 20.00 us | 412.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.88 ms | on_target | 976.00 us | 1.30 ms | 603.00 us | 119.00 us | 124.00 us | 49.00 us | 397.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

