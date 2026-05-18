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
| estimated_total | 2.77 ms | 2.75 ms | 3.25 ms | 3.90 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 998.04 us | 983.30 us | 1.08 ms | 1.41 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.14 ms | 1.12 ms | 1.38 ms | 1.66 ms |
| run_length_ccl_scan | 1.11 ms | 1.09 ms | 1.34 ms | 1.62 ms |
| run_length_ccl_finalize | 26.51 us | 25.98 us | 35.44 us | 75.37 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.51 us | 25.98 us | 35.44 us | 75.37 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 629.70 us | 612.32 us | 1.05 ms | 1.61 ms |
| roi_decode | 10.64 us | 9.74 us | 19.91 us | 47.45 us |
| roi_prefilter_candidate_decode_total | 640.83 us | 623.55 us | 1.06 ms | 1.62 ms |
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
| > 2.50 ms | 158 |
| > 3.00 ms | 34 |
| > 3.50 ms | 3 |
| > 4.00 ms | 0 |
| real max | 3.90 ms |
| diagnostic max without single slowest frame | 3.82 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 3 |
| ccl_bound | 4 |
| roi_bound | 10 |
| mixed | 2 |
| aggregate_under_stage_targets | 15 |
| total | 34 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 3 |
| ccl | 4 |
| roi | 10 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 1 |
| mask+ccl+roi | 1 |
| aggregate_under_stage_targets | 15 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 27 | 3.90 ms | 1.41 ms | 1.44 ms | 1.05 ms | 22255 | 29.43% | 68.13% | 2.43% | 14 | 28606 | 14 | 28606 | 3306 | 5958 |
| ccl | 38 | 3.82 ms | 979.00 us | 1.66 ms | 1.18 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| roi | 3 | 3.72 ms | 1.02 ms | 1.08 ms | 1.61 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 27 | 3.90 ms | 1.44 ms | 1.05 ms | 22255 | 6550 | 15164 | 541 | 29.43% | 68.13% | 2.43% | 14 | 28606 | 14 | 28606 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | 1.66 ms | 1.18 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.72 ms | 1.08 ms | 1.61 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.72 ms | 1.02 ms | 1.08 ms | 1.61 ms | 13 | 51782 | 13 | 51782 | 16368 | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.35 ms | 979.00 us | 1.14 ms | 1.23 ms | 10 | 39430 | 10 | 39430 | 19153 | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.20 ms | 967.00 us | 1.02 ms | 1.21 ms | 12 | 38466 | 12 | 38466 | 7176 | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.15 ms | 985.00 us | 1.05 ms | 1.11 ms | 9 | 35425 | 9 | 35425 | 11934 | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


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
| 1 | 392.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.31% | 31.60% |
| 2 | 342.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.21% | 25.59% |
| 3 | 114.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.07% | 7.12% |
| 4 | 89.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.52% | 5.47% |
| 5 | 86.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.33% | 5.21% |
| 6 | 65.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.03% | 4.01% |
| 7 | 61.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.78% | 4.05% |
| 8 | 59.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.66% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 72.14 ms | 81.66% | 367 | 16.20 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 88.34 ms | 65.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.10 ms | 63.35% | 72 | 5.84 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 15.94 ms | 118.00 us | 20 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.34 ms | 71.12% | 2 | 951.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.29 ms | 411.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 488.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 428.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 1.08% |
| 3 | 416.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 1.57% |
| 4 | 392.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.03% |
| 5 | 366.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.43% | 2.47% |
| 6 | 359.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.89% |
| 7 | 342.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 3.29% |
| 8 | 316.00 us | 13260 | 3393 | 25.58% | 757 | 3263 | 0 | 85 | 0.37% | 3.67% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.72 ms | 1.61 ms | 1.37 ms | 85.04% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 3.82 ms | 1.18 ms | 996.00 us | 84.40% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 3.20 ms | 1.21 ms | 923.00 us | 76.59% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 3.35 ms | 1.06 ms | 882.00 us | 83.05% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 7 | 3.15 ms | 1.04 ms | 862.00 us | 82.96% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |
| 6 | 27 | 3.90 ms | 1.05 ms | 846.00 us | 80.49% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 20 | 3.33 ms | 1.13 ms | 834.00 us | 73.67% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 8 | 121 | 3.39 ms | 1.13 ms | 822.00 us | 72.93% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 117 | 3.25 ms | 1.07 ms | 821.00 us | 76.51% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 10 | 116 | 3.16 ms | 947.00 us | 797.00 us | 84.16% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 163 | 3.00 ms | 935.00 us | 765.00 us | 81.81% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 150 | 3.00 ms | 981.00 us | 751.00 us | 76.55% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.37 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 996.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 923.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 882.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 7 | 862.00 us | 10 | 30125 | 9 | 1 | 0 | small |
| 6 | 27 | 846.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 20 | 834.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 8 | 121 | 822.00 us | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.79 ms | 217.00 us | 85.00 us | 510.00 us |
| 4-7 | 125 | 672 | 1751330 | 53.74 ms | 429.00 us | 79.00 us | 822.00 us |
| 8-11 | 29 | 259 | 639834 | 20.21 ms | 696.00 us | 78.00 us | 1.37 ms |
| 12+ | 1 | 12 | 26041 | 846.00 us | 846.00 us | 70.00 us | 846.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 40.15 us | 36.00 us | 69.00 us | 245.00 us | 42.48 ms |
| background_clear | 1 ns | 0 ns | 0 ns | 1.00 us | 2.00 us |
| background_scan | 39.81 us | 36.00 us | 69.00 us | 244.00 us | 42.12 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 33.23 us | 30.00 us | 54.00 us | 229.00 us | 35.15 ms |
| quad_filter | 2.92 us | 3.00 us | 5.00 us | 16.00 us | 3.10 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2886 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 45 | 3.34 ms | 337.00 us | 1.06 ms | 1.30 ms | 978.00 us | 43.00 us | 49.00 us | 22.00 us | 19890 | 11 | 24303 |
| 124 | 3.25 ms | 249.00 us | 971.00 us | 1.34 ms | 939.00 us | 129.00 us | 12.00 us | 61.00 us | 20882 | 8 | 44015 |
| 169 | 3.25 ms | 245.00 us | 978.00 us | 1.33 ms | 936.00 us | 122.00 us | 19.00 us | 64.00 us | 20835 | 12 | 29067 |
| 116 | 3.16 ms | 156.00 us | 978.00 us | 1.23 ms | 947.00 us | 122.00 us | 121.00 us | 53.00 us | 18987 | 6 | 40701 |
| 153 | 3.14 ms | 143.00 us | 975.00 us | 1.21 ms | 962.00 us | 125.00 us | 145.00 us | 38.00 us | 18634 | 11 | 28666 |
| 168 | 3.13 ms | 131.00 us | 988.00 us | 1.31 ms | 833.00 us | 112.00 us | 41.00 us | 167.00 us | 20310 | 10 | 25278 |
| 34 | 3.12 ms | 120.00 us | 975.00 us | 1.35 ms | 797.00 us | 125.00 us | 3.00 us | 203.00 us | 21715 | 8 | 22403 |
| 164 | 3.10 ms | 98.00 us | 1.07 ms | 1.09 ms | 930.00 us | 25.00 us | 258.00 us | 70.00 us | 16042 | 11 | 28866 |
| 126 | 3.08 ms | 83.00 us | 1.01 ms | 1.17 ms | 904.00 us | 87.00 us | 185.00 us | 96.00 us | 17284 | 7 | 42000 |
| 171 | 3.07 ms | 71.00 us | 989.00 us | 1.26 ms | 824.00 us | 111.00 us | 93.00 us | 176.00 us | 19474 | 9 | 23900 |
| 167 | 3.05 ms | 46.00 us | 1.01 ms | 1.21 ms | 835.00 us | 94.00 us | 145.00 us | 165.00 us | 18612 | 11 | 23963 |
| 70 | 3.03 ms | 34.00 us | 995.00 us | 1.13 ms | 913.00 us | 105.00 us | 224.00 us | 87.00 us | 17116 | 10 | 25338 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 13 | 216.97 | 902 |
| mask_excess_over_stage_target_us | 0 | 24.65 | 314 |
| ccl_excess_over_stage_target_us | 0 | 21.53 | 312 |
| roi_excess_over_stage_target_us | 0 | 54.62 | 612 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 9 |
| ccl | 10 |
| roi | 15 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 27 | 3.90 ms | mixed | 1.41 ms | 1.44 ms | 1.05 ms | -902.00 us | -314.00 us | -85.00 us | -51.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 38 | 3.82 ms | mixed | 979.00 us | 1.66 ms | 1.18 ms | -822.00 us | 121.00 us | -312.00 us | -180.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.72 ms | roi_bound | 1.02 ms | 1.08 ms | 1.61 ms | -719.00 us | 77.00 us | 267.00 us | -612.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 121 | 3.39 ms | roi_bound | 981.00 us | 1.28 ms | 1.13 ms | -386.00 us | 119.00 us | 73.00 us | -127.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 3.35 ms | roi_bound | 984.00 us | 1.30 ms | 1.06 ms | -349.00 us | 116.00 us | 47.00 us | -62.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 161 | 3.35 ms | roi_bound | 979.00 us | 1.14 ms | 1.23 ms | -345.00 us | 121.00 us | 214.00 us | -229.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 45 | 3.34 ms | aggregate_under_stage_targets | 1.06 ms | 1.30 ms | 978.00 us | -337.00 us | 43.00 us | 49.00 us | 22.00 us | 4728 | 11 | 11 | 24303 | 3 | 1 | 19890 | 5250 | 14131 | 509 | 19074 | 15215 | 15215 | 0 | 0 | 575 | 522 |
| 20 | 3.33 ms | roi_bound | 980.00 us | 1.22 ms | 1.13 ms | -329.00 us | 120.00 us | 134.00 us | -132.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 28 | 3.27 ms | ccl_bound | 988.00 us | 1.51 ms | 779.00 us | -274.00 us | 112.00 us | -156.00 us | 221.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 117 | 3.25 ms | roi_bound | 971.00 us | 1.21 ms | 1.07 ms | -254.00 us | 129.00 us | 141.00 us | -73.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 971.00 us | 1.34 ms | 939.00 us | -249.00 us | 129.00 us | 12.00 us | 61.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 978.00 us | 1.33 ms | 936.00 us | -245.00 us | 122.00 us | 19.00 us | 64.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 0 | 3.23 ms | mask_bound | 1.24 ms | 1.20 ms | 788.00 us | -228.00 us | -139.00 us | 150.00 us | 212.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 199 | 3.20 ms | roi_bound | 967.00 us | 1.02 ms | 1.21 ms | -196.00 us | 133.00 us | 327.00 us | -205.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.17 ms | roi_bound | 972.00 us | 1.17 ms | 1.04 ms | -175.00 us | 128.00 us | 185.00 us | -38.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 116 | 3.16 ms | aggregate_under_stage_targets | 978.00 us | 1.23 ms | 947.00 us | -156.00 us | 122.00 us | 121.00 us | 53.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 13 | 3.15 ms | roi_bound | 985.00 us | 1.05 ms | 1.11 ms | -150.00 us | 115.00 us | 295.00 us | -109.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 7 | 3.15 ms | roi_bound | 1.01 ms | 1.10 ms | 1.04 ms | -147.00 us | 89.00 us | 254.00 us | -39.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 153 | 3.14 ms | aggregate_under_stage_targets | 975.00 us | 1.21 ms | 962.00 us | -143.00 us | 125.00 us | 145.00 us | 38.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 168 | 3.13 ms | aggregate_under_stage_targets | 988.00 us | 1.31 ms | 833.00 us | -131.00 us | 112.00 us | 41.00 us | 167.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 27 | 3.90 ms | mixed | 1.41 ms | 1.44 ms | 1.05 ms | -902.00 us | -314.00 us | -85.00 us | -51.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 86 | 3.02 ms | mask_bound | 1.35 ms | 967.00 us | 706.00 us | -19.00 us | -246.00 us | 383.00 us | 294.00 us | 3141 | 10 | 10 | 21648 | 3 | 1 | 13689 | 3643 | 9592 | 454 | 12888 | 10598 | 10598 | 0 | 0 | 552 | 502 |
| 0 | 3.23 ms | mask_bound | 1.24 ms | 1.20 ms | 788.00 us | -228.00 us | -139.00 us | 150.00 us | 212.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 186 | 3.01 ms | mask_bound | 1.24 ms | 1.11 ms | 660.00 us | -13.00 us | -139.00 us | 237.00 us | 340.00 us | 3836 | 7 | 7 | 25638 | 4 | 1 | 16435 | 4382 | 11520 | 533 | 15635 | 12677 | 12677 | 0 | 0 | 624 | 546 |
| 148 | 2.66 ms | on_target | 1.15 ms | 1.00 ms | 515.00 us | 338.00 us | -45.00 us | 349.00 us | 485.00 us | 3412 | 7 | 7 | 16471 | 2 | 2 | 14768 | 4000 | 10222 | 546 | 13952 | 11421 | 11421 | 0 | 0 | 653 | 588 |
| 165 | 3.03 ms | aggregate_under_stage_targets | 1.10 ms | 1.06 ms | 868.00 us | -33.00 us | 1.00 us | 286.00 us | 132.00 us | 4035 | 11 | 11 | 27423 | 4 | 2 | 15847 | 4556 | 10787 | 504 | 15028 | 11882 | 11882 | 0 | 0 | 591 | 521 |
| 44 | 2.96 ms | on_target | 1.08 ms | 1.19 ms | 690.00 us | 36.00 us | 18.00 us | 160.00 us | 310.00 us | 4328 | 7 | 7 | 18036 | 0 | 0 | 18720 | 4818 | 13443 | 459 | 17903 | 14431 | 14431 | 0 | 0 | 529 | 490 |
| 64 | 2.48 ms | on_target | 1.08 ms | 1.11 ms | 286.00 us | 517.00 us | 20.00 us | 235.00 us | 714.00 us | 4211 | 4 | 4 | 7817 | 1 | 1 | 16941 | 4684 | 11801 | 456 | 16109 | 12772 | 12772 | 0 | 0 | 515 | 473 |
| 125 | 2.77 ms | on_target | 1.08 ms | 1.20 ms | 489.00 us | 226.00 us | 20.00 us | 146.00 us | 511.00 us | 4891 | 7 | 7 | 16518 | 4 | 0 | 18036 | 5437 | 12060 | 539 | 17196 | 13207 | 13207 | 0 | 0 | 608 | 546 |
| 164 | 3.10 ms | aggregate_under_stage_targets | 1.07 ms | 1.09 ms | 930.00 us | -98.00 us | 25.00 us | 258.00 us | 70.00 us | 4197 | 11 | 11 | 28866 | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |
| 25 | 2.87 ms | on_target | 1.07 ms | 1.20 ms | 603.00 us | 134.00 us | 34.00 us | 153.00 us | 397.00 us | 4115 | 7 | 7 | 16315 | 2 | 0 | 18833 | 4692 | 13629 | 512 | 18007 | 14770 | 14770 | 0 | 0 | 629 | 577 |
| 48 | 2.97 ms | on_target | 1.06 ms | 1.29 ms | 624.00 us | 28.00 us | 39.00 us | 64.00 us | 376.00 us | 5097 | 8 | 8 | 18476 | 2 | 1 | 20139 | 5620 | 14033 | 486 | 19331 | 15093 | 15093 | 0 | 0 | 574 | 523 |
| 84 | 2.42 ms | on_target | 1.06 ms | 943.00 us | 416.00 us | 580.00 us | 40.00 us | 407.00 us | 584.00 us | 3447 | 6 | 6 | 12975 | 2 | 2 | 13697 | 3891 | 9384 | 422 | 12895 | 10305 | 10305 | 0 | 0 | 499 | 444 |
| 45 | 3.34 ms | aggregate_under_stage_targets | 1.06 ms | 1.30 ms | 978.00 us | -337.00 us | 43.00 us | 49.00 us | 22.00 us | 4728 | 11 | 11 | 24303 | 3 | 1 | 19890 | 5250 | 14131 | 509 | 19074 | 15215 | 15215 | 0 | 0 | 575 | 522 |
| 65 | 2.71 ms | on_target | 1.05 ms | 1.21 ms | 462.00 us | 286.00 us | 53.00 us | 145.00 us | 538.00 us | 4632 | 6 | 6 | 10841 | 3 | 0 | 17702 | 5091 | 12146 | 465 | 16891 | 13121 | 13121 | 0 | 0 | 510 | 459 |
| 66 | 2.64 ms | on_target | 1.04 ms | 1.20 ms | 394.00 us | 363.00 us | 55.00 us | 153.00 us | 606.00 us | 5093 | 6 | 6 | 11299 | 2 | 0 | 18283 | 5530 | 12323 | 430 | 17466 | 13238 | 13238 | 0 | 0 | 485 | 437 |
| 146 | 2.75 ms | on_target | 1.04 ms | 1.09 ms | 616.00 us | 251.00 us | 55.00 us | 263.00 us | 384.00 us | 4112 | 8 | 8 | 23667 | 3 | 2 | 15917 | 4678 | 10679 | 560 | 15100 | 11887 | 11887 | 0 | 0 | 648 | 566 |
| 46 | 2.88 ms | on_target | 1.03 ms | 1.25 ms | 596.00 us | 115.00 us | 65.00 us | 97.00 us | 404.00 us | 4640 | 7 | 7 | 16349 | 2 | 0 | 19906 | 5183 | 14196 | 527 | 19106 | 15316 | 15316 | 0 | 0 | 593 | 543 |
| 63 | 2.67 ms | on_target | 1.03 ms | 1.16 ms | 478.00 us | 327.00 us | 65.00 us | 191.00 us | 522.00 us | 4479 | 6 | 6 | 13541 | 2 | 1 | 17805 | 5007 | 12316 | 482 | 16993 | 13368 | 13368 | 0 | 0 | 570 | 528 |
| 12 | 2.72 ms | on_target | 1.03 ms | 1.05 ms | 641.00 us | 279.00 us | 70.00 us | 301.00 us | 359.00 us | 2932 | 7 | 7 | 19821 | 2 | 1 | 17044 | 3429 | 13182 | 433 | 16206 | 14158 | 14158 | 0 | 0 | 543 | 497 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 979.00 us | 1.66 ms | 1.18 ms | -822.00 us | 121.00 us | -312.00 us | -180.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 28 | 3.27 ms | ccl_bound | 988.00 us | 1.51 ms | 779.00 us | -274.00 us | 112.00 us | -156.00 us | 221.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 39 | 2.90 ms | on_target | 980.00 us | 1.50 ms | 416.00 us | 101.00 us | 120.00 us | -152.00 us | 584.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 37 | 3.06 ms | ccl_bound | 979.00 us | 1.46 ms | 628.00 us | -63.00 us | 121.00 us | -105.00 us | 372.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.93 ms | on_target | 997.00 us | 1.45 ms | 483.00 us | 74.00 us | 103.00 us | -95.00 us | 517.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 27 | 3.90 ms | mixed | 1.41 ms | 1.44 ms | 1.05 ms | -902.00 us | -314.00 us | -85.00 us | -51.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 31 | 2.94 ms | on_target | 981.00 us | 1.43 ms | 526.00 us | 59.00 us | 119.00 us | -83.00 us | 474.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.10 ms | ccl_bound | 978.00 us | 1.41 ms | 705.00 us | -95.00 us | 122.00 us | -61.00 us | 295.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.93 ms | on_target | 970.00 us | 1.38 ms | 573.00 us | 74.00 us | 130.00 us | -32.00 us | 427.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 32 | 2.70 ms | on_target | 976.00 us | 1.38 ms | 339.00 us | 304.00 us | 124.00 us | -30.00 us | 661.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 35 | 2.99 ms | on_target | 988.00 us | 1.37 ms | 624.00 us | 14.00 us | 112.00 us | -23.00 us | 376.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 36 | 3.12 ms | ccl_bound | 996.00 us | 1.36 ms | 758.00 us | -118.00 us | 104.00 us | -13.00 us | 242.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 33 | 2.87 ms | on_target | 979.00 us | 1.35 ms | 535.00 us | 135.00 us | 121.00 us | 0 ns | 465.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 34 | 3.12 ms | aggregate_under_stage_targets | 975.00 us | 1.35 ms | 797.00 us | -120.00 us | 125.00 us | 3.00 us | 203.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 971.00 us | 1.34 ms | 939.00 us | -249.00 us | 129.00 us | 12.00 us | 61.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 978.00 us | 1.33 ms | 936.00 us | -245.00 us | 122.00 us | 19.00 us | 64.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.88 ms | on_target | 989.00 us | 1.32 ms | 573.00 us | 116.00 us | 111.00 us | 30.00 us | 427.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 168 | 3.13 ms | aggregate_under_stage_targets | 988.00 us | 1.31 ms | 833.00 us | -131.00 us | 112.00 us | 41.00 us | 167.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 50 | 2.79 ms | on_target | 980.00 us | 1.31 ms | 503.00 us | 208.00 us | 120.00 us | 42.00 us | 497.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.87 ms | on_target | 971.00 us | 1.31 ms | 592.00 us | 129.00 us | 129.00 us | 43.00 us | 408.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.72 ms | roi_bound | 1.02 ms | 1.08 ms | 1.61 ms | -719.00 us | 77.00 us | 267.00 us | -612.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.35 ms | roi_bound | 979.00 us | 1.14 ms | 1.23 ms | -345.00 us | 121.00 us | 214.00 us | -229.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.20 ms | roi_bound | 967.00 us | 1.02 ms | 1.21 ms | -196.00 us | 133.00 us | 327.00 us | -205.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.82 ms | mixed | 979.00 us | 1.66 ms | 1.18 ms | -822.00 us | 121.00 us | -312.00 us | -180.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 3.33 ms | roi_bound | 980.00 us | 1.22 ms | 1.13 ms | -329.00 us | 120.00 us | 134.00 us | -132.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 3.39 ms | roi_bound | 981.00 us | 1.28 ms | 1.13 ms | -386.00 us | 119.00 us | 73.00 us | -127.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 3.15 ms | roi_bound | 985.00 us | 1.05 ms | 1.11 ms | -150.00 us | 115.00 us | 295.00 us | -109.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.25 ms | roi_bound | 971.00 us | 1.21 ms | 1.07 ms | -254.00 us | 129.00 us | 141.00 us | -73.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 3.35 ms | roi_bound | 984.00 us | 1.30 ms | 1.06 ms | -349.00 us | 116.00 us | 47.00 us | -62.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 3.90 ms | mixed | 1.41 ms | 1.44 ms | 1.05 ms | -902.00 us | -314.00 us | -85.00 us | -51.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 7 | 3.15 ms | roi_bound | 1.01 ms | 1.10 ms | 1.04 ms | -147.00 us | 89.00 us | 254.00 us | -39.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 160 | 3.17 ms | roi_bound | 972.00 us | 1.17 ms | 1.04 ms | -175.00 us | 128.00 us | 185.00 us | -38.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 150 | 3.00 ms | on_target | 1.01 ms | 1.00 ms | 981.00 us | 2.00 us | 89.00 us | 346.00 us | 19.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 45 | 3.34 ms | aggregate_under_stage_targets | 1.06 ms | 1.30 ms | 978.00 us | -337.00 us | 43.00 us | 49.00 us | 22.00 us | 4728 | 11 | 11 | 24303 | 3 | 1 | 19890 | 5250 | 14131 | 509 | 19074 | 15215 | 15215 | 0 | 0 | 575 | 522 |
| 153 | 3.14 ms | aggregate_under_stage_targets | 975.00 us | 1.21 ms | 962.00 us | -143.00 us | 125.00 us | 145.00 us | 38.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 3.16 ms | aggregate_under_stage_targets | 978.00 us | 1.23 ms | 947.00 us | -156.00 us | 122.00 us | 121.00 us | 53.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 971.00 us | 1.34 ms | 939.00 us | -249.00 us | 129.00 us | 12.00 us | 61.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 978.00 us | 1.33 ms | 936.00 us | -245.00 us | 122.00 us | 19.00 us | 64.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 163 | 3.00 ms | on_target | 977.00 us | 1.08 ms | 935.00 us | 4.00 us | 123.00 us | 267.00 us | 65.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 157 | 3.01 ms | aggregate_under_stage_targets | 977.00 us | 1.10 ms | 933.00 us | -14.00 us | 123.00 us | 247.00 us | 67.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.39 ms | roi_bound | 981.00 us | 1.28 ms | 1.13 ms | -386.00 us | 119.00 us | 73.00 us | -127.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.72 ms | roi_bound | 1.02 ms | 1.08 ms | 1.61 ms | -719.00 us | 77.00 us | 267.00 us | -612.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.25 ms | roi_bound | 971.00 us | 1.21 ms | 1.07 ms | -254.00 us | 129.00 us | 141.00 us | -73.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 971.00 us | 1.34 ms | 939.00 us | -249.00 us | 129.00 us | 12.00 us | 61.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.97 ms | on_target | 988.00 us | 1.06 ms | 917.00 us | 30.00 us | 112.00 us | 286.00 us | 83.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 3.08 ms | aggregate_under_stage_targets | 1.01 ms | 1.17 ms | 904.00 us | -83.00 us | 87.00 us | 185.00 us | 96.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.16 ms | aggregate_under_stage_targets | 978.00 us | 1.23 ms | 947.00 us | -156.00 us | 122.00 us | 121.00 us | 53.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.35 ms | roi_bound | 979.00 us | 1.14 ms | 1.23 ms | -345.00 us | 121.00 us | 214.00 us | -229.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.80 ms | on_target | 1.00 ms | 1.01 ms | 787.00 us | 197.00 us | 99.00 us | 336.00 us | 213.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.20 ms | roi_bound | 967.00 us | 1.02 ms | 1.21 ms | -196.00 us | 133.00 us | 327.00 us | -205.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.17 ms | roi_bound | 972.00 us | 1.17 ms | 1.04 ms | -175.00 us | 128.00 us | 185.00 us | -38.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.15 ms | roi_bound | 985.00 us | 1.05 ms | 1.11 ms | -150.00 us | 115.00 us | 295.00 us | -109.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.01 ms | aggregate_under_stage_targets | 977.00 us | 1.10 ms | 933.00 us | -14.00 us | 123.00 us | 247.00 us | 67.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.33 ms | roi_bound | 980.00 us | 1.22 ms | 1.13 ms | -329.00 us | 120.00 us | 134.00 us | -132.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.35 ms | roi_bound | 984.00 us | 1.30 ms | 1.06 ms | -349.00 us | 116.00 us | 47.00 us | -62.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.82 ms | mixed | 979.00 us | 1.66 ms | 1.18 ms | -822.00 us | 121.00 us | -312.00 us | -180.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 3.15 ms | roi_bound | 1.01 ms | 1.10 ms | 1.04 ms | -147.00 us | 89.00 us | 254.00 us | -39.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 3.00 ms | on_target | 1.01 ms | 1.00 ms | 981.00 us | 2.00 us | 89.00 us | 346.00 us | 19.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.74 ms | on_target | 973.00 us | 1.03 ms | 738.00 us | 260.00 us | 127.00 us | 322.00 us | 262.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 978.00 us | 1.33 ms | 936.00 us | -245.00 us | 122.00 us | 19.00 us | 64.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 979.00 us | 1.66 ms | 1.18 ms | -822.00 us | 121.00 us | -312.00 us | -180.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.90 ms | on_target | 980.00 us | 1.50 ms | 416.00 us | 101.00 us | 120.00 us | -152.00 us | 584.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.27 ms | ccl_bound | 988.00 us | 1.51 ms | 779.00 us | -274.00 us | 112.00 us | -156.00 us | 221.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.93 ms | on_target | 997.00 us | 1.45 ms | 483.00 us | 74.00 us | 103.00 us | -95.00 us | 517.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.06 ms | ccl_bound | 979.00 us | 1.46 ms | 628.00 us | -63.00 us | 121.00 us | -105.00 us | 372.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.94 ms | on_target | 981.00 us | 1.43 ms | 526.00 us | 59.00 us | 119.00 us | -83.00 us | 474.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 978.00 us | 1.33 ms | 936.00 us | -245.00 us | 122.00 us | 19.00 us | 64.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.10 ms | ccl_bound | 978.00 us | 1.41 ms | 705.00 us | -95.00 us | 122.00 us | -61.00 us | 295.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.93 ms | on_target | 970.00 us | 1.38 ms | 573.00 us | 74.00 us | 130.00 us | -32.00 us | 427.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 971.00 us | 1.34 ms | 939.00 us | -249.00 us | 129.00 us | 12.00 us | 61.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.13 ms | aggregate_under_stage_targets | 988.00 us | 1.31 ms | 833.00 us | -131.00 us | 112.00 us | 41.00 us | 167.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.70 ms | on_target | 976.00 us | 1.38 ms | 339.00 us | 304.00 us | 124.00 us | -30.00 us | 661.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.88 ms | on_target | 989.00 us | 1.32 ms | 573.00 us | 116.00 us | 111.00 us | 30.00 us | 427.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.88 ms | on_target | 975.00 us | 1.28 ms | 620.00 us | 125.00 us | 125.00 us | 71.00 us | 380.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.90 ms | mixed | 1.41 ms | 1.44 ms | 1.05 ms | -902.00 us | -314.00 us | -85.00 us | -51.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.12 ms | ccl_bound | 996.00 us | 1.36 ms | 758.00 us | -118.00 us | 104.00 us | -13.00 us | 242.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.07 ms | aggregate_under_stage_targets | 989.00 us | 1.26 ms | 824.00 us | -71.00 us | 111.00 us | 93.00 us | 176.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.87 ms | on_target | 971.00 us | 1.31 ms | 592.00 us | 129.00 us | 129.00 us | 43.00 us | 408.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 2.99 ms | on_target | 988.00 us | 1.37 ms | 624.00 us | 14.00 us | 112.00 us | -23.00 us | 376.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.87 ms | on_target | 979.00 us | 1.35 ms | 535.00 us | 135.00 us | 121.00 us | 0 ns | 465.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 979.00 us | 1.66 ms | 1.18 ms | -822.00 us | 121.00 us | -312.00 us | -180.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.90 ms | on_target | 980.00 us | 1.50 ms | 416.00 us | 101.00 us | 120.00 us | -152.00 us | 584.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.27 ms | ccl_bound | 988.00 us | 1.51 ms | 779.00 us | -274.00 us | 112.00 us | -156.00 us | 221.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.06 ms | ccl_bound | 979.00 us | 1.46 ms | 628.00 us | -63.00 us | 121.00 us | -105.00 us | 372.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.93 ms | on_target | 997.00 us | 1.45 ms | 483.00 us | 74.00 us | 103.00 us | -95.00 us | 517.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.94 ms | on_target | 981.00 us | 1.43 ms | 526.00 us | 59.00 us | 119.00 us | -83.00 us | 474.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.10 ms | ccl_bound | 978.00 us | 1.41 ms | 705.00 us | -95.00 us | 122.00 us | -61.00 us | 295.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.90 ms | mixed | 1.41 ms | 1.44 ms | 1.05 ms | -902.00 us | -314.00 us | -85.00 us | -51.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 2.99 ms | on_target | 988.00 us | 1.37 ms | 624.00 us | 14.00 us | 112.00 us | -23.00 us | 376.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.70 ms | on_target | 976.00 us | 1.38 ms | 339.00 us | 304.00 us | 124.00 us | -30.00 us | 661.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.12 ms | ccl_bound | 996.00 us | 1.36 ms | 758.00 us | -118.00 us | 104.00 us | -13.00 us | 242.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.12 ms | aggregate_under_stage_targets | 975.00 us | 1.35 ms | 797.00 us | -120.00 us | 125.00 us | 3.00 us | 203.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.87 ms | on_target | 979.00 us | 1.35 ms | 535.00 us | 135.00 us | 121.00 us | 0 ns | 465.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.93 ms | on_target | 970.00 us | 1.38 ms | 573.00 us | 74.00 us | 130.00 us | -32.00 us | 427.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 971.00 us | 1.34 ms | 939.00 us | -249.00 us | 129.00 us | 12.00 us | 61.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 978.00 us | 1.33 ms | 936.00 us | -245.00 us | 122.00 us | 19.00 us | 64.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.88 ms | on_target | 989.00 us | 1.32 ms | 573.00 us | 116.00 us | 111.00 us | 30.00 us | 427.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.79 ms | on_target | 980.00 us | 1.31 ms | 503.00 us | 208.00 us | 120.00 us | 42.00 us | 497.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.87 ms | on_target | 971.00 us | 1.31 ms | 592.00 us | 129.00 us | 129.00 us | 43.00 us | 408.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.89 ms | on_target | 987.00 us | 1.29 ms | 613.00 us | 111.00 us | 113.00 us | 62.00 us | 387.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

