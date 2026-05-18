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
| estimated_total | 2.79 ms | 2.76 ms | 3.30 ms | 4.89 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 993.96 us | 1.07 ms | 1.51 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.15 ms | 1.14 ms | 1.41 ms | 1.67 ms |
| run_length_ccl_scan | 1.12 ms | 1.11 ms | 1.36 ms | 1.62 ms |
| run_length_ccl_finalize | 28.45 us | 27.81 us | 38.19 us | 79.76 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 28.45 us | 27.81 us | 38.19 us | 79.76 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 624.44 us | 603.30 us | 1.04 ms | 2.74 ms |
| roi_decode | 10.37 us | 9.48 us | 18.94 us | 29.33 us |
| roi_prefilter_candidate_decode_total | 635.16 us | 611.50 us | 1.05 ms | 2.76 ms |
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
| > 2.50 ms | 163 |
| > 3.00 ms | 35 |
| > 3.50 ms | 3 |
| > 4.00 ms | 1 |
| real max | 4.89 ms |
| diagnostic max without single slowest frame | 3.88 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 5 |
| ccl_bound | 7 |
| roi_bound | 8 |
| mixed | 3 |
| aggregate_under_stage_targets | 12 |
| total | 35 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 5 |
| ccl | 7 |
| roi | 8 |
| mask+ccl | 0 |
| mask+roi | 1 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 12 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 161 | 4.89 ms | 984.00 us | 1.16 ms | 2.74 ms | 17365 | 30.92% | 65.90% | 3.17% | 10 | 39430 | 10 | 39430 | 19153 | 4787 |
| ccl | 38 | 3.82 ms | 982.00 us | 1.67 ms | 1.17 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| roi | 161 | 4.89 ms | 984.00 us | 1.16 ms | 2.74 ms | 17365 | 30.92% | 65.90% | 3.17% | 10 | 39430 | 10 | 39430 | 19153 | 4787 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 161 | 4.89 ms | 1.16 ms | 2.74 ms | 17365 | 5370 | 11444 | 551 | 30.92% | 65.90% | 3.17% | 10 | 39430 | 10 | 39430 | 19153 | 3 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | 1.67 ms | 1.17 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 161 | 4.89 ms | 1.16 ms | 2.74 ms | 17365 | 5370 | 11444 | 551 | 30.92% | 65.90% | 3.17% | 10 | 39430 | 10 | 39430 | 19153 | 3 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 161 | 4.89 ms | 984.00 us | 1.16 ms | 2.74 ms | 10 | 39430 | 10 | 39430 | 19153 | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 3 | 3.88 ms | 1.15 ms | 1.12 ms | 1.61 ms | 13 | 51782 | 13 | 51782 | 16368 | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 199 | 3.21 ms | 980.00 us | 1.03 ms | 1.19 ms | 12 | 38466 | 12 | 38466 | 7176 | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.15 ms | 1.01 ms | 1.05 ms | 1.09 ms | 9 | 35425 | 9 | 35425 | 11934 | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 161
- roi_time: 2.74 ms
- merged_rois: 10
- merged_roi_area: 39430
- largest_roi_area: 19153

| Rank | ROI Area | Share |
| ---: | ---: | ---: |
| 1 | 19153 | 48.57% |
| 2 | 3185 | 8.07% |
| 3 | 2982 | 7.56% |
| 4 | 2640 | 6.69% |
| 5 | 2145 | 5.44% |
| 6 | 2145 | 5.44% |
| 7 | 2065 | 5.23% |
| 8 | 1953 | 4.95% |


## Worst ROI Frame Timing Breakdown

- frame: 161
- roi_time: 2.74 ms
- merged_rois: 10
- merged_roi_area: 39430

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 1.60 ms | 2145 | 814 | 37.94% | 210 | 698 | 0 | 55 | 0 | 58.48% | 5.44% |
| 2 | 448.00 us | 19153 | 4765 | 24.87% | 1075 | 4747 | 2 | 105 | 1 | 16.35% | 48.57% |
| 3 | 88.00 us | 2145 | 483 | 22.51% | 137 | 525 | 2 | 53 | 0 | 3.21% | 5.44% |
| 4 | 84.00 us | 2640 | 710 | 26.89% | 172 | 706 | 2 | 53 | 0 | 3.06% | 6.69% |
| 5 | 75.00 us | 2065 | 616 | 29.83% | 133 | 692 | 0 | 35 | 0 | 2.73% | 5.23% |
| 6 | 67.00 us | 1953 | 454 | 23.24% | 80 | 540 | 0 | 31 | 0 | 2.44% | 4.95% |
| 7 | 61.00 us | 1770 | 652 | 36.83% | 150 | 490 | 4 | 55 | 0 | 2.22% | 4.48% |
| 8 | 52.00 us | 3185 | 1300 | 40.81% | 271 | 916 | 2 | 63 | 1 | 1.89% | 8.07% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 72.45 ms | 81.97% | 367 | 15.93 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 88.37 ms | 65.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 9.92 ms | 63.35% | 72 | 5.74 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 15.66 ms | 116.00 us | 20 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.34 ms | 71.15% | 2 | 950.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.29 ms | 411.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 1.60 ms | 2145 | 814 | 37.94% | 210 | 698 | 0 | 55 | 1.89% | 1.89% |
| 2 | 486.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 2.46% |
| 3 | 423.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.49% | 2.96% |
| 4 | 421.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 3.46% |
| 5 | 392.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 3.92% |
| 6 | 371.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.43% | 4.36% |
| 7 | 345.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 4.76% |
| 8 | 340.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 5.17% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 161 | 4.89 ms | 2.74 ms | 2.02 ms | 73.85% | 14110 | 35.78% | 7 | 10 | 39430 | 3 |
| 2 | 3 | 3.88 ms | 1.61 ms | 1.37 ms | 84.89% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 3 | 38 | 3.82 ms | 1.17 ms | 989.00 us | 84.67% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 199 | 3.21 ms | 1.19 ms | 905.00 us | 75.92% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 5 | 49 | 3.32 ms | 1.04 ms | 867.00 us | 83.60% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 6 | 121 | 3.42 ms | 1.14 ms | 832.00 us | 73.23% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 7 | 27 | 3.44 ms | 1.04 ms | 828.00 us | 79.92% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 8 | 20 | 3.34 ms | 1.11 ms | 824.00 us | 73.90% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 9 | 117 | 3.30 ms | 1.06 ms | 812.00 us | 76.67% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 10 | 116 | 3.16 ms | 932.00 us | 788.00 us | 84.54% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 163 | 3.42 ms | 965.00 us | 785.00 us | 81.34% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 9 | 2.95 ms | 872.00 us | 739.00 us | 84.74% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 161 | 2.02 ms | 7 | 14110 | 7 | 0 | 0 | small |
| 2 | 3 | 1.37 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 3 | 38 | 989.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 199 | 905.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 5 | 49 | 867.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 6 | 121 | 832.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 7 | 27 | 828.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 8 | 20 | 824.00 us | 10 | 26715 | 9 | 1 | 0 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.54 ms | 212.00 us | 82.00 us | 512.00 us |
| 4-7 | 125 | 672 | 1751330 | 54.51 ms | 436.00 us | 81.00 us | 2.02 ms |
| 8-11 | 29 | 259 | 639834 | 19.83 ms | 683.00 us | 76.00 us | 1.37 ms |
| 12+ | 1 | 12 | 26041 | 828.00 us | 828.00 us | 69.00 us | 828.00 us |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2181 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 169 | 3.26 ms | 257.00 us | 997.00 us | 1.34 ms | 915.00 us | 103.00 us | 7.00 us | 85.00 us | 20835 | 12 | 29067 |
| 116 | 3.16 ms | 163.00 us | 999.00 us | 1.23 ms | 932.00 us | 101.00 us | 119.00 us | 68.00 us | 18987 | 6 | 40701 |
| 153 | 3.15 ms | 149.00 us | 983.00 us | 1.23 ms | 935.00 us | 117.00 us | 119.00 us | 65.00 us | 18634 | 11 | 28666 |
| 168 | 3.11 ms | 114.00 us | 993.00 us | 1.31 ms | 810.00 us | 107.00 us | 40.00 us | 190.00 us | 20310 | 10 | 25278 |
| 45 | 3.11 ms | 109.00 us | 994.00 us | 1.27 ms | 843.00 us | 106.00 us | 78.00 us | 157.00 us | 19890 | 11 | 24303 |
| 171 | 3.08 ms | 85.00 us | 1.01 ms | 1.27 ms | 806.00 us | 89.00 us | 83.00 us | 194.00 us | 19474 | 9 | 23900 |
| 155 | 3.06 ms | 56.00 us | 982.00 us | 1.23 ms | 845.00 us | 118.00 us | 122.00 us | 155.00 us | 18632 | 10 | 27279 |
| 167 | 3.03 ms | 32.00 us | 1.01 ms | 1.21 ms | 809.00 us | 86.00 us | 142.00 us | 191.00 us | 18612 | 11 | 23963 |
| 157 | 3.02 ms | 22.00 us | 987.00 us | 1.12 ms | 918.00 us | 113.00 us | 234.00 us | 82.00 us | 16723 | 12 | 34474 |
| 159 | 3.02 ms | 16.00 us | 1.01 ms | 1.15 ms | 849.00 us | 87.00 us | 197.00 us | 151.00 us | 17262 | 12 | 26828 |
| 19 | 3.01 ms | 9.00 us | 1.00 ms | 1.20 ms | 804.00 us | 98.00 us | 148.00 us | 196.00 us | 19270 | 9 | 26825 |
| 70 | 3.00 ms | 4.00 us | 983.00 us | 1.15 ms | 875.00 us | 117.00 us | 205.00 us | 125.00 us | 17116 | 10 | 25338 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 4 | 268.74 | 1887 |
| mask_excess_over_stage_target_us | 0 | 37.00 | 407 |
| ccl_excess_over_stage_target_us | 0 | 23.26 | 315 |
| roi_excess_over_stage_target_us | 0 | 91.60 | 1739 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 10 |
| ccl | 13 |
| roi | 12 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 161 | 4.89 ms | roi_bound | 984.00 us | 1.16 ms | 2.74 ms | -1.89 ms | 116.00 us | 187.00 us | -1.74 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 3 | 3.88 ms | mixed | 1.15 ms | 1.12 ms | 1.61 ms | -877.00 us | -47.00 us | 230.00 us | -609.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 38 | 3.82 ms | mixed | 982.00 us | 1.67 ms | 1.17 ms | -816.00 us | 118.00 us | -315.00 us | -168.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 27 | 3.44 ms | mixed | 993.00 us | 1.41 ms | 1.04 ms | -443.00 us | 107.00 us | -63.00 us | -36.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 163 | 3.42 ms | mask_bound | 1.29 ms | 1.17 ms | 965.00 us | -424.00 us | -191.00 us | 183.00 us | 35.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 121 | 3.42 ms | roi_bound | 989.00 us | 1.29 ms | 1.14 ms | -420.00 us | 111.00 us | 56.00 us | -136.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 3.34 ms | roi_bound | 995.00 us | 1.23 ms | 1.11 ms | -337.00 us | 105.00 us | 125.00 us | -115.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 124 | 3.32 ms | ccl_bound | 1.01 ms | 1.35 ms | 965.00 us | -323.00 us | 94.00 us | -1.00 us | 35.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 49 | 3.32 ms | roi_bound | 985.00 us | 1.30 ms | 1.04 ms | -320.00 us | 115.00 us | 53.00 us | -37.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 42 | 3.30 ms | mask_bound | 1.51 ms | 1.23 ms | 566.00 us | -303.00 us | -407.00 us | 121.00 us | 434.00 us | 4747 | 7 | 7 | 14681 | 0 | 0 | 19010 | 5262 | 13279 | 469 | 18174 | 14301 | 14301 | 0 | 0 | 553 | 515 |
| 117 | 3.30 ms | roi_bound | 1.03 ms | 1.21 ms | 1.06 ms | -300.00 us | 73.00 us | 137.00 us | -59.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 997.00 us | 1.34 ms | 915.00 us | -257.00 us | 103.00 us | 7.00 us | 85.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 0 | 3.24 ms | mask_bound | 1.26 ms | 1.21 ms | 775.00 us | -242.00 us | -157.00 us | 141.00 us | 225.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 28 | 3.23 ms | ccl_bound | 990.00 us | 1.48 ms | 758.00 us | -227.00 us | 110.00 us | -128.00 us | 242.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 160 | 3.22 ms | roi_bound | 1.03 ms | 1.17 ms | 1.02 ms | -224.00 us | 72.00 us | 180.00 us | -25.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 199 | 3.21 ms | roi_bound | 980.00 us | 1.03 ms | 1.19 ms | -206.00 us | 120.00 us | 317.00 us | -192.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 182 | 3.20 ms | mask_bound | 1.44 ms | 1.18 ms | 576.00 us | -196.00 us | -337.00 us | 168.00 us | 424.00 us | 4589 | 8 | 8 | 19496 | 3 | 2 | 18425 | 5137 | 12743 | 545 | 17611 | 13924 | 13924 | 0 | 0 | 636 | 548 |
| 165 | 3.18 ms | mask_bound | 1.26 ms | 1.08 ms | 848.00 us | -183.00 us | -156.00 us | 272.00 us | 152.00 us | 4035 | 11 | 11 | 27423 | 4 | 2 | 15847 | 4556 | 10787 | 504 | 15028 | 11882 | 11882 | 0 | 0 | 591 | 521 |
| 116 | 3.16 ms | aggregate_under_stage_targets | 999.00 us | 1.23 ms | 932.00 us | -163.00 us | 101.00 us | 119.00 us | 68.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 13 | 3.15 ms | roi_bound | 1.01 ms | 1.05 ms | 1.09 ms | -151.00 us | 93.00 us | 297.00 us | -90.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 42 | 3.30 ms | mask_bound | 1.51 ms | 1.23 ms | 566.00 us | -303.00 us | -407.00 us | 121.00 us | 434.00 us | 4747 | 7 | 7 | 14681 | 0 | 0 | 19010 | 5262 | 13279 | 469 | 18174 | 14301 | 14301 | 0 | 0 | 553 | 515 |
| 182 | 3.20 ms | mask_bound | 1.44 ms | 1.18 ms | 576.00 us | -196.00 us | -337.00 us | 168.00 us | 424.00 us | 4589 | 8 | 8 | 19496 | 3 | 2 | 18425 | 5137 | 12743 | 545 | 17611 | 13924 | 13924 | 0 | 0 | 636 | 548 |
| 163 | 3.42 ms | mask_bound | 1.29 ms | 1.17 ms | 965.00 us | -424.00 us | -191.00 us | 183.00 us | 35.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 0 | 3.24 ms | mask_bound | 1.26 ms | 1.21 ms | 775.00 us | -242.00 us | -157.00 us | 141.00 us | 225.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 165 | 3.18 ms | mask_bound | 1.26 ms | 1.08 ms | 848.00 us | -183.00 us | -156.00 us | 272.00 us | 152.00 us | 4035 | 11 | 11 | 27423 | 4 | 2 | 15847 | 4556 | 10787 | 504 | 15028 | 11882 | 11882 | 0 | 0 | 591 | 521 |
| 104 | 2.76 ms | on_target | 1.23 ms | 1.05 ms | 484.00 us | 240.00 us | -129.00 us | 304.00 us | 516.00 us | 3583 | 6 | 6 | 16331 | 3 | 1 | 14762 | 3981 | 10401 | 380 | 13942 | 11217 | 11217 | 0 | 0 | 436 | 398 |
| 3 | 3.88 ms | mixed | 1.15 ms | 1.12 ms | 1.61 ms | -877.00 us | -47.00 us | 230.00 us | -609.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 22 | 2.81 ms | on_target | 1.08 ms | 1.14 ms | 589.00 us | 194.00 us | 20.00 us | 215.00 us | 411.00 us | 3582 | 7 | 7 | 16498 | 0 | 0 | 17497 | 4163 | 12820 | 514 | 16695 | 13967 | 13967 | 0 | 0 | 633 | 581 |
| 6 | 2.59 ms | on_target | 1.07 ms | 1.06 ms | 461.00 us | 408.00 us | 25.00 us | 294.00 us | 539.00 us | 2692 | 5 | 5 | 16160 | 1 | 0 | 16975 | 3163 | 13370 | 442 | 16154 | 14339 | 14339 | 0 | 0 | 527 | 471 |
| 105 | 2.86 ms | on_target | 1.07 ms | 1.07 ms | 715.00 us | 143.00 us | 28.00 us | 281.00 us | 285.00 us | 4147 | 9 | 9 | 23315 | 3 | 1 | 15906 | 4658 | 10790 | 458 | 15081 | 11793 | 11793 | 0 | 0 | 545 | 511 |
| 184 | 2.57 ms | on_target | 1.06 ms | 1.10 ms | 404.00 us | 434.00 us | 42.00 us | 248.00 us | 596.00 us | 4119 | 5 | 5 | 14137 | 2 | 1 | 16974 | 4631 | 11844 | 499 | 16148 | 12923 | 12923 | 0 | 0 | 580 | 512 |
| 122 | 2.77 ms | on_target | 1.05 ms | 1.31 ms | 409.00 us | 228.00 us | 46.00 us | 42.00 us | 591.00 us | 5562 | 6 | 6 | 15110 | 4 | 1 | 19895 | 6059 | 13343 | 493 | 19077 | 14381 | 14381 | 0 | 0 | 545 | 497 |
| 60 | 2.83 ms | on_target | 1.05 ms | 1.22 ms | 561.00 us | 172.00 us | 50.00 us | 134.00 us | 439.00 us | 4761 | 6 | 6 | 15492 | 2 | 0 | 18562 | 5319 | 12719 | 524 | 17750 | 13844 | 13844 | 0 | 0 | 601 | 558 |
| 43 | 2.68 ms | on_target | 1.04 ms | 1.19 ms | 444.00 us | 317.00 us | 56.00 us | 157.00 us | 556.00 us | 4305 | 5 | 5 | 11738 | 1 | 0 | 18528 | 4837 | 13210 | 481 | 17697 | 14269 | 14269 | 0 | 0 | 578 | 532 |
| 180 | 2.72 ms | on_target | 1.04 ms | 1.20 ms | 480.00 us | 277.00 us | 59.00 us | 149.00 us | 520.00 us | 4521 | 7 | 7 | 16894 | 2 | 2 | 18469 | 5159 | 12707 | 603 | 17646 | 14023 | 14023 | 0 | 0 | 713 | 638 |
| 162 | 2.87 ms | on_target | 1.04 ms | 1.13 ms | 693.00 us | 135.00 us | 60.00 us | 219.00 us | 307.00 us | 4501 | 7 | 7 | 21590 | 1 | 0 | 16676 | 5072 | 11080 | 524 | 15866 | 12244 | 12244 | 0 | 0 | 640 | 571 |
| 83 | 2.52 ms | on_target | 1.04 ms | 950.00 us | 525.00 us | 485.00 us | 62.00 us | 400.00 us | 475.00 us | 3556 | 8 | 8 | 17041 | 3 | 2 | 13901 | 3977 | 9527 | 397 | 13100 | 10408 | 10408 | 0 | 0 | 484 | 421 |
| 106 | 2.69 ms | on_target | 1.04 ms | 1.06 ms | 588.00 us | 313.00 us | 62.00 us | 290.00 us | 412.00 us | 3997 | 8 | 8 | 20583 | 4 | 0 | 15893 | 4487 | 10938 | 468 | 15056 | 11943 | 11943 | 0 | 0 | 537 | 490 |
| 41 | 2.67 ms | on_target | 1.03 ms | 1.30 ms | 327.00 us | 334.00 us | 65.00 us | 47.00 us | 673.00 us | 5428 | 5 | 5 | 8385 | 0 | 0 | 20105 | 5976 | 13624 | 505 | 19281 | 14713 | 14713 | 0 | 0 | 584 | 548 |
| 118 | 2.66 ms | on_target | 1.03 ms | 1.30 ms | 316.00 us | 344.00 us | 65.00 us | 47.00 us | 684.00 us | 5604 | 4 | 4 | 10818 | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 982.00 us | 1.67 ms | 1.17 ms | -816.00 us | 118.00 us | -315.00 us | -168.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.89 ms | on_target | 986.00 us | 1.50 ms | 402.00 us | 114.00 us | 114.00 us | -147.00 us | 598.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 990.00 us | 1.48 ms | 758.00 us | -227.00 us | 110.00 us | -128.00 us | 242.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.05 ms | ccl_bound | 986.00 us | 1.45 ms | 611.00 us | -50.00 us | 114.00 us | -103.00 us | 389.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 123 | 3.12 ms | ccl_bound | 1.03 ms | 1.45 ms | 644.00 us | -122.00 us | 70.00 us | -97.00 us | 356.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 29 | 2.89 ms | on_target | 988.00 us | 1.44 ms | 469.00 us | 107.00 us | 112.00 us | -86.00 us | 531.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.95 ms | on_target | 1.00 ms | 1.44 ms | 513.00 us | 46.00 us | 95.00 us | -85.00 us | 487.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 27 | 3.44 ms | mixed | 993.00 us | 1.41 ms | 1.04 ms | -443.00 us | 107.00 us | -63.00 us | -36.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 30 | 3.09 ms | ccl_bound | 990.00 us | 1.41 ms | 689.00 us | -88.00 us | 110.00 us | -57.00 us | 311.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.98 ms | on_target | 1.00 ms | 1.41 ms | 570.00 us | 22.00 us | 100.00 us | -57.00 us | 430.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 32 | 2.72 ms | on_target | 1.00 ms | 1.39 ms | 317.00 us | 283.00 us | 95.00 us | -44.00 us | 683.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 35 | 2.99 ms | on_target | 987.00 us | 1.38 ms | 622.00 us | 8.00 us | 113.00 us | -32.00 us | 378.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.89 ms | on_target | 987.00 us | 1.38 ms | 526.00 us | 107.00 us | 113.00 us | -29.00 us | 474.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 34 | 3.14 ms | ccl_bound | 988.00 us | 1.38 ms | 780.00 us | -144.00 us | 112.00 us | -25.00 us | 220.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 36 | 3.11 ms | ccl_bound | 983.00 us | 1.38 ms | 748.00 us | -107.00 us | 117.00 us | -25.00 us | 252.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 124 | 3.32 ms | ccl_bound | 1.01 ms | 1.35 ms | 965.00 us | -323.00 us | 94.00 us | -1.00 us | 35.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 997.00 us | 1.34 ms | 915.00 us | -257.00 us | 103.00 us | 7.00 us | 85.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 120 | 2.90 ms | on_target | 987.00 us | 1.33 ms | 584.00 us | 98.00 us | 113.00 us | 20.00 us | 416.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 53 | 2.91 ms | on_target | 999.00 us | 1.32 ms | 590.00 us | 89.00 us | 101.00 us | 29.00 us | 410.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 50 | 2.80 ms | on_target | 998.00 us | 1.31 ms | 488.00 us | 203.00 us | 102.00 us | 40.00 us | 512.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 161 | 4.89 ms | roi_bound | 984.00 us | 1.16 ms | 2.74 ms | -1.89 ms | 116.00 us | 187.00 us | -1.74 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 3 | 3.88 ms | mixed | 1.15 ms | 1.12 ms | 1.61 ms | -877.00 us | -47.00 us | 230.00 us | -609.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 199 | 3.21 ms | roi_bound | 980.00 us | 1.03 ms | 1.19 ms | -206.00 us | 120.00 us | 317.00 us | -192.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.82 ms | mixed | 982.00 us | 1.67 ms | 1.17 ms | -816.00 us | 118.00 us | -315.00 us | -168.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 3.42 ms | roi_bound | 989.00 us | 1.29 ms | 1.14 ms | -420.00 us | 111.00 us | 56.00 us | -136.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 3.34 ms | roi_bound | 995.00 us | 1.23 ms | 1.11 ms | -337.00 us | 105.00 us | 125.00 us | -115.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 3.15 ms | roi_bound | 1.01 ms | 1.05 ms | 1.09 ms | -151.00 us | 93.00 us | 297.00 us | -90.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.30 ms | roi_bound | 1.03 ms | 1.21 ms | 1.06 ms | -300.00 us | 73.00 us | 137.00 us | -59.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 3.32 ms | roi_bound | 985.00 us | 1.30 ms | 1.04 ms | -320.00 us | 115.00 us | 53.00 us | -37.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 3.44 ms | mixed | 993.00 us | 1.41 ms | 1.04 ms | -443.00 us | 107.00 us | -63.00 us | -36.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 160 | 3.22 ms | roi_bound | 1.03 ms | 1.17 ms | 1.02 ms | -224.00 us | 72.00 us | 180.00 us | -25.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 124 | 3.32 ms | ccl_bound | 1.01 ms | 1.35 ms | 965.00 us | -323.00 us | 94.00 us | -1.00 us | 35.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 163 | 3.42 ms | mask_bound | 1.29 ms | 1.17 ms | 965.00 us | -424.00 us | -191.00 us | 183.00 us | 35.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 150 | 2.96 ms | on_target | 988.00 us | 1.01 ms | 959.00 us | 45.00 us | 112.00 us | 343.00 us | 41.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 3.15 ms | aggregate_under_stage_targets | 983.00 us | 1.23 ms | 935.00 us | -149.00 us | 117.00 us | 119.00 us | 65.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 3.16 ms | aggregate_under_stage_targets | 999.00 us | 1.23 ms | 932.00 us | -163.00 us | 101.00 us | 119.00 us | 68.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 130 | 2.99 ms | on_target | 996.00 us | 1.07 ms | 923.00 us | 8.00 us | 104.00 us | 278.00 us | 77.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 157 | 3.02 ms | aggregate_under_stage_targets | 987.00 us | 1.12 ms | 918.00 us | -22.00 us | 113.00 us | 234.00 us | 82.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 997.00 us | 1.34 ms | 915.00 us | -257.00 us | 103.00 us | 7.00 us | 85.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 77 | 2.86 ms | on_target | 982.00 us | 984.00 us | 896.00 us | 137.00 us | 118.00 us | 366.00 us | 104.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.42 ms | roi_bound | 989.00 us | 1.29 ms | 1.14 ms | -420.00 us | 111.00 us | 56.00 us | -136.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.88 ms | mixed | 1.15 ms | 1.12 ms | 1.61 ms | -877.00 us | -47.00 us | 230.00 us | -609.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.30 ms | roi_bound | 1.03 ms | 1.21 ms | 1.06 ms | -300.00 us | 73.00 us | 137.00 us | -59.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.32 ms | ccl_bound | 1.01 ms | 1.35 ms | 965.00 us | -323.00 us | 94.00 us | -1.00 us | 35.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.99 ms | on_target | 996.00 us | 1.07 ms | 923.00 us | 8.00 us | 104.00 us | 278.00 us | 77.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.96 ms | on_target | 992.00 us | 1.15 ms | 820.00 us | 40.00 us | 108.00 us | 203.00 us | 180.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.16 ms | aggregate_under_stage_targets | 999.00 us | 1.23 ms | 932.00 us | -163.00 us | 101.00 us | 119.00 us | 68.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 4.89 ms | roi_bound | 984.00 us | 1.16 ms | 2.74 ms | -1.89 ms | 116.00 us | 187.00 us | -1.74 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.81 ms | on_target | 990.00 us | 1.02 ms | 801.00 us | 188.00 us | 110.00 us | 330.00 us | 199.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.21 ms | roi_bound | 980.00 us | 1.03 ms | 1.19 ms | -206.00 us | 120.00 us | 317.00 us | -192.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.22 ms | roi_bound | 1.03 ms | 1.17 ms | 1.02 ms | -224.00 us | 72.00 us | 180.00 us | -25.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.15 ms | roi_bound | 1.01 ms | 1.05 ms | 1.09 ms | -151.00 us | 93.00 us | 297.00 us | -90.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.02 ms | aggregate_under_stage_targets | 987.00 us | 1.12 ms | 918.00 us | -22.00 us | 113.00 us | 234.00 us | 82.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.34 ms | roi_bound | 995.00 us | 1.23 ms | 1.11 ms | -337.00 us | 105.00 us | 125.00 us | -115.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.32 ms | roi_bound | 985.00 us | 1.30 ms | 1.04 ms | -320.00 us | 115.00 us | 53.00 us | -37.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.82 ms | mixed | 982.00 us | 1.67 ms | 1.17 ms | -816.00 us | 118.00 us | -315.00 us | -168.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.91 ms | on_target | 992.00 us | 1.06 ms | 854.00 us | 92.00 us | 108.00 us | 289.00 us | 146.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.96 ms | on_target | 988.00 us | 1.01 ms | 959.00 us | 45.00 us | 112.00 us | 343.00 us | 41.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.76 ms | on_target | 998.00 us | 1.04 ms | 722.00 us | 241.00 us | 102.00 us | 312.00 us | 278.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 997.00 us | 1.34 ms | 915.00 us | -257.00 us | 103.00 us | 7.00 us | 85.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 982.00 us | 1.67 ms | 1.17 ms | -816.00 us | 118.00 us | -315.00 us | -168.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.89 ms | on_target | 986.00 us | 1.50 ms | 402.00 us | 114.00 us | 114.00 us | -147.00 us | 598.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 990.00 us | 1.48 ms | 758.00 us | -227.00 us | 110.00 us | -128.00 us | 242.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.89 ms | on_target | 988.00 us | 1.44 ms | 469.00 us | 107.00 us | 112.00 us | -86.00 us | 531.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.05 ms | ccl_bound | 986.00 us | 1.45 ms | 611.00 us | -50.00 us | 114.00 us | -103.00 us | 389.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.95 ms | on_target | 1.00 ms | 1.44 ms | 513.00 us | 46.00 us | 95.00 us | -85.00 us | 487.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 997.00 us | 1.34 ms | 915.00 us | -257.00 us | 103.00 us | 7.00 us | 85.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.09 ms | ccl_bound | 990.00 us | 1.41 ms | 689.00 us | -88.00 us | 110.00 us | -57.00 us | 311.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.98 ms | on_target | 1.00 ms | 1.41 ms | 570.00 us | 22.00 us | 100.00 us | -57.00 us | 430.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.32 ms | ccl_bound | 1.01 ms | 1.35 ms | 965.00 us | -323.00 us | 94.00 us | -1.00 us | 35.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.11 ms | aggregate_under_stage_targets | 993.00 us | 1.31 ms | 810.00 us | -114.00 us | 107.00 us | 40.00 us | 190.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.72 ms | on_target | 1.00 ms | 1.39 ms | 317.00 us | 283.00 us | 95.00 us | -44.00 us | 683.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 3.12 ms | ccl_bound | 1.03 ms | 1.45 ms | 644.00 us | -122.00 us | 70.00 us | -97.00 us | 356.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.90 ms | on_target | 1.00 ms | 1.29 ms | 603.00 us | 102.00 us | 99.00 us | 57.00 us | 397.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.44 ms | mixed | 993.00 us | 1.41 ms | 1.04 ms | -443.00 us | 107.00 us | -63.00 us | -36.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.11 ms | ccl_bound | 983.00 us | 1.38 ms | 748.00 us | -107.00 us | 117.00 us | -25.00 us | 252.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.08 ms | aggregate_under_stage_targets | 1.01 ms | 1.27 ms | 806.00 us | -85.00 us | 89.00 us | 83.00 us | 194.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.90 ms | on_target | 987.00 us | 1.33 ms | 584.00 us | 98.00 us | 113.00 us | 20.00 us | 416.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 2.99 ms | on_target | 987.00 us | 1.38 ms | 622.00 us | 8.00 us | 113.00 us | -32.00 us | 378.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.89 ms | on_target | 987.00 us | 1.38 ms | 526.00 us | 107.00 us | 113.00 us | -29.00 us | 474.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 982.00 us | 1.67 ms | 1.17 ms | -816.00 us | 118.00 us | -315.00 us | -168.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.89 ms | on_target | 986.00 us | 1.50 ms | 402.00 us | 114.00 us | 114.00 us | -147.00 us | 598.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 990.00 us | 1.48 ms | 758.00 us | -227.00 us | 110.00 us | -128.00 us | 242.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.05 ms | ccl_bound | 986.00 us | 1.45 ms | 611.00 us | -50.00 us | 114.00 us | -103.00 us | 389.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.89 ms | on_target | 988.00 us | 1.44 ms | 469.00 us | 107.00 us | 112.00 us | -86.00 us | 531.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.95 ms | on_target | 1.00 ms | 1.44 ms | 513.00 us | 46.00 us | 95.00 us | -85.00 us | 487.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.09 ms | ccl_bound | 990.00 us | 1.41 ms | 689.00 us | -88.00 us | 110.00 us | -57.00 us | 311.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.44 ms | mixed | 993.00 us | 1.41 ms | 1.04 ms | -443.00 us | 107.00 us | -63.00 us | -36.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 2.99 ms | on_target | 987.00 us | 1.38 ms | 622.00 us | 8.00 us | 113.00 us | -32.00 us | 378.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.72 ms | on_target | 1.00 ms | 1.39 ms | 317.00 us | 283.00 us | 95.00 us | -44.00 us | 683.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.11 ms | ccl_bound | 983.00 us | 1.38 ms | 748.00 us | -107.00 us | 117.00 us | -25.00 us | 252.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.14 ms | ccl_bound | 988.00 us | 1.38 ms | 780.00 us | -144.00 us | 112.00 us | -25.00 us | 220.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.89 ms | on_target | 987.00 us | 1.38 ms | 526.00 us | 107.00 us | 113.00 us | -29.00 us | 474.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.98 ms | on_target | 1.00 ms | 1.41 ms | 570.00 us | 22.00 us | 100.00 us | -57.00 us | 430.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.32 ms | ccl_bound | 1.01 ms | 1.35 ms | 965.00 us | -323.00 us | 94.00 us | -1.00 us | 35.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 997.00 us | 1.34 ms | 915.00 us | -257.00 us | 103.00 us | 7.00 us | 85.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 3.12 ms | ccl_bound | 1.03 ms | 1.45 ms | 644.00 us | -122.00 us | 70.00 us | -97.00 us | 356.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.80 ms | on_target | 998.00 us | 1.31 ms | 488.00 us | 203.00 us | 102.00 us | 40.00 us | 512.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.90 ms | on_target | 987.00 us | 1.33 ms | 584.00 us | 98.00 us | 113.00 us | 20.00 us | 416.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.89 ms | on_target | 989.00 us | 1.31 ms | 590.00 us | 110.00 us | 111.00 us | 40.00 us | 410.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

