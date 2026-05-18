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
| estimated_total | 2.79 ms | 2.76 ms | 3.34 ms | 3.82 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 992.54 us | 1.07 ms | 1.44 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.15 ms | 1.13 ms | 1.40 ms | 1.67 ms |
| run_length_ccl_scan | 1.12 ms | 1.10 ms | 1.37 ms | 1.62 ms |
| run_length_ccl_finalize | 27.87 us | 27.33 us | 38.04 us | 46.09 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 27.87 us | 27.33 us | 38.04 us | 46.09 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 622.68 us | 599.24 us | 1.04 ms | 1.59 ms |
| roi_decode | 10.55 us | 9.70 us | 19.18 us | 45.94 us |
| roi_prefilter_candidate_decode_total | 633.62 us | 603.57 us | 1.06 ms | 1.60 ms |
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
| > 3.00 ms | 40 |
| > 3.50 ms | 4 |
| > 4.00 ms | 0 |
| real max | 3.82 ms |
| diagnostic max without single slowest frame | 3.68 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 7 |
| ccl_bound | 8 |
| roi_bound | 9 |
| mixed | 2 |
| aggregate_under_stage_targets | 14 |
| total | 40 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 7 |
| ccl | 8 |
| roi | 9 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 14 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 38 | 3.82 ms | 990.00 us | 1.67 ms | 1.17 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| ccl | 38 | 3.82 ms | 990.00 us | 1.67 ms | 1.17 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| roi | 3 | 3.68 ms | 1.00 ms | 1.09 ms | 1.59 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | 1.67 ms | 1.17 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | 1.67 ms | 1.17 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.68 ms | 1.09 ms | 1.59 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.68 ms | 1.00 ms | 1.09 ms | 1.59 ms | 13 | 51782 | 13 | 51782 | 16368 | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 13 | 3.62 ms | 1.03 ms | 1.06 ms | 1.53 ms | 9 | 35425 | 9 | 35425 | 11934 | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 161 | 3.66 ms | 988.00 us | 1.15 ms | 1.52 ms | 10 | 39430 | 10 | 39430 | 19153 | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.22 ms | 988.00 us | 1.03 ms | 1.20 ms | 12 | 38466 | 12 | 38466 | 7176 | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 86 | 2.90 ms | 982.00 us | 919.00 us | 1.00 ms | 10 | 21648 | 10 | 21648 | 2739 | 3 | 3141 | 13689 | 26.61% | 70.07% | 3.31% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.59 ms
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
- roi_time: 1.59 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 392.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.70% | 31.60% |
| 2 | 339.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.36% | 25.59% |
| 3 | 113.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.12% | 7.12% |
| 4 | 89.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.60% | 5.47% |
| 5 | 86.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.41% | 5.21% |
| 6 | 64.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.03% | 4.01% |
| 7 | 60.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.78% | 4.05% |
| 8 | 59.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.71% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 71.38 ms | 81.57% | 367 | 16.12 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 87.50 ms | 64.00 us | 28 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.33 ms | 64.15% | 72 | 5.77 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 16.11 ms | 120.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.35 ms | 70.72% | 2 | 972.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.32 ms | 415.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 659.00 us | 11934 | 2990 | 25.05% | 644 | 2846 | 1 | 77 | 0.78% | 0.78% |
| 2 | 485.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 1.36% |
| 3 | 427.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.50% | 1.86% |
| 4 | 423.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 2.37% |
| 5 | 392.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.83% |
| 6 | 386.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.45% | 3.29% |
| 7 | 384.00 us | 2640 | 710 | 26.89% | 172 | 706 | 2 | 53 | 0.45% | 3.75% |
| 8 | 340.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 4.15% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.68 ms | 1.59 ms | 1.36 ms | 85.88% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 13 | 3.62 ms | 1.53 ms | 1.15 ms | 74.90% | 27412 | 77.38% | 7 | 9 | 35425 | 2 |
| 3 | 38 | 3.82 ms | 1.17 ms | 988.00 us | 84.51% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 199 | 3.22 ms | 1.20 ms | 904.00 us | 75.64% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 5 | 49 | 3.40 ms | 1.08 ms | 893.00 us | 82.30% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 6 | 121 | 3.40 ms | 1.13 ms | 828.00 us | 73.46% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 7 | 27 | 3.42 ms | 1.01 ms | 826.00 us | 81.62% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 8 | 20 | 3.34 ms | 1.12 ms | 825.00 us | 73.85% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 9 | 117 | 3.30 ms | 1.06 ms | 813.00 us | 76.69% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 10 | 161 | 3.66 ms | 1.52 ms | 800.00 us | 52.45% | 14110 | 35.78% | 7 | 10 | 39430 | 3 |
| 11 | 116 | 3.18 ms | 935.00 us | 789.00 us | 84.38% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 12 | 150 | 3.00 ms | 984.00 us | 759.00 us | 77.13% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.36 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 13 | 1.15 ms | 7 | 27412 | 6 | 1 | 0 | small |
| 3 | 38 | 988.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 199 | 904.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 5 | 49 | 893.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 6 | 121 | 828.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 7 | 27 | 826.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 8 | 20 | 825.00 us | 10 | 26715 | 9 | 1 | 0 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.61 ms | 213.00 us | 83.00 us | 519.00 us |
| 4-7 | 125 | 672 | 1751330 | 53.77 ms | 430.00 us | 80.00 us | 1.15 ms |
| 8-11 | 29 | 259 | 639834 | 19.86 ms | 684.00 us | 76.00 us | 1.36 ms |
| 12+ | 1 | 12 | 26041 | 826.00 us | 826.00 us | 68.00 us | 826.00 us |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2640 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 3.25 ms | 253.00 us | 986.00 us | 1.34 ms | 924.00 us | 114.00 us | 8.00 us | 76.00 us | 20882 | 8 | 44015 |
| 153 | 3.20 ms | 199.00 us | 1.03 ms | 1.23 ms | 943.00 us | 73.00 us | 122.00 us | 57.00 us | 18634 | 11 | 28666 |
| 116 | 3.18 ms | 181.00 us | 1.02 ms | 1.23 ms | 935.00 us | 84.00 us | 120.00 us | 65.00 us | 18987 | 6 | 40701 |
| 171 | 3.15 ms | 149.00 us | 1.02 ms | 1.30 ms | 824.00 us | 76.00 us | 50.00 us | 176.00 us | 19474 | 9 | 23900 |
| 168 | 3.12 ms | 122.00 us | 984.00 us | 1.32 ms | 822.00 us | 116.00 us | 34.00 us | 178.00 us | 20310 | 10 | 25278 |
| 45 | 3.09 ms | 91.00 us | 985.00 us | 1.25 ms | 849.00 us | 115.00 us | 95.00 us | 151.00 us | 19890 | 11 | 24303 |
| 155 | 3.09 ms | 88.00 us | 1.02 ms | 1.23 ms | 839.00 us | 84.00 us | 118.00 us | 161.00 us | 18632 | 10 | 27279 |
| 130 | 3.09 ms | 87.00 us | 1.06 ms | 1.10 ms | 920.00 us | 36.00 us | 248.00 us | 80.00 us | 15991 | 9 | 43921 |
| 70 | 3.08 ms | 79.00 us | 1.01 ms | 1.18 ms | 891.00 us | 88.00 us | 175.00 us | 109.00 us | 17116 | 10 | 25338 |
| 157 | 3.04 ms | 42.00 us | 989.00 us | 1.13 ms | 925.00 us | 111.00 us | 223.00 us | 75.00 us | 16723 | 12 | 34474 |
| 167 | 3.04 ms | 41.00 us | 1.01 ms | 1.22 ms | 810.00 us | 86.00 us | 134.00 us | 190.00 us | 18612 | 11 | 23963 |
| 173 | 3.02 ms | 18.00 us | 994.00 us | 1.17 ms | 854.00 us | 106.00 us | 180.00 us | 146.00 us | 17435 | 12 | 27959 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 11 | 232.45 | 824 |
| mask_excess_over_stage_target_us | 0 | 36.42 | 338 |
| ccl_excess_over_stage_target_us | 0 | 24.10 | 315 |
| roi_excess_over_stage_target_us | 0 | 61.12 | 587 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 13 |
| ccl | 14 |
| roi | 13 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 990.00 us | 1.67 ms | 1.17 ms | -824.00 us | 110.00 us | -315.00 us | -169.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.68 ms | roi_bound | 1.00 ms | 1.09 ms | 1.59 ms | -684.00 us | 95.00 us | 259.00 us | -587.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.66 ms | roi_bound | 988.00 us | 1.15 ms | 1.52 ms | -662.00 us | 112.00 us | 201.00 us | -525.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 13 | 3.62 ms | roi_bound | 1.03 ms | 1.06 ms | 1.53 ms | -620.00 us | 74.00 us | 287.00 us | -530.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 113 | 3.45 ms | mask_bound | 1.44 ms | 1.27 ms | 733.00 us | -447.00 us | -338.00 us | 75.00 us | 267.00 us | 5440 | 8 | 8 | 23637 | 3 | 1 | 19526 | 5999 | 13027 | 500 | 18698 | 14124 | 14124 | 0 | 0 | 597 | 559 |
| 27 | 3.42 ms | mixed | 989.00 us | 1.41 ms | 1.01 ms | -416.00 us | 111.00 us | -64.00 us | -12.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 3.40 ms | roi_bound | 982.00 us | 1.29 ms | 1.13 ms | -401.00 us | 118.00 us | 59.00 us | -127.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 3.40 ms | roi_bound | 981.00 us | 1.33 ms | 1.08 ms | -399.00 us | 119.00 us | 18.00 us | -85.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 169 | 3.39 ms | ccl_bound | 1.07 ms | 1.37 ms | 953.00 us | -392.00 us | 33.00 us | -21.00 us | 47.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 20 | 3.34 ms | roi_bound | 998.00 us | 1.23 ms | 1.12 ms | -341.00 us | 102.00 us | 124.00 us | -117.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 51 | 3.32 ms | mask_bound | 1.33 ms | 1.34 ms | 655.00 us | -323.00 us | -228.00 us | 11.00 us | 345.00 us | 5086 | 8 | 8 | 18143 | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 117 | 3.30 ms | roi_bound | 1.02 ms | 1.21 ms | 1.06 ms | -297.00 us | 75.00 us | 139.00 us | -60.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 986.00 us | 1.34 ms | 924.00 us | -253.00 us | 114.00 us | 8.00 us | 76.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 28 | 3.25 ms | ccl_bound | 997.00 us | 1.48 ms | 770.00 us | -245.00 us | 103.00 us | -127.00 us | 230.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 0 | 3.24 ms | mask_bound | 1.26 ms | 1.20 ms | 777.00 us | -240.00 us | -161.00 us | 148.00 us | 223.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 92 | 3.22 ms | mask_bound | 1.21 ms | 1.21 ms | 802.00 us | -219.00 us | -108.00 us | 142.00 us | 198.00 us | 5019 | 8 | 8 | 23545 | 2 | 2 | 17707 | 5469 | 11817 | 421 | 16897 | 12728 | 12728 | 0 | 0 | 490 | 450 |
| 199 | 3.22 ms | roi_bound | 988.00 us | 1.03 ms | 1.20 ms | -216.00 us | 112.00 us | 318.00 us | -195.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 153 | 3.20 ms | aggregate_under_stage_targets | 1.03 ms | 1.23 ms | 943.00 us | -199.00 us | 73.00 us | 122.00 us | 57.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 160 | 3.19 ms | roi_bound | 985.00 us | 1.17 ms | 1.04 ms | -189.00 us | 115.00 us | 185.00 us | -38.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 14 | 3.19 ms | mask_bound | 1.28 ms | 1.09 ms | 811.00 us | -185.00 us | -181.00 us | 258.00 us | 189.00 us | 2919 | 9 | 9 | 26186 | 1 | 0 | 16538 | 3396 | 12706 | 436 | 15723 | 13676 | 13676 | 0 | 0 | 534 | 477 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 113 | 3.45 ms | mask_bound | 1.44 ms | 1.27 ms | 733.00 us | -447.00 us | -338.00 us | 75.00 us | 267.00 us | 5440 | 8 | 8 | 23637 | 3 | 1 | 19526 | 5999 | 13027 | 500 | 18698 | 14124 | 14124 | 0 | 0 | 597 | 559 |
| 71 | 3.10 ms | mask_bound | 1.38 ms | 1.08 ms | 639.00 us | -103.00 us | -281.00 us | 269.00 us | 361.00 us | 4170 | 8 | 8 | 18936 | 1 | 0 | 15944 | 4591 | 10960 | 393 | 15120 | 11809 | 11809 | 0 | 0 | 456 | 421 |
| 51 | 3.32 ms | mask_bound | 1.33 ms | 1.34 ms | 655.00 us | -323.00 us | -228.00 us | 11.00 us | 345.00 us | 5086 | 8 | 8 | 18143 | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 14 | 3.19 ms | mask_bound | 1.28 ms | 1.09 ms | 811.00 us | -185.00 us | -181.00 us | 258.00 us | 189.00 us | 2919 | 9 | 9 | 26186 | 1 | 0 | 16538 | 3396 | 12706 | 436 | 15723 | 13676 | 13676 | 0 | 0 | 534 | 477 |
| 0 | 3.24 ms | mask_bound | 1.26 ms | 1.20 ms | 777.00 us | -240.00 us | -161.00 us | 148.00 us | 223.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 191 | 3.15 ms | mask_bound | 1.26 ms | 1.07 ms | 814.00 us | -148.00 us | -160.00 us | 276.00 us | 186.00 us | 3270 | 7 | 7 | 26530 | 2 | 2 | 15570 | 3835 | 11184 | 551 | 14733 | 12383 | 12383 | 0 | 0 | 648 | 565 |
| 92 | 3.22 ms | mask_bound | 1.21 ms | 1.21 ms | 802.00 us | -219.00 us | -108.00 us | 142.00 us | 198.00 us | 5019 | 8 | 8 | 23545 | 2 | 2 | 17707 | 5469 | 11817 | 421 | 16897 | 12728 | 12728 | 0 | 0 | 490 | 450 |
| 151 | 2.93 ms | on_target | 1.13 ms | 992.00 us | 807.00 us | 73.00 us | -26.00 us | 358.00 us | 193.00 us | 3166 | 12 | 12 | 26367 | 4 | 1 | 14787 | 3689 | 10583 | 515 | 13977 | 11698 | 11698 | 0 | 0 | 600 | 523 |
| 192 | 2.48 ms | on_target | 1.07 ms | 1.05 ms | 352.00 us | 525.00 us | 27.00 us | 301.00 us | 648.00 us | 3474 | 5 | 5 | 14664 | 2 | 2 | 16089 | 4005 | 11578 | 506 | 15249 | 12692 | 12692 | 0 | 0 | 608 | 531 |
| 169 | 3.39 ms | ccl_bound | 1.07 ms | 1.37 ms | 953.00 us | -392.00 us | 33.00 us | -21.00 us | 47.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 31 | 3.07 ms | ccl_bound | 1.06 ms | 1.47 ms | 529.00 us | -68.00 us | 36.00 us | -124.00 us | 471.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 130 | 3.09 ms | aggregate_under_stage_targets | 1.06 ms | 1.10 ms | 920.00 us | -87.00 us | 36.00 us | 248.00 us | 80.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 189 | 2.56 ms | on_target | 1.06 ms | 1.06 ms | 443.00 us | 436.00 us | 39.00 us | 292.00 us | 557.00 us | 3553 | 4 | 4 | 17083 | 2 | 2 | 15741 | 4130 | 11068 | 543 | 14932 | 12272 | 12272 | 0 | 0 | 661 | 577 |
| 69 | 2.92 ms | on_target | 1.06 ms | 1.21 ms | 651.00 us | 82.00 us | 41.00 us | 143.00 us | 349.00 us | 4947 | 8 | 8 | 18015 | 2 | 0 | 17774 | 5382 | 11951 | 441 | 16963 | 12884 | 12884 | 0 | 0 | 492 | 435 |
| 152 | 2.84 ms | on_target | 1.06 ms | 1.04 ms | 742.00 us | 159.00 us | 43.00 us | 309.00 us | 258.00 us | 3552 | 8 | 8 | 21858 | 2 | 1 | 15529 | 4067 | 10974 | 488 | 14709 | 12038 | 12038 | 0 | 0 | 576 | 515 |
| 50 | 2.88 ms | on_target | 1.05 ms | 1.32 ms | 503.00 us | 125.00 us | 54.00 us | 25.00 us | 497.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 88 | 2.59 ms | on_target | 1.04 ms | 962.00 us | 586.00 us | 407.00 us | 56.00 us | 388.00 us | 414.00 us | 3313 | 7 | 7 | 18019 | 2 | 1 | 14476 | 3749 | 10331 | 396 | 13683 | 11207 | 11207 | 0 | 0 | 480 | 436 |
| 164 | 3.01 ms | aggregate_under_stage_targets | 1.04 ms | 1.08 ms | 889.00 us | -11.00 us | 58.00 us | 271.00 us | 111.00 us | 4197 | 11 | 11 | 28866 | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |
| 132 | 2.38 ms | on_target | 1.04 ms | 959.00 us | 377.00 us | 622.00 us | 59.00 us | 391.00 us | 623.00 us | 3074 | 5 | 5 | 13836 | 2 | 2 | 13915 | 3556 | 9893 | 466 | 13109 | 10893 | 10893 | 0 | 0 | 534 | 482 |
| 131 | 2.90 ms | on_target | 1.04 ms | 1.04 ms | 822.00 us | 101.00 us | 61.00 us | 313.00 us | 178.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 990.00 us | 1.67 ms | 1.17 ms | -824.00 us | 110.00 us | -315.00 us | -169.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.91 ms | on_target | 988.00 us | 1.49 ms | 423.00 us | 94.00 us | 112.00 us | -143.00 us | 577.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.25 ms | ccl_bound | 997.00 us | 1.48 ms | 770.00 us | -245.00 us | 103.00 us | -127.00 us | 230.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 31 | 3.07 ms | ccl_bound | 1.06 ms | 1.47 ms | 529.00 us | -68.00 us | 36.00 us | -124.00 us | 471.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 37 | 3.07 ms | ccl_bound | 990.00 us | 1.46 ms | 625.00 us | -73.00 us | 110.00 us | -107.00 us | 375.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 32 | 2.88 ms | on_target | 1.02 ms | 1.45 ms | 409.00 us | 122.00 us | 77.00 us | -96.00 us | 591.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 29 | 2.90 ms | on_target | 993.00 us | 1.44 ms | 468.00 us | 98.00 us | 107.00 us | -90.00 us | 532.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 30 | 3.10 ms | ccl_bound | 982.00 us | 1.43 ms | 689.00 us | -105.00 us | 118.00 us | -82.00 us | 311.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.42 ms | mixed | 989.00 us | 1.41 ms | 1.01 ms | -416.00 us | 111.00 us | -64.00 us | -12.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.02 ms | ccl_bound | 1.00 ms | 1.40 ms | 615.00 us | -23.00 us | 95.00 us | -52.00 us | 385.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.94 ms | on_target | 1.01 ms | 1.40 ms | 537.00 us | 55.00 us | 90.00 us | -47.00 us | 463.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.94 ms | on_target | 989.00 us | 1.39 ms | 561.00 us | 63.00 us | 111.00 us | -37.00 us | 439.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 34 | 3.18 ms | ccl_bound | 1.00 ms | 1.39 ms | 788.00 us | -178.00 us | 97.00 us | -36.00 us | 212.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 36 | 3.13 ms | ccl_bound | 1.00 ms | 1.39 ms | 740.00 us | -128.00 us | 99.00 us | -36.00 us | 260.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 169 | 3.39 ms | ccl_bound | 1.07 ms | 1.37 ms | 953.00 us | -392.00 us | 33.00 us | -21.00 us | 47.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 986.00 us | 1.34 ms | 924.00 us | -253.00 us | 114.00 us | 8.00 us | 76.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 51 | 3.32 ms | mask_bound | 1.33 ms | 1.34 ms | 655.00 us | -323.00 us | -228.00 us | 11.00 us | 345.00 us | 5086 | 8 | 8 | 18143 | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 123 | 2.89 ms | on_target | 988.00 us | 1.34 ms | 563.00 us | 112.00 us | 112.00 us | 14.00 us | 437.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 120 | 2.91 ms | on_target | 988.00 us | 1.33 ms | 586.00 us | 90.00 us | 112.00 us | 15.00 us | 414.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 49 | 3.40 ms | roi_bound | 981.00 us | 1.33 ms | 1.08 ms | -399.00 us | 119.00 us | 18.00 us | -85.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.68 ms | roi_bound | 1.00 ms | 1.09 ms | 1.59 ms | -684.00 us | 95.00 us | 259.00 us | -587.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 13 | 3.62 ms | roi_bound | 1.03 ms | 1.06 ms | 1.53 ms | -620.00 us | 74.00 us | 287.00 us | -530.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 161 | 3.66 ms | roi_bound | 988.00 us | 1.15 ms | 1.52 ms | -662.00 us | 112.00 us | 201.00 us | -525.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.22 ms | roi_bound | 988.00 us | 1.03 ms | 1.20 ms | -216.00 us | 112.00 us | 318.00 us | -195.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.82 ms | mixed | 990.00 us | 1.67 ms | 1.17 ms | -824.00 us | 110.00 us | -315.00 us | -169.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 3.40 ms | roi_bound | 982.00 us | 1.29 ms | 1.13 ms | -401.00 us | 118.00 us | 59.00 us | -127.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 3.34 ms | roi_bound | 998.00 us | 1.23 ms | 1.12 ms | -341.00 us | 102.00 us | 124.00 us | -117.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.40 ms | roi_bound | 981.00 us | 1.33 ms | 1.08 ms | -399.00 us | 119.00 us | 18.00 us | -85.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 117 | 3.30 ms | roi_bound | 1.02 ms | 1.21 ms | 1.06 ms | -297.00 us | 75.00 us | 139.00 us | -60.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 3.19 ms | roi_bound | 985.00 us | 1.17 ms | 1.04 ms | -189.00 us | 115.00 us | 185.00 us | -38.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.42 ms | mixed | 989.00 us | 1.41 ms | 1.01 ms | -416.00 us | 111.00 us | -64.00 us | -12.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 86 | 2.90 ms | on_target | 982.00 us | 919.00 us | 1.00 ms | 96.00 us | 118.00 us | 431.00 us | -3.00 us | 3141 | 10 | 10 | 21648 | 3 | 1 | 13689 | 3643 | 9592 | 454 | 12888 | 10598 | 10598 | 0 | 0 | 552 | 502 |
| 150 | 3.00 ms | on_target | 1.00 ms | 1.01 ms | 984.00 us | 3.00 us | 96.00 us | 342.00 us | 16.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 169 | 3.39 ms | ccl_bound | 1.07 ms | 1.37 ms | 953.00 us | -392.00 us | 33.00 us | -21.00 us | 47.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 153 | 3.20 ms | aggregate_under_stage_targets | 1.03 ms | 1.23 ms | 943.00 us | -199.00 us | 73.00 us | 122.00 us | 57.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 3.18 ms | aggregate_under_stage_targets | 1.02 ms | 1.23 ms | 935.00 us | -181.00 us | 84.00 us | 120.00 us | 65.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 989.00 us | 1.13 ms | 925.00 us | -42.00 us | 111.00 us | 223.00 us | 75.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 986.00 us | 1.34 ms | 924.00 us | -253.00 us | 114.00 us | 8.00 us | 76.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 163 | 3.01 ms | aggregate_under_stage_targets | 988.00 us | 1.10 ms | 923.00 us | -11.00 us | 112.00 us | 251.00 us | 77.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 130 | 3.09 ms | aggregate_under_stage_targets | 1.06 ms | 1.10 ms | 920.00 us | -87.00 us | 36.00 us | 248.00 us | 80.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.40 ms | roi_bound | 982.00 us | 1.29 ms | 1.13 ms | -401.00 us | 118.00 us | 59.00 us | -127.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.68 ms | roi_bound | 1.00 ms | 1.09 ms | 1.59 ms | -684.00 us | 95.00 us | 259.00 us | -587.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.30 ms | roi_bound | 1.02 ms | 1.21 ms | 1.06 ms | -297.00 us | 75.00 us | 139.00 us | -60.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 986.00 us | 1.34 ms | 924.00 us | -253.00 us | 114.00 us | 8.00 us | 76.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 3.09 ms | aggregate_under_stage_targets | 1.06 ms | 1.10 ms | 920.00 us | -87.00 us | 36.00 us | 248.00 us | 80.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 3.00 ms | on_target | 982.00 us | 1.19 ms | 825.00 us | 1.00 us | 118.00 us | 160.00 us | 175.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.18 ms | aggregate_under_stage_targets | 1.02 ms | 1.23 ms | 935.00 us | -181.00 us | 84.00 us | 120.00 us | 65.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.66 ms | roi_bound | 988.00 us | 1.15 ms | 1.52 ms | -662.00 us | 112.00 us | 201.00 us | -525.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.90 ms | on_target | 1.04 ms | 1.04 ms | 822.00 us | 101.00 us | 61.00 us | 313.00 us | 178.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.22 ms | roi_bound | 988.00 us | 1.03 ms | 1.20 ms | -216.00 us | 112.00 us | 318.00 us | -195.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.19 ms | roi_bound | 985.00 us | 1.17 ms | 1.04 ms | -189.00 us | 115.00 us | 185.00 us | -38.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.62 ms | roi_bound | 1.03 ms | 1.06 ms | 1.53 ms | -620.00 us | 74.00 us | 287.00 us | -530.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 989.00 us | 1.13 ms | 925.00 us | -42.00 us | 111.00 us | 223.00 us | 75.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.34 ms | roi_bound | 998.00 us | 1.23 ms | 1.12 ms | -341.00 us | 102.00 us | 124.00 us | -117.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.40 ms | roi_bound | 981.00 us | 1.33 ms | 1.08 ms | -399.00 us | 119.00 us | 18.00 us | -85.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.82 ms | mixed | 990.00 us | 1.67 ms | 1.17 ms | -824.00 us | 110.00 us | -315.00 us | -169.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.90 ms | on_target | 981.00 us | 1.04 ms | 881.00 us | 98.00 us | 119.00 us | 311.00 us | 119.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 3.00 ms | on_target | 1.00 ms | 1.01 ms | 984.00 us | 3.00 us | 96.00 us | 342.00 us | 16.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.75 ms | on_target | 986.00 us | 1.03 ms | 724.00 us | 254.00 us | 114.00 us | 315.00 us | 276.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.39 ms | ccl_bound | 1.07 ms | 1.37 ms | 953.00 us | -392.00 us | 33.00 us | -21.00 us | 47.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 990.00 us | 1.67 ms | 1.17 ms | -824.00 us | 110.00 us | -315.00 us | -169.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.91 ms | on_target | 988.00 us | 1.49 ms | 423.00 us | 94.00 us | 112.00 us | -143.00 us | 577.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.25 ms | ccl_bound | 997.00 us | 1.48 ms | 770.00 us | -245.00 us | 103.00 us | -127.00 us | 230.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.90 ms | on_target | 993.00 us | 1.44 ms | 468.00 us | 98.00 us | 107.00 us | -90.00 us | 532.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.07 ms | ccl_bound | 990.00 us | 1.46 ms | 625.00 us | -73.00 us | 110.00 us | -107.00 us | 375.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 3.07 ms | ccl_bound | 1.06 ms | 1.47 ms | 529.00 us | -68.00 us | 36.00 us | -124.00 us | 471.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.39 ms | ccl_bound | 1.07 ms | 1.37 ms | 953.00 us | -392.00 us | 33.00 us | -21.00 us | 47.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.10 ms | ccl_bound | 982.00 us | 1.43 ms | 689.00 us | -105.00 us | 118.00 us | -82.00 us | 311.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.94 ms | on_target | 989.00 us | 1.39 ms | 561.00 us | 63.00 us | 111.00 us | -37.00 us | 439.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 986.00 us | 1.34 ms | 924.00 us | -253.00 us | 114.00 us | 8.00 us | 76.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.12 ms | aggregate_under_stage_targets | 984.00 us | 1.32 ms | 822.00 us | -122.00 us | 116.00 us | 34.00 us | 178.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.88 ms | on_target | 1.02 ms | 1.45 ms | 409.00 us | 122.00 us | 77.00 us | -96.00 us | 591.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.89 ms | on_target | 988.00 us | 1.34 ms | 563.00 us | 112.00 us | 112.00 us | 14.00 us | 437.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.98 ms | on_target | 1.03 ms | 1.32 ms | 621.00 us | 25.00 us | 69.00 us | 27.00 us | 379.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.42 ms | mixed | 989.00 us | 1.41 ms | 1.01 ms | -416.00 us | 111.00 us | -64.00 us | -12.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.13 ms | ccl_bound | 1.00 ms | 1.39 ms | 740.00 us | -128.00 us | 99.00 us | -36.00 us | 260.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.15 ms | aggregate_under_stage_targets | 1.02 ms | 1.30 ms | 824.00 us | -149.00 us | 76.00 us | 50.00 us | 176.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.91 ms | on_target | 988.00 us | 1.33 ms | 586.00 us | 90.00 us | 112.00 us | 15.00 us | 414.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.02 ms | ccl_bound | 1.00 ms | 1.40 ms | 615.00 us | -23.00 us | 95.00 us | -52.00 us | 385.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.94 ms | on_target | 1.01 ms | 1.40 ms | 537.00 us | 55.00 us | 90.00 us | -47.00 us | 463.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 990.00 us | 1.67 ms | 1.17 ms | -824.00 us | 110.00 us | -315.00 us | -169.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.91 ms | on_target | 988.00 us | 1.49 ms | 423.00 us | 94.00 us | 112.00 us | -143.00 us | 577.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.25 ms | ccl_bound | 997.00 us | 1.48 ms | 770.00 us | -245.00 us | 103.00 us | -127.00 us | 230.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.07 ms | ccl_bound | 990.00 us | 1.46 ms | 625.00 us | -73.00 us | 110.00 us | -107.00 us | 375.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.90 ms | on_target | 993.00 us | 1.44 ms | 468.00 us | 98.00 us | 107.00 us | -90.00 us | 532.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 3.07 ms | ccl_bound | 1.06 ms | 1.47 ms | 529.00 us | -68.00 us | 36.00 us | -124.00 us | 471.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.10 ms | ccl_bound | 982.00 us | 1.43 ms | 689.00 us | -105.00 us | 118.00 us | -82.00 us | 311.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.42 ms | mixed | 989.00 us | 1.41 ms | 1.01 ms | -416.00 us | 111.00 us | -64.00 us | -12.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.02 ms | ccl_bound | 1.00 ms | 1.40 ms | 615.00 us | -23.00 us | 95.00 us | -52.00 us | 385.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.88 ms | on_target | 1.02 ms | 1.45 ms | 409.00 us | 122.00 us | 77.00 us | -96.00 us | 591.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.13 ms | ccl_bound | 1.00 ms | 1.39 ms | 740.00 us | -128.00 us | 99.00 us | -36.00 us | 260.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.18 ms | ccl_bound | 1.00 ms | 1.39 ms | 788.00 us | -178.00 us | 97.00 us | -36.00 us | 212.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.94 ms | on_target | 1.01 ms | 1.40 ms | 537.00 us | 55.00 us | 90.00 us | -47.00 us | 463.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.94 ms | on_target | 989.00 us | 1.39 ms | 561.00 us | 63.00 us | 111.00 us | -37.00 us | 439.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 986.00 us | 1.34 ms | 924.00 us | -253.00 us | 114.00 us | 8.00 us | 76.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.39 ms | ccl_bound | 1.07 ms | 1.37 ms | 953.00 us | -392.00 us | 33.00 us | -21.00 us | 47.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.89 ms | on_target | 988.00 us | 1.34 ms | 563.00 us | 112.00 us | 112.00 us | 14.00 us | 437.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.88 ms | on_target | 1.05 ms | 1.32 ms | 503.00 us | 125.00 us | 54.00 us | 25.00 us | 497.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.91 ms | on_target | 988.00 us | 1.33 ms | 586.00 us | 90.00 us | 112.00 us | 15.00 us | 414.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.94 ms | on_target | 1.01 ms | 1.32 ms | 608.00 us | 59.00 us | 92.00 us | 27.00 us | 392.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

