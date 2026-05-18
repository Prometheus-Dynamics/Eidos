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
| estimated_total | 2.80 ms | 2.77 ms | 3.35 ms | 4.84 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 996.57 us | 1.07 ms | 1.47 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.15 ms | 1.12 ms | 1.39 ms | 2.63 ms |
| run_length_ccl_scan | 1.12 ms | 1.10 ms | 1.35 ms | 2.60 ms |
| run_length_ccl_finalize | 26.22 us | 25.78 us | 35.17 us | 46.52 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.22 us | 25.78 us | 35.17 us | 46.52 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 631.11 us | 605.50 us | 1.07 ms | 1.62 ms |
| roi_decode | 10.41 us | 9.70 us | 19.00 us | 49.15 us |
| roi_prefilter_candidate_decode_total | 642.01 us | 612.33 us | 1.08 ms | 1.63 ms |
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
| > 3.00 ms | 42 |
| > 3.50 ms | 4 |
| > 4.00 ms | 2 |
| real max | 4.83 ms |
| diagnostic max without single slowest frame | 4.30 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 5 |
| ccl_bound | 9 |
| roi_bound | 10 |
| mixed | 3 |
| aggregate_under_stage_targets | 15 |
| total | 42 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 5 |
| ccl | 9 |
| roi | 10 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 2 |
| mask+ccl+roi | 1 |
| aggregate_under_stage_targets | 15 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 13 | 4.83 ms | 1.23 ms | 2.47 ms | 1.14 ms | 16921 | 20.46% | 76.92% | 2.61% | 9 | 35425 | 9 | 35425 | 11934 | 2970 |
| ccl | 129 | 4.30 ms | 988.00 us | 2.63 ms | 683.00 us | 16175 | 27.71% | 69.23% | 3.05% | 8 | 19659 | 8 | 19659 | 3720 | 3975 |
| roi | 3 | 3.71 ms | 1.01 ms | 1.08 ms | 1.62 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 13 | 4.83 ms | 2.47 ms | 1.14 ms | 16921 | 3463 | 13016 | 442 | 20.46% | 76.92% | 2.61% | 9 | 35425 | 9 | 35425 | 11934 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 129 | 4.30 ms | 2.63 ms | 683.00 us | 16175 | 4483 | 11198 | 494 | 27.71% | 69.23% | 3.05% | 8 | 19659 | 8 | 19659 | 3720 | 3 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.71 ms | 1.08 ms | 1.62 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.71 ms | 1.01 ms | 1.08 ms | 1.62 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.36 ms | 992.00 us | 1.14 ms | 1.23 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.22 ms | 982.00 us | 1.02 ms | 1.21 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 12 | 3.27 ms | 1.03 ms | 1.07 ms | 1.17 ms | 7 | 19821 | 7 | 19821 | 2831 | 6474 | 2 | 2932 | 17044 | 20.11% | 77.34% | 2.54% |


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
| 1 | 401.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.75% | 31.60% |
| 2 | 351.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.66% | 25.59% |
| 3 | 114.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.03% | 7.12% |
| 4 | 90.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.55% | 5.47% |
| 5 | 87.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.37% | 5.21% |
| 6 | 66.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.07% | 4.01% |
| 7 | 61.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.76% | 4.05% |
| 8 | 60.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.70% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 72.75 ms | 81.71% | 367 | 16.28 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 89.03 ms | 65.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.12 ms | 63.21% | 72 | 5.89 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 16.01 ms | 119.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.33 ms | 70.18% | 2 | 990.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.32 ms | 415.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 488.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 428.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 1.07% |
| 3 | 417.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.48% | 1.56% |
| 4 | 401.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.47% | 2.03% |
| 5 | 367.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.43% | 2.46% |
| 6 | 351.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.41% | 2.87% |
| 7 | 343.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.28% |
| 8 | 307.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.36% | 3.64% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.71 ms | 1.62 ms | 1.39 ms | 86.04% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 3.84 ms | 1.18 ms | 999.00 us | 84.80% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 3.22 ms | 1.21 ms | 935.00 us | 77.14% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 3.39 ms | 1.07 ms | 888.00 us | 82.68% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 27 | 3.43 ms | 1.05 ms | 862.00 us | 82.40% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 6 | 121 | 3.41 ms | 1.14 ms | 841.00 us | 73.83% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 7 | 20 | 3.34 ms | 1.14 ms | 839.00 us | 73.40% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 8 | 117 | 3.28 ms | 1.07 ms | 822.00 us | 76.89% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 116 | 3.17 ms | 940.00 us | 798.00 us | 84.89% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 163 | 3.01 ms | 935.00 us | 771.00 us | 82.45% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 11 | 7 | 2.90 ms | 883.00 us | 766.00 us | 86.74% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |
| 12 | 150 | 3.07 ms | 988.00 us | 756.00 us | 76.51% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.39 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 999.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 935.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 888.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 27 | 862.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 6 | 121 | 841.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 7 | 20 | 839.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 8 | 117 | 822.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.72 ms | 215.00 us | 84.00 us | 500.00 us |
| 4-7 | 125 | 672 | 1751330 | 54.37 ms | 434.00 us | 80.00 us | 841.00 us |
| 8-11 | 29 | 259 | 639834 | 20.25 ms | 698.00 us | 78.00 us | 1.39 ms |
| 12+ | 1 | 12 | 26041 | 862.00 us | 862.00 us | 71.00 us | 862.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 40.39 us | 36.00 us | 71.00 us | 246.00 us | 42.73 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 40.07 us | 36.00 us | 70.00 us | 245.00 us | 42.39 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 33.49 us | 31.00 us | 55.00 us | 228.00 us | 35.44 ms |
| quad_filter | 2.93 us | 3.00 us | 5.00 us | 15.00 us | 3.10 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2878 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 3.29 ms | 286.00 us | 1.02 ms | 1.33 ms | 933.00 us | 80.00 us | 18.00 us | 67.00 us | 20882 | 8 | 44015 |
| 153 | 3.18 ms | 178.00 us | 1.01 ms | 1.21 ms | 954.00 us | 90.00 us | 137.00 us | 46.00 us | 18634 | 11 | 28666 |
| 168 | 3.17 ms | 174.00 us | 987.00 us | 1.31 ms | 873.00 us | 113.00 us | 38.00 us | 127.00 us | 20310 | 10 | 25278 |
| 116 | 3.17 ms | 169.00 us | 1.01 ms | 1.22 ms | 940.00 us | 93.00 us | 129.00 us | 60.00 us | 18987 | 6 | 40701 |
| 171 | 3.17 ms | 168.00 us | 1.04 ms | 1.29 ms | 841.00 us | 61.00 us | 63.00 us | 159.00 us | 19474 | 9 | 23900 |
| 45 | 3.10 ms | 99.00 us | 990.00 us | 1.25 ms | 858.00 us | 110.00 us | 100.00 us | 142.00 us | 19890 | 11 | 24303 |
| 155 | 3.08 ms | 75.00 us | 1.01 ms | 1.22 ms | 847.00 us | 90.00 us | 134.00 us | 153.00 us | 18632 | 10 | 27279 |
| 150 | 3.07 ms | 74.00 us | 1.07 ms | 1.01 ms | 988.00 us | 26.00 us | 339.00 us | 12.00 us | 15059 | 12 | 29676 |
| 157 | 3.05 ms | 46.00 us | 994.00 us | 1.12 ms | 935.00 us | 106.00 us | 234.00 us | 65.00 us | 16723 | 12 | 34474 |
| 173 | 3.03 ms | 27.00 us | 1.00 ms | 1.14 ms | 882.00 us | 99.00 us | 208.00 us | 118.00 us | 17435 | 12 | 27959 |
| 167 | 3.02 ms | 22.00 us | 989.00 us | 1.21 ms | 827.00 us | 111.00 us | 144.00 us | 173.00 us | 18612 | 11 | 23963 |
| 19 | 3.02 ms | 17.00 us | 989.00 us | 1.18 ms | 844.00 us | 111.00 us | 167.00 us | 156.00 us | 19270 | 9 | 26825 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 5 | 283.02 | 1835 |
| mask_excess_over_stage_target_us | 0 | 30.10 | 370 |
| ccl_excess_over_stage_target_us | 0 | 77.05 | 1278 |
| roi_excess_over_stage_target_us | 0 | 49.48 | 620 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 11 |
| ccl | 15 |
| roi | 16 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 13 | 4.83 ms | mixed | 1.23 ms | 2.47 ms | 1.14 ms | -1.83 ms | -127.00 us | -1.12 ms | -140.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 129 | 4.30 ms | ccl_bound | 988.00 us | 2.63 ms | 683.00 us | -1.30 ms | 112.00 us | -1.28 ms | 317.00 us | 3975 | 8 | 8 | 19659 | 3 | 2 | 16175 | 4483 | 11198 | 494 | 15348 | 12265 | 12265 | 0 | 0 | 573 | 508 |
| 38 | 3.84 ms | mixed | 997.00 us | 1.66 ms | 1.18 ms | -839.00 us | 103.00 us | -313.00 us | -178.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.71 ms | roi_bound | 1.01 ms | 1.08 ms | 1.62 ms | -709.00 us | 88.00 us | 274.00 us | -620.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 27 | 3.43 ms | mixed | 993.00 us | 1.39 ms | 1.05 ms | -426.00 us | 107.00 us | -35.00 us | -46.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 170 | 3.42 ms | mask_bound | 1.47 ms | 1.33 ms | 628.00 us | -425.00 us | -370.00 us | 24.00 us | 372.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 121 | 3.41 ms | roi_bound | 995.00 us | 1.28 ms | 1.14 ms | -412.00 us | 105.00 us | 73.00 us | -139.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 3.39 ms | roi_bound | 1.03 ms | 1.29 ms | 1.07 ms | -394.00 us | 72.00 us | 59.00 us | -74.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 161 | 3.36 ms | roi_bound | 992.00 us | 1.14 ms | 1.23 ms | -361.00 us | 108.00 us | 213.00 us | -231.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 169 | 3.35 ms | ccl_bound | 1.03 ms | 1.36 ms | 954.00 us | -346.00 us | 72.00 us | -13.00 us | 46.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 20 | 3.34 ms | roi_bound | 993.00 us | 1.21 ms | 1.14 ms | -343.00 us | 107.00 us | 144.00 us | -143.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 70 | 3.32 ms | mask_bound | 1.28 ms | 1.13 ms | 902.00 us | -317.00 us | -185.00 us | 221.00 us | 98.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 50 | 3.31 ms | mask_bound | 1.46 ms | 1.30 ms | 540.00 us | -306.00 us | -360.00 us | 45.00 us | 460.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 1.02 ms | 1.33 ms | 933.00 us | -286.00 us | 80.00 us | 18.00 us | 67.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 117 | 3.28 ms | roi_bound | 1.01 ms | 1.20 ms | 1.07 ms | -281.00 us | 85.00 us | 153.00 us | -69.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 12 | 3.27 ms | roi_bound | 1.03 ms | 1.07 ms | 1.17 ms | -270.00 us | 68.00 us | 278.00 us | -165.00 us | 2932 | 7 | 7 | 19821 | 2 | 1 | 17044 | 3429 | 13182 | 433 | 16206 | 14158 | 14158 | 0 | 0 | 543 | 497 |
| 0 | 3.25 ms | mask_bound | 1.26 ms | 1.19 ms | 794.00 us | -247.00 us | -162.00 us | 160.00 us | 206.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 199 | 3.22 ms | roi_bound | 982.00 us | 1.02 ms | 1.21 ms | -220.00 us | 118.00 us | 326.00 us | -212.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 30 | 3.21 ms | ccl_bound | 1.09 ms | 1.40 ms | 721.00 us | -213.00 us | 10.00 us | -52.00 us | 279.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 28 | 3.21 ms | ccl_bound | 989.00 us | 1.46 ms | 758.00 us | -208.00 us | 111.00 us | -110.00 us | 242.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 170 | 3.42 ms | mask_bound | 1.47 ms | 1.33 ms | 628.00 us | -425.00 us | -370.00 us | 24.00 us | 372.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 50 | 3.31 ms | mask_bound | 1.46 ms | 1.30 ms | 540.00 us | -306.00 us | -360.00 us | 45.00 us | 460.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 70 | 3.32 ms | mask_bound | 1.28 ms | 1.13 ms | 902.00 us | -317.00 us | -185.00 us | 221.00 us | 98.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 0 | 3.25 ms | mask_bound | 1.26 ms | 1.19 ms | 794.00 us | -247.00 us | -162.00 us | 160.00 us | 206.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 13 | 4.83 ms | mixed | 1.23 ms | 2.47 ms | 1.14 ms | -1.83 ms | -127.00 us | -1.12 ms | -140.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 112 | 3.14 ms | mask_bound | 1.16 ms | 1.34 ms | 646.00 us | -143.00 us | -60.00 us | 14.00 us | 354.00 us | 5611 | 5 | 5 | 22176 | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 91 | 2.62 ms | on_target | 1.12 ms | 1.21 ms | 294.00 us | 375.00 us | -25.00 us | 145.00 us | 706.00 us | 4830 | 4 | 4 | 9908 | 2 | 1 | 17386 | 5258 | 11722 | 406 | 16554 | 12596 | 12596 | 0 | 0 | 468 | 428 |
| 5 | 2.93 ms | on_target | 1.11 ms | 1.08 ms | 737.00 us | 74.00 us | -8.00 us | 269.00 us | 263.00 us | 2901 | 9 | 9 | 23413 | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 30 | 3.21 ms | ccl_bound | 1.09 ms | 1.40 ms | 721.00 us | -213.00 us | 10.00 us | -52.00 us | 279.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 150 | 3.07 ms | aggregate_under_stage_targets | 1.07 ms | 1.01 ms | 988.00 us | -74.00 us | 26.00 us | 339.00 us | 12.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 190 | 2.62 ms | on_target | 1.06 ms | 1.08 ms | 482.00 us | 381.00 us | 41.00 us | 274.00 us | 518.00 us | 3520 | 5 | 5 | 16176 | 2 | 2 | 15737 | 4050 | 11165 | 522 | 14912 | 12302 | 12302 | 0 | 0 | 615 | 530 |
| 34 | 3.20 ms | ccl_bound | 1.05 ms | 1.35 ms | 796.00 us | -200.00 us | 49.00 us | -2.00 us | 204.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 130 | 3.13 ms | roi_bound | 1.05 ms | 1.07 ms | 1.01 ms | -133.00 us | 49.00 us | 278.00 us | -9.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 31 | 3.17 ms | ccl_bound | 1.05 ms | 1.52 ms | 595.00 us | -166.00 us | 51.00 us | -171.00 us | 405.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 192 | 2.44 ms | on_target | 1.05 ms | 1.04 ms | 355.00 us | 559.00 us | 53.00 us | 311.00 us | 645.00 us | 3474 | 5 | 5 | 14664 | 2 | 2 | 16089 | 4005 | 11578 | 506 | 15249 | 12692 | 12692 | 0 | 0 | 608 | 531 |
| 33 | 2.94 ms | on_target | 1.04 ms | 1.36 ms | 545.00 us | 57.00 us | 60.00 us | -8.00 us | 455.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 165 | 2.94 ms | on_target | 1.04 ms | 1.05 ms | 848.00 us | 60.00 us | 61.00 us | 297.00 us | 152.00 us | 4035 | 11 | 11 | 27423 | 4 | 2 | 15847 | 4556 | 10787 | 504 | 15028 | 11882 | 11882 | 0 | 0 | 591 | 521 |
| 171 | 3.17 ms | aggregate_under_stage_targets | 1.04 ms | 1.29 ms | 841.00 us | -168.00 us | 61.00 us | 63.00 us | 159.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 191 | 2.86 ms | on_target | 1.04 ms | 1.01 ms | 814.00 us | 138.00 us | 63.00 us | 340.00 us | 186.00 us | 3270 | 7 | 7 | 26530 | 2 | 2 | 15570 | 3835 | 11184 | 551 | 14733 | 12383 | 12383 | 0 | 0 | 648 | 565 |
| 142 | 2.62 ms | on_target | 1.04 ms | 1.10 ms | 480.00 us | 384.00 us | 64.00 us | 250.00 us | 520.00 us | 4494 | 6 | 6 | 17464 | 2 | 2 | 16394 | 4959 | 10954 | 481 | 15594 | 11970 | 11970 | 0 | 0 | 535 | 465 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 129 | 4.30 ms | ccl_bound | 988.00 us | 2.63 ms | 683.00 us | -1.30 ms | 112.00 us | -1.28 ms | 317.00 us | 3975 | 8 | 8 | 19659 | 3 | 2 | 16175 | 4483 | 11198 | 494 | 15348 | 12265 | 12265 | 0 | 0 | 573 | 508 |
| 13 | 4.83 ms | mixed | 1.23 ms | 2.47 ms | 1.14 ms | -1.83 ms | -127.00 us | -1.12 ms | -140.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 38 | 3.84 ms | mixed | 997.00 us | 1.66 ms | 1.18 ms | -839.00 us | 103.00 us | -313.00 us | -178.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 31 | 3.17 ms | ccl_bound | 1.05 ms | 1.52 ms | 595.00 us | -166.00 us | 51.00 us | -171.00 us | 405.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 39 | 2.90 ms | on_target | 992.00 us | 1.49 ms | 413.00 us | 104.00 us | 108.00 us | -140.00 us | 587.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.21 ms | ccl_bound | 989.00 us | 1.46 ms | 758.00 us | -208.00 us | 111.00 us | -110.00 us | 242.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.07 ms | ccl_bound | 998.00 us | 1.45 ms | 626.00 us | -73.00 us | 102.00 us | -98.00 us | 374.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.90 ms | on_target | 997.00 us | 1.42 ms | 486.00 us | 95.00 us | 103.00 us | -71.00 us | 514.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 30 | 3.21 ms | ccl_bound | 1.09 ms | 1.40 ms | 721.00 us | -213.00 us | 10.00 us | -52.00 us | 279.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 32 | 2.74 ms | on_target | 1.02 ms | 1.39 ms | 332.00 us | 261.00 us | 80.00 us | -36.00 us | 668.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 27 | 3.43 ms | mixed | 993.00 us | 1.39 ms | 1.05 ms | -426.00 us | 107.00 us | -35.00 us | -46.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 40 | 2.95 ms | on_target | 992.00 us | 1.38 ms | 575.00 us | 50.00 us | 108.00 us | -31.00 us | 425.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 36 | 3.14 ms | ccl_bound | 1.00 ms | 1.37 ms | 762.00 us | -137.00 us | 100.00 us | -24.00 us | 238.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 35 | 3.03 ms | ccl_bound | 1.03 ms | 1.37 ms | 625.00 us | -29.00 us | 70.00 us | -23.00 us | 375.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 169 | 3.35 ms | ccl_bound | 1.03 ms | 1.36 ms | 954.00 us | -346.00 us | 72.00 us | -13.00 us | 46.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 33 | 2.94 ms | on_target | 1.04 ms | 1.36 ms | 545.00 us | 57.00 us | 60.00 us | -8.00 us | 455.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 34 | 3.20 ms | ccl_bound | 1.05 ms | 1.35 ms | 796.00 us | -200.00 us | 49.00 us | -2.00 us | 204.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 112 | 3.14 ms | mask_bound | 1.16 ms | 1.34 ms | 646.00 us | -143.00 us | -60.00 us | 14.00 us | 354.00 us | 5611 | 5 | 5 | 22176 | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 1.02 ms | 1.33 ms | 933.00 us | -286.00 us | 80.00 us | 18.00 us | 67.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 170 | 3.42 ms | mask_bound | 1.47 ms | 1.33 ms | 628.00 us | -425.00 us | -370.00 us | 24.00 us | 372.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.71 ms | roi_bound | 1.01 ms | 1.08 ms | 1.62 ms | -709.00 us | 88.00 us | 274.00 us | -620.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.36 ms | roi_bound | 992.00 us | 1.14 ms | 1.23 ms | -361.00 us | 108.00 us | 213.00 us | -231.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.22 ms | roi_bound | 982.00 us | 1.02 ms | 1.21 ms | -220.00 us | 118.00 us | 326.00 us | -212.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.84 ms | mixed | 997.00 us | 1.66 ms | 1.18 ms | -839.00 us | 103.00 us | -313.00 us | -178.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 12 | 3.27 ms | roi_bound | 1.03 ms | 1.07 ms | 1.17 ms | -270.00 us | 68.00 us | 278.00 us | -165.00 us | 2932 | 7 | 7 | 19821 | 2 | 1 | 17044 | 3429 | 13182 | 433 | 16206 | 14158 | 14158 | 0 | 0 | 543 | 497 |
| 20 | 3.34 ms | roi_bound | 993.00 us | 1.21 ms | 1.14 ms | -343.00 us | 107.00 us | 144.00 us | -143.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 4.83 ms | mixed | 1.23 ms | 2.47 ms | 1.14 ms | -1.83 ms | -127.00 us | -1.12 ms | -140.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 121 | 3.41 ms | roi_bound | 995.00 us | 1.28 ms | 1.14 ms | -412.00 us | 105.00 us | 73.00 us | -139.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 3.39 ms | roi_bound | 1.03 ms | 1.29 ms | 1.07 ms | -394.00 us | 72.00 us | 59.00 us | -74.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 117 | 3.28 ms | roi_bound | 1.01 ms | 1.20 ms | 1.07 ms | -281.00 us | 85.00 us | 153.00 us | -69.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 3.19 ms | roi_bound | 987.00 us | 1.15 ms | 1.05 ms | -192.00 us | 113.00 us | 197.00 us | -52.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.43 ms | mixed | 993.00 us | 1.39 ms | 1.05 ms | -426.00 us | 107.00 us | -35.00 us | -46.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 130 | 3.13 ms | roi_bound | 1.05 ms | 1.07 ms | 1.01 ms | -133.00 us | 49.00 us | 278.00 us | -9.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 150 | 3.07 ms | aggregate_under_stage_targets | 1.07 ms | 1.01 ms | 988.00 us | -74.00 us | 26.00 us | 339.00 us | 12.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 3.18 ms | aggregate_under_stage_targets | 1.01 ms | 1.21 ms | 954.00 us | -178.00 us | 90.00 us | 137.00 us | 46.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 169 | 3.35 ms | ccl_bound | 1.03 ms | 1.36 ms | 954.00 us | -346.00 us | 72.00 us | -13.00 us | 46.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 116 | 3.17 ms | aggregate_under_stage_targets | 1.01 ms | 1.22 ms | 940.00 us | -169.00 us | 93.00 us | 129.00 us | 60.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 157 | 3.05 ms | aggregate_under_stage_targets | 994.00 us | 1.12 ms | 935.00 us | -46.00 us | 106.00 us | 234.00 us | 65.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 163 | 3.01 ms | aggregate_under_stage_targets | 990.00 us | 1.08 ms | 935.00 us | -11.00 us | 110.00 us | 265.00 us | 65.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 1.02 ms | 1.33 ms | 933.00 us | -286.00 us | 80.00 us | 18.00 us | 67.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.41 ms | roi_bound | 995.00 us | 1.28 ms | 1.14 ms | -412.00 us | 105.00 us | 73.00 us | -139.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.71 ms | roi_bound | 1.01 ms | 1.08 ms | 1.62 ms | -709.00 us | 88.00 us | 274.00 us | -620.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.28 ms | roi_bound | 1.01 ms | 1.20 ms | 1.07 ms | -281.00 us | 85.00 us | 153.00 us | -69.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 1.02 ms | 1.33 ms | 933.00 us | -286.00 us | 80.00 us | 18.00 us | 67.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 3.13 ms | roi_bound | 1.05 ms | 1.07 ms | 1.01 ms | -133.00 us | 49.00 us | 278.00 us | -9.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.96 ms | on_target | 987.00 us | 1.15 ms | 830.00 us | 36.00 us | 113.00 us | 204.00 us | 170.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.17 ms | aggregate_under_stage_targets | 1.01 ms | 1.22 ms | 940.00 us | -169.00 us | 93.00 us | 129.00 us | 60.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.36 ms | roi_bound | 992.00 us | 1.14 ms | 1.23 ms | -361.00 us | 108.00 us | 213.00 us | -231.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.85 ms | on_target | 1.01 ms | 1.03 ms | 801.00 us | 154.00 us | 92.00 us | 315.00 us | 199.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.22 ms | roi_bound | 982.00 us | 1.02 ms | 1.21 ms | -220.00 us | 118.00 us | 326.00 us | -212.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.19 ms | roi_bound | 987.00 us | 1.15 ms | 1.05 ms | -192.00 us | 113.00 us | 197.00 us | -52.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 4.83 ms | mixed | 1.23 ms | 2.47 ms | 1.14 ms | -1.83 ms | -127.00 us | -1.12 ms | -140.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.05 ms | aggregate_under_stage_targets | 994.00 us | 1.12 ms | 935.00 us | -46.00 us | 106.00 us | 234.00 us | 65.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.34 ms | roi_bound | 993.00 us | 1.21 ms | 1.14 ms | -343.00 us | 107.00 us | 144.00 us | -143.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.39 ms | roi_bound | 1.03 ms | 1.29 ms | 1.07 ms | -394.00 us | 72.00 us | 59.00 us | -74.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.84 ms | mixed | 997.00 us | 1.66 ms | 1.18 ms | -839.00 us | 103.00 us | -313.00 us | -178.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.90 ms | on_target | 998.00 us | 1.02 ms | 883.00 us | 95.00 us | 102.00 us | 327.00 us | 117.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 3.07 ms | aggregate_under_stage_targets | 1.07 ms | 1.01 ms | 988.00 us | -74.00 us | 26.00 us | 339.00 us | 12.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.77 ms | on_target | 1.01 ms | 1.03 ms | 736.00 us | 231.00 us | 93.00 us | 324.00 us | 264.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.35 ms | ccl_bound | 1.03 ms | 1.36 ms | 954.00 us | -346.00 us | 72.00 us | -13.00 us | 46.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.84 ms | mixed | 997.00 us | 1.66 ms | 1.18 ms | -839.00 us | 103.00 us | -313.00 us | -178.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.90 ms | on_target | 992.00 us | 1.49 ms | 413.00 us | 104.00 us | 108.00 us | -140.00 us | 587.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.21 ms | ccl_bound | 989.00 us | 1.46 ms | 758.00 us | -208.00 us | 111.00 us | -110.00 us | 242.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.90 ms | on_target | 997.00 us | 1.42 ms | 486.00 us | 95.00 us | 103.00 us | -71.00 us | 514.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.07 ms | ccl_bound | 998.00 us | 1.45 ms | 626.00 us | -73.00 us | 102.00 us | -98.00 us | 374.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 3.17 ms | ccl_bound | 1.05 ms | 1.52 ms | 595.00 us | -166.00 us | 51.00 us | -171.00 us | 405.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.35 ms | ccl_bound | 1.03 ms | 1.36 ms | 954.00 us | -346.00 us | 72.00 us | -13.00 us | 46.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.21 ms | ccl_bound | 1.09 ms | 1.40 ms | 721.00 us | -213.00 us | 10.00 us | -52.00 us | 279.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.95 ms | on_target | 992.00 us | 1.38 ms | 575.00 us | 50.00 us | 108.00 us | -31.00 us | 425.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 1.02 ms | 1.33 ms | 933.00 us | -286.00 us | 80.00 us | 18.00 us | 67.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.17 ms | aggregate_under_stage_targets | 987.00 us | 1.31 ms | 873.00 us | -174.00 us | 113.00 us | 38.00 us | 127.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.74 ms | on_target | 1.02 ms | 1.39 ms | 332.00 us | 261.00 us | 80.00 us | -36.00 us | 668.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.88 ms | on_target | 985.00 us | 1.32 ms | 571.00 us | 118.00 us | 115.00 us | 26.00 us | 429.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 3.42 ms | mask_bound | 1.47 ms | 1.33 ms | 628.00 us | -425.00 us | -370.00 us | 24.00 us | 372.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.43 ms | mixed | 993.00 us | 1.39 ms | 1.05 ms | -426.00 us | 107.00 us | -35.00 us | -46.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.14 ms | ccl_bound | 1.00 ms | 1.37 ms | 762.00 us | -137.00 us | 100.00 us | -24.00 us | 238.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.17 ms | aggregate_under_stage_targets | 1.04 ms | 1.29 ms | 841.00 us | -168.00 us | 61.00 us | 63.00 us | 159.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.91 ms | on_target | 995.00 us | 1.31 ms | 609.00 us | 88.00 us | 105.00 us | 44.00 us | 391.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.03 ms | ccl_bound | 1.03 ms | 1.37 ms | 625.00 us | -29.00 us | 70.00 us | -23.00 us | 375.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.94 ms | on_target | 1.04 ms | 1.36 ms | 545.00 us | 57.00 us | 60.00 us | -8.00 us | 455.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.84 ms | mixed | 997.00 us | 1.66 ms | 1.18 ms | -839.00 us | 103.00 us | -313.00 us | -178.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.90 ms | on_target | 992.00 us | 1.49 ms | 413.00 us | 104.00 us | 108.00 us | -140.00 us | 587.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.21 ms | ccl_bound | 989.00 us | 1.46 ms | 758.00 us | -208.00 us | 111.00 us | -110.00 us | 242.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.07 ms | ccl_bound | 998.00 us | 1.45 ms | 626.00 us | -73.00 us | 102.00 us | -98.00 us | 374.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.90 ms | on_target | 997.00 us | 1.42 ms | 486.00 us | 95.00 us | 103.00 us | -71.00 us | 514.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 3.17 ms | ccl_bound | 1.05 ms | 1.52 ms | 595.00 us | -166.00 us | 51.00 us | -171.00 us | 405.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.21 ms | ccl_bound | 1.09 ms | 1.40 ms | 721.00 us | -213.00 us | 10.00 us | -52.00 us | 279.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.43 ms | mixed | 993.00 us | 1.39 ms | 1.05 ms | -426.00 us | 107.00 us | -35.00 us | -46.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.03 ms | ccl_bound | 1.03 ms | 1.37 ms | 625.00 us | -29.00 us | 70.00 us | -23.00 us | 375.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.74 ms | on_target | 1.02 ms | 1.39 ms | 332.00 us | 261.00 us | 80.00 us | -36.00 us | 668.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.14 ms | ccl_bound | 1.00 ms | 1.37 ms | 762.00 us | -137.00 us | 100.00 us | -24.00 us | 238.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.20 ms | ccl_bound | 1.05 ms | 1.35 ms | 796.00 us | -200.00 us | 49.00 us | -2.00 us | 204.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.94 ms | on_target | 1.04 ms | 1.36 ms | 545.00 us | 57.00 us | 60.00 us | -8.00 us | 455.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.95 ms | on_target | 992.00 us | 1.38 ms | 575.00 us | 50.00 us | 108.00 us | -31.00 us | 425.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 1.02 ms | 1.33 ms | 933.00 us | -286.00 us | 80.00 us | 18.00 us | 67.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.35 ms | ccl_bound | 1.03 ms | 1.36 ms | 954.00 us | -346.00 us | 72.00 us | -13.00 us | 46.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.88 ms | on_target | 985.00 us | 1.32 ms | 571.00 us | 118.00 us | 115.00 us | 26.00 us | 429.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 3.31 ms | mask_bound | 1.46 ms | 1.30 ms | 540.00 us | -306.00 us | -360.00 us | 45.00 us | 460.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.91 ms | on_target | 995.00 us | 1.31 ms | 609.00 us | 88.00 us | 105.00 us | 44.00 us | 391.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.94 ms | on_target | 1.02 ms | 1.30 ms | 611.00 us | 65.00 us | 75.00 us | 53.00 us | 389.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

