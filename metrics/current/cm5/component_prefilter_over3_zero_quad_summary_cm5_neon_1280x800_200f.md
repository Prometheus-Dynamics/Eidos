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
| estimated_total | 2.82 ms | 2.78 ms | 3.36 ms | 6.91 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.02 ms | 1.00 ms | 1.09 ms | 1.63 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.18 ms | 1.13 ms | 1.44 ms | 4.45 ms |
| run_length_ccl_scan | 1.15 ms | 1.10 ms | 1.39 ms | 4.42 ms |
| run_length_ccl_finalize | 26.09 us | 25.33 us | 35.59 us | 45.85 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.09 us | 25.33 us | 35.59 us | 45.85 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 626.02 us | 615.65 us | 1.03 ms | 1.60 ms |
| roi_decode | 10.39 us | 9.69 us | 19.07 us | 31.31 us |
| roi_prefilter_candidate_decode_total | 636.87 us | 626.20 us | 1.05 ms | 1.61 ms |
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
| > 3.00 ms | 45 |
| > 3.50 ms | 5 |
| > 4.00 ms | 2 |
| real max | 6.91 ms |
| diagnostic max without single slowest frame | 4.70 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 2 |
| ccl_bound | 13 |
| roi_bound | 8 |
| mixed | 4 |
| aggregate_under_stage_targets | 18 |
| total | 45 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 2 |
| ccl | 13 |
| roi | 8 |
| mask+ccl | 1 |
| mask+roi | 0 |
| ccl+roi | 3 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 18 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 45 |
| avg_zero_quad_area_share | 75.43% |
| avg_zero_quad_time_share | 70.14% |
| frames_zero_quad_area_ge_75pct | 27 |
| frames_zero_quad_time_ge_75pct | 19 |
| avg_zero_quad_rois | 7.04 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 14 | 6.91 ms | 1.62 ms | 4.45 ms | 838.00 us | 16538 | 20.53% | 76.82% | 2.63% | 9 | 26186 | 9 | 26186 | 5986 | 8 | 77.14% | 73.86% | 2919 |
| ccl | 14 | 6.91 ms | 1.62 ms | 4.45 ms | 838.00 us | 16538 | 20.53% | 76.82% | 2.63% | 9 | 26186 | 9 | 26186 | 5986 | 8 | 77.14% | 73.86% | 2919 |
| roi | 3 | 3.72 ms | 1.04 ms | 1.09 ms | 1.60 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.52% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 14 | 6.91 ms | 4.45 ms | 838.00 us | 16538 | 3396 | 12706 | 436 | 20.53% | 76.82% | 2.63% | 9 | 26186 | 9 | 26186 | 5986 | 1 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 14 | 6.91 ms | 4.45 ms | 838.00 us | 16538 | 3396 | 12706 | 436 | 20.53% | 76.82% | 2.63% | 9 | 26186 | 9 | 26186 | 5986 | 1 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.72 ms | 1.09 ms | 1.60 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.72 ms | 1.04 ms | 1.09 ms | 1.60 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.52% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.36 ms | 1.01 ms | 1.14 ms | 1.21 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 41.54% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.22 ms | 995.00 us | 1.03 ms | 1.19 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 75.94% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.16 ms | 999.00 us | 1.06 ms | 1.10 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 66.69% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.60 ms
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
- roi_time: 1.60 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 390.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.43% | 31.60% |
| 2 | 340.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.30% | 25.59% |
| 3 | 114.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.14% | 7.12% |
| 4 | 89.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.57% | 5.47% |
| 5 | 86.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.38% | 5.21% |
| 6 | 64.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.01% | 4.01% |
| 7 | 61.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.82% | 4.05% |
| 8 | 59.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.69% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 71.92 ms | 81.67% | 367 | 16.13 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 88.06 ms | 64.00 us | 28 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.04 ms | 63.25% | 72 | 5.83 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 15.88 ms | 118.00 us | 20 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.31 ms | 71.04% | 2 | 943.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.26 ms | 407.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 484.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 426.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 1.07% |
| 3 | 413.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 1.56% |
| 4 | 390.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.03% |
| 5 | 368.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.43% | 2.46% |
| 6 | 340.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 2.87% |
| 7 | 339.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.27% |
| 8 | 312.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.37% | 3.64% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.72 ms | 1.60 ms | 1.36 ms | 85.52% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 3.92 ms | 1.18 ms | 992.00 us | 84.35% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 3.22 ms | 1.19 ms | 906.00 us | 75.94% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 3.43 ms | 1.06 ms | 882.00 us | 83.36% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 20 | 3.38 ms | 1.15 ms | 847.00 us | 73.46% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 6 | 27 | 3.42 ms | 1.02 ms | 836.00 us | 81.80% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 121 | 3.71 ms | 1.14 ms | 820.00 us | 72.11% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 8 | 117 | 3.29 ms | 1.07 ms | 817.00 us | 76.28% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 116 | 3.20 ms | 944.00 us | 792.00 us | 83.89% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 163 | 3.03 ms | 929.00 us | 761.00 us | 81.91% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 11 | 7 | 2.91 ms | 866.00 us | 745.00 us | 86.02% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |
| 12 | 150 | 2.99 ms | 970.00 us | 744.00 us | 76.70% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.36 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 992.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 906.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 882.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 20 | 847.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 6 | 27 | 836.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 121 | 820.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 8 | 117 | 817.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.64 ms | 214.00 us | 83.00 us | 499.00 us |
| 4-7 | 125 | 672 | 1751330 | 53.86 ms | 430.00 us | 80.00 us | 820.00 us |
| 8-11 | 29 | 259 | 639834 | 19.94 ms | 687.00 us | 76.00 us | 1.36 ms |
| 12+ | 1 | 12 | 26041 | 836.00 us | 836.00 us | 69.00 us | 836.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 39.81 us | 36.00 us | 68.00 us | 242.00 us | 42.12 ms |
| background_clear | 1 ns | 0 ns | 0 ns | 1.00 us | 2.00 us |
| background_scan | 39.46 us | 35.00 us | 68.00 us | 242.00 us | 41.75 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 33.24 us | 31.00 us | 55.00 us | 228.00 us | 35.17 ms |
| quad_filter | 2.91 us | 3.00 us | 5.00 us | 15.00 us | 3.08 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2890 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 3.28 ms | 280.00 us | 1.01 ms | 1.34 ms | 931.00 us | 94.00 us | 7.00 us | 69.00 us | 20882 | 8 | 44015 |
| 171 | 3.21 ms | 215.00 us | 1.05 ms | 1.33 ms | 838.00 us | 53.00 us | 21.00 us | 162.00 us | 19474 | 9 | 23900 |
| 116 | 3.20 ms | 196.00 us | 1.01 ms | 1.25 ms | 944.00 us | 94.00 us | 104.00 us | 56.00 us | 18987 | 6 | 40701 |
| 92 | 3.14 ms | 137.00 us | 1.05 ms | 1.20 ms | 881.00 us | 49.00 us | 146.00 us | 119.00 us | 17707 | 8 | 23545 |
| 168 | 3.12 ms | 120.00 us | 996.00 us | 1.30 ms | 817.00 us | 104.00 us | 45.00 us | 183.00 us | 20310 | 10 | 25278 |
| 45 | 3.10 ms | 102.00 us | 989.00 us | 1.26 ms | 851.00 us | 111.00 us | 88.00 us | 149.00 us | 19890 | 11 | 24303 |
| 70 | 3.09 ms | 86.00 us | 1.03 ms | 1.15 ms | 898.00 us | 66.00 us | 197.00 us | 102.00 us | 17116 | 10 | 25338 |
| 155 | 3.08 ms | 85.00 us | 1.00 ms | 1.24 ms | 845.00 us | 98.00 us | 112.00 us | 155.00 us | 18632 | 10 | 27279 |
| 130 | 3.07 ms | 72.00 us | 1.05 ms | 1.09 ms | 934.00 us | 54.00 us | 260.00 us | 66.00 us | 15991 | 9 | 43921 |
| 173 | 3.07 ms | 67.00 us | 1.05 ms | 1.15 ms | 862.00 us | 50.00 us | 196.00 us | 138.00 us | 17435 | 12 | 27959 |
| 191 | 3.05 ms | 52.00 us | 1.03 ms | 1.05 ms | 969.00 us | 65.00 us | 302.00 us | 31.00 us | 15570 | 7 | 26530 |
| 157 | 3.05 ms | 50.00 us | 997.00 us | 1.11 ms | 942.00 us | 103.00 us | 240.00 us | 58.00 us | 16723 | 12 | 34474 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 3 | 320.27 | 3914 |
| mask_excess_over_stage_target_us | 0 | 18.96 | 525 |
| ccl_excess_over_stage_target_us | 0 | 141.27 | 3100 |
| roi_excess_over_stage_target_us | 0 | 38.64 | 596 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 12 |
| ccl | 21 |
| roi | 12 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 14 | 6.91 ms | mixed | 1.62 ms | 4.45 ms | 838.00 us | -3.91 ms | -525.00 us | -3.10 ms | 162.00 us | 2919 | 9 | 9 | 26186 | 8 | 77.14% | 73.86% | 1 | 0 | 16538 | 3396 | 12706 | 436 | 15723 | 13676 | 13676 | 0 | 0 | 534 | 477 |
| 50 | 4.70 ms | ccl_bound | 1.01 ms | 3.17 ms | 522.00 us | -1.70 ms | 89.00 us | -1.82 ms | 478.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 72.98% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 38 | 3.92 ms | mixed | 1.06 ms | 1.69 ms | 1.18 ms | -922.00 us | 41.00 us | -336.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.35% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.72 ms | roi_bound | 1.04 ms | 1.09 ms | 1.60 ms | -721.00 us | 62.00 us | 264.00 us | -596.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.52% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 121 | 3.71 ms | mixed | 996.00 us | 1.57 ms | 1.14 ms | -707.00 us | 104.00 us | -224.00 us | -137.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.11% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 153 | 3.50 ms | mask_bound | 1.26 ms | 1.28 ms | 950.00 us | -498.00 us | -165.00 us | 68.00 us | 50.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.42% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 49 | 3.43 ms | roi_bound | 1.07 ms | 1.30 ms | 1.06 ms | -428.00 us | 30.00 us | 50.00 us | -58.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.36% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 3.42 ms | mixed | 995.00 us | 1.40 ms | 1.02 ms | -419.00 us | 105.00 us | -52.00 us | -22.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.80% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 20 | 3.38 ms | roi_bound | 1.00 ms | 1.22 ms | 1.15 ms | -377.00 us | 96.00 us | 131.00 us | -153.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.46% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 161 | 3.36 ms | roi_bound | 1.01 ms | 1.14 ms | 1.21 ms | -360.00 us | 91.00 us | 206.00 us | -206.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.54% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 169 | 3.31 ms | ccl_bound | 999.00 us | 1.36 ms | 954.00 us | -315.00 us | 101.00 us | -11.00 us | 46.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.97% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 117 | 3.29 ms | roi_bound | 999.00 us | 1.22 ms | 1.07 ms | -289.00 us | 101.00 us | 132.00 us | -71.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.28% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 931.00 us | -280.00 us | 94.00 us | 7.00 us | 69.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.22% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 0 | 3.25 ms | mask_bound | 1.26 ms | 1.19 ms | 793.00 us | -250.00 us | -163.00 us | 157.00 us | 207.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.77% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 28 | 3.23 ms | ccl_bound | 997.00 us | 1.48 ms | 753.00 us | -229.00 us | 103.00 us | -127.00 us | 247.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.47% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 199 | 3.22 ms | roi_bound | 995.00 us | 1.03 ms | 1.19 ms | -219.00 us | 105.00 us | 320.00 us | -193.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 75.94% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 171 | 3.21 ms | aggregate_under_stage_targets | 1.05 ms | 1.33 ms | 838.00 us | -215.00 us | 53.00 us | 21.00 us | 162.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.09% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 113 | 3.21 ms | ccl_bound | 1.04 ms | 1.37 ms | 796.00 us | -210.00 us | 60.00 us | -23.00 us | 204.00 us | 5440 | 8 | 8 | 23637 | 5 | 65.82% | 61.55% | 3 | 1 | 19526 | 5999 | 13027 | 500 | 18698 | 14124 | 14124 | 0 | 0 | 597 | 559 |
| 116 | 3.20 ms | aggregate_under_stage_targets | 1.01 ms | 1.25 ms | 944.00 us | -196.00 us | 94.00 us | 104.00 us | 56.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 83.89% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 160 | 3.19 ms | roi_bound | 1.00 ms | 1.16 ms | 1.03 ms | -191.00 us | 98.00 us | 190.00 us | -28.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.96% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 14 | 6.91 ms | mixed | 1.62 ms | 4.45 ms | 838.00 us | -3.91 ms | -525.00 us | -3.10 ms | 162.00 us | 2919 | 9 | 9 | 26186 | 8 | 77.14% | 73.86% | 1 | 0 | 16538 | 3396 | 12706 | 436 | 15723 | 13676 | 13676 | 0 | 0 | 534 | 477 |
| 132 | 2.71 ms | on_target | 1.31 ms | 1.01 ms | 383.00 us | 295.00 us | -212.00 us | 341.00 us | 617.00 us | 3074 | 5 | 5 | 13836 | 3 | 51.28% | 57.18% | 2 | 2 | 13915 | 3556 | 9893 | 466 | 13109 | 10893 | 10893 | 0 | 0 | 534 | 482 |
| 153 | 3.50 ms | mask_bound | 1.26 ms | 1.28 ms | 950.00 us | -498.00 us | -165.00 us | 68.00 us | 50.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.42% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 0 | 3.25 ms | mask_bound | 1.26 ms | 1.19 ms | 793.00 us | -250.00 us | -163.00 us | 157.00 us | 207.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.77% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 71 | 2.98 ms | on_target | 1.22 ms | 1.11 ms | 647.00 us | 21.00 us | -122.00 us | 241.00 us | 353.00 us | 4170 | 8 | 8 | 18936 | 7 | 88.08% | 79.75% | 1 | 0 | 15944 | 4591 | 10960 | 393 | 15120 | 11809 | 11809 | 0 | 0 | 456 | 421 |
| 32 | 2.96 ms | on_target | 1.21 ms | 1.40 ms | 339.00 us | 44.00 us | -114.00 us | -53.00 us | 661.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.54% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 15 | 2.93 ms | on_target | 1.18 ms | 1.10 ms | 645.00 us | 69.00 us | -83.00 us | 249.00 us | 355.00 us | 3161 | 7 | 7 | 22012 | 5 | 59.04% | 60.62% | 2 | 0 | 16978 | 3638 | 12930 | 410 | 16158 | 13859 | 13859 | 0 | 0 | 519 | 477 |
| 12 | 2.93 ms | on_target | 1.13 ms | 1.16 ms | 638.00 us | 73.00 us | -33.00 us | 195.00 us | 362.00 us | 2932 | 7 | 7 | 19821 | 5 | 62.36% | 65.36% | 2 | 1 | 17044 | 3429 | 13182 | 433 | 16206 | 14158 | 14158 | 0 | 0 | 543 | 497 |
| 112 | 3.03 ms | aggregate_under_stage_targets | 1.10 ms | 1.29 ms | 639.00 us | -31.00 us | 1.00 us | 58.00 us | 361.00 us | 5611 | 5 | 5 | 22176 | 3 | 70.93% | 71.20% | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 190 | 2.68 ms | on_target | 1.09 ms | 1.10 ms | 483.00 us | 319.00 us | 6.00 us | 248.00 us | 517.00 us | 3520 | 5 | 5 | 16176 | 3 | 47.27% | 60.66% | 2 | 2 | 15737 | 4050 | 11165 | 522 | 14912 | 12302 | 12302 | 0 | 0 | 615 | 530 |
| 115 | 3.04 ms | aggregate_under_stage_targets | 1.09 ms | 1.28 ms | 674.00 us | -40.00 us | 13.00 us | 71.00 us | 326.00 us | 5110 | 6 | 6 | 24125 | 4 | 73.28% | 71.51% | 2 | 2 | 19216 | 5677 | 13005 | 534 | 18392 | 14145 | 14145 | 0 | 0 | 606 | 567 |
| 91 | 2.52 ms | on_target | 1.08 ms | 1.15 ms | 290.00 us | 479.00 us | 15.00 us | 204.00 us | 710.00 us | 4830 | 4 | 4 | 9908 | 2 | 55.65% | 50.00% | 2 | 1 | 17386 | 5258 | 11722 | 406 | 16554 | 12596 | 12596 | 0 | 0 | 468 | 428 |
| 43 | 2.70 ms | on_target | 1.08 ms | 1.18 ms | 439.00 us | 302.00 us | 24.00 us | 167.00 us | 561.00 us | 4305 | 5 | 5 | 11738 | 4 | 91.05% | 82.23% | 1 | 0 | 18528 | 4837 | 13210 | 481 | 17697 | 14269 | 14269 | 0 | 0 | 578 | 532 |
| 49 | 3.43 ms | roi_bound | 1.07 ms | 1.30 ms | 1.06 ms | -428.00 us | 30.00 us | 50.00 us | -58.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.36% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 151 | 2.89 ms | on_target | 1.07 ms | 1.00 ms | 817.00 us | 109.00 us | 32.00 us | 345.00 us | 183.00 us | 3166 | 12 | 12 | 26367 | 8 | 55.85% | 57.52% | 4 | 1 | 14787 | 3689 | 10583 | 515 | 13977 | 11698 | 11698 | 0 | 0 | 600 | 523 |
| 88 | 2.65 ms | on_target | 1.06 ms | 992.00 us | 598.00 us | 345.00 us | 36.00 us | 358.00 us | 402.00 us | 3313 | 7 | 7 | 18019 | 5 | 71.14% | 73.24% | 2 | 1 | 14476 | 3749 | 10331 | 396 | 13683 | 11207 | 11207 | 0 | 0 | 480 | 436 |
| 38 | 3.92 ms | mixed | 1.06 ms | 1.69 ms | 1.18 ms | -922.00 us | 41.00 us | -336.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.35% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 92 | 3.14 ms | aggregate_under_stage_targets | 1.05 ms | 1.20 ms | 881.00 us | -137.00 us | 49.00 us | 146.00 us | 119.00 us | 5019 | 8 | 8 | 23545 | 6 | 76.14% | 71.96% | 2 | 2 | 17707 | 5469 | 11817 | 421 | 16897 | 12728 | 12728 | 0 | 0 | 490 | 450 |
| 131 | 2.88 ms | on_target | 1.05 ms | 1.02 ms | 803.00 us | 121.00 us | 49.00 us | 326.00 us | 197.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 62.14% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 173 | 3.07 ms | aggregate_under_stage_targets | 1.05 ms | 1.15 ms | 862.00 us | -67.00 us | 50.00 us | 196.00 us | 138.00 us | 4671 | 12 | 12 | 27959 | 7 | 50.42% | 54.17% | 5 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 14 | 6.91 ms | mixed | 1.62 ms | 4.45 ms | 838.00 us | -3.91 ms | -525.00 us | -3.10 ms | 162.00 us | 2919 | 9 | 9 | 26186 | 8 | 77.14% | 73.86% | 1 | 0 | 16538 | 3396 | 12706 | 436 | 15723 | 13676 | 13676 | 0 | 0 | 534 | 477 |
| 50 | 4.70 ms | ccl_bound | 1.01 ms | 3.17 ms | 522.00 us | -1.70 ms | 89.00 us | -1.82 ms | 478.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 72.98% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 38 | 3.92 ms | mixed | 1.06 ms | 1.69 ms | 1.18 ms | -922.00 us | 41.00 us | -336.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.35% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 3.71 ms | mixed | 996.00 us | 1.57 ms | 1.14 ms | -707.00 us | 104.00 us | -224.00 us | -137.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.11% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 37 | 3.15 ms | ccl_bound | 999.00 us | 1.53 ms | 625.00 us | -151.00 us | 101.00 us | -176.00 us | 375.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.48% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 39 | 2.92 ms | on_target | 1.00 ms | 1.50 ms | 411.00 us | 82.00 us | 97.00 us | -153.00 us | 589.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.90% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 997.00 us | 1.48 ms | 753.00 us | -229.00 us | 103.00 us | -127.00 us | 247.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.47% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 31 | 3.04 ms | ccl_bound | 1.05 ms | 1.46 ms | 525.00 us | -35.00 us | 51.00 us | -110.00 us | 475.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.19% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 2.90 ms | on_target | 994.00 us | 1.44 ms | 474.00 us | 95.00 us | 106.00 us | -86.00 us | 526.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 80.80% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 46 | 3.05 ms | ccl_bound | 994.00 us | 1.44 ms | 618.00 us | -49.00 us | 106.00 us | -85.00 us | 382.00 us | 4640 | 7 | 7 | 16349 | 5 | 85.69% | 79.61% | 2 | 0 | 19906 | 5183 | 14196 | 527 | 19106 | 15316 | 15316 | 0 | 0 | 593 | 543 |
| 33 | 3.09 ms | ccl_bound | 1.03 ms | 1.42 ms | 634.00 us | -92.00 us | 67.00 us | -74.00 us | 366.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.45% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 35 | 3.04 ms | ccl_bound | 1.01 ms | 1.41 ms | 623.00 us | -43.00 us | 94.00 us | -63.00 us | 377.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.33% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 30 | 3.12 ms | ccl_bound | 1.02 ms | 1.41 ms | 692.00 us | -116.00 us | 83.00 us | -57.00 us | 308.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.29% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 32 | 2.96 ms | on_target | 1.21 ms | 1.40 ms | 339.00 us | 44.00 us | -114.00 us | -53.00 us | 661.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.54% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 27 | 3.42 ms | mixed | 995.00 us | 1.40 ms | 1.02 ms | -419.00 us | 105.00 us | -52.00 us | -22.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.80% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 34 | 3.19 ms | ccl_bound | 1.00 ms | 1.39 ms | 794.00 us | -188.00 us | 95.00 us | -38.00 us | 206.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.23% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 40 | 2.96 ms | on_target | 991.00 us | 1.38 ms | 582.00 us | 44.00 us | 109.00 us | -33.00 us | 418.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.96% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 51 | 3.08 ms | ccl_bound | 1.04 ms | 1.38 ms | 660.00 us | -80.00 us | 62.00 us | -32.00 us | 340.00 us | 5086 | 8 | 8 | 18143 | 6 | 84.70% | 77.72% | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 36 | 3.13 ms | ccl_bound | 998.00 us | 1.38 ms | 756.00 us | -135.00 us | 102.00 us | -30.00 us | 244.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.01% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 113 | 3.21 ms | ccl_bound | 1.04 ms | 1.37 ms | 796.00 us | -210.00 us | 60.00 us | -23.00 us | 204.00 us | 5440 | 8 | 8 | 23637 | 5 | 65.82% | 61.55% | 3 | 1 | 19526 | 5999 | 13027 | 500 | 18698 | 14124 | 14124 | 0 | 0 | 597 | 559 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.72 ms | roi_bound | 1.04 ms | 1.09 ms | 1.60 ms | -721.00 us | 62.00 us | 264.00 us | -596.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.52% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.36 ms | roi_bound | 1.01 ms | 1.14 ms | 1.21 ms | -360.00 us | 91.00 us | 206.00 us | -206.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.54% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.22 ms | roi_bound | 995.00 us | 1.03 ms | 1.19 ms | -219.00 us | 105.00 us | 320.00 us | -193.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 75.94% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.92 ms | mixed | 1.06 ms | 1.69 ms | 1.18 ms | -922.00 us | 41.00 us | -336.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.35% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 3.38 ms | roi_bound | 1.00 ms | 1.22 ms | 1.15 ms | -377.00 us | 96.00 us | 131.00 us | -153.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.46% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 3.71 ms | mixed | 996.00 us | 1.57 ms | 1.14 ms | -707.00 us | 104.00 us | -224.00 us | -137.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.11% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 3.16 ms | roi_bound | 999.00 us | 1.06 ms | 1.10 ms | -158.00 us | 101.00 us | 291.00 us | -99.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.69% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.29 ms | roi_bound | 999.00 us | 1.22 ms | 1.07 ms | -289.00 us | 101.00 us | 132.00 us | -71.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.28% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 3.43 ms | roi_bound | 1.07 ms | 1.30 ms | 1.06 ms | -428.00 us | 30.00 us | 50.00 us | -58.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.36% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 3.19 ms | roi_bound | 1.00 ms | 1.16 ms | 1.03 ms | -191.00 us | 98.00 us | 190.00 us | -28.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.96% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.42 ms | mixed | 995.00 us | 1.40 ms | 1.02 ms | -419.00 us | 105.00 us | -52.00 us | -22.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.80% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 2.99 ms | on_target | 1.00 ms | 1.02 ms | 970.00 us | 7.00 us | 95.00 us | 332.00 us | 30.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.70% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 191 | 3.05 ms | aggregate_under_stage_targets | 1.03 ms | 1.05 ms | 969.00 us | -52.00 us | 65.00 us | 302.00 us | 31.00 us | 3270 | 7 | 7 | 26530 | 5 | 66.61% | 67.07% | 2 | 2 | 15570 | 3835 | 11184 | 551 | 14733 | 12383 | 12383 | 0 | 0 | 648 | 565 |
| 169 | 3.31 ms | ccl_bound | 999.00 us | 1.36 ms | 954.00 us | -315.00 us | 101.00 us | -11.00 us | 46.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.97% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 153 | 3.50 ms | mask_bound | 1.26 ms | 1.28 ms | 950.00 us | -498.00 us | -165.00 us | 68.00 us | 50.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.42% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 3.20 ms | aggregate_under_stage_targets | 1.01 ms | 1.25 ms | 944.00 us | -196.00 us | 94.00 us | 104.00 us | 56.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 83.89% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 157 | 3.05 ms | aggregate_under_stage_targets | 997.00 us | 1.11 ms | 942.00 us | -50.00 us | 103.00 us | 240.00 us | 58.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 60.08% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 130 | 3.07 ms | aggregate_under_stage_targets | 1.05 ms | 1.09 ms | 934.00 us | -72.00 us | 54.00 us | 260.00 us | 66.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 63.38% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 931.00 us | -280.00 us | 94.00 us | 7.00 us | 69.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.22% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 163 | 3.03 ms | aggregate_under_stage_targets | 1.00 ms | 1.09 ms | 929.00 us | -26.00 us | 96.00 us | 258.00 us | 71.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 81.91% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.71 ms | mixed | 996.00 us | 1.57 ms | 1.14 ms | -707.00 us | 104.00 us | -224.00 us | -137.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.11% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.72 ms | roi_bound | 1.04 ms | 1.09 ms | 1.60 ms | -721.00 us | 62.00 us | 264.00 us | -596.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.52% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.29 ms | roi_bound | 999.00 us | 1.22 ms | 1.07 ms | -289.00 us | 101.00 us | 132.00 us | -71.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.28% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 931.00 us | -280.00 us | 94.00 us | 7.00 us | 69.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.22% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 3.07 ms | aggregate_under_stage_targets | 1.05 ms | 1.09 ms | 934.00 us | -72.00 us | 54.00 us | 260.00 us | 66.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 63.38% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.97 ms | on_target | 999.00 us | 1.15 ms | 827.00 us | 28.00 us | 101.00 us | 205.00 us | 173.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 57.55% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.20 ms | aggregate_under_stage_targets | 1.01 ms | 1.25 ms | 944.00 us | -196.00 us | 94.00 us | 104.00 us | 56.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 83.89% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.36 ms | roi_bound | 1.01 ms | 1.14 ms | 1.21 ms | -360.00 us | 91.00 us | 206.00 us | -206.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.54% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.88 ms | on_target | 1.05 ms | 1.02 ms | 803.00 us | 121.00 us | 49.00 us | 326.00 us | 197.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 62.14% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.22 ms | roi_bound | 995.00 us | 1.03 ms | 1.19 ms | -219.00 us | 105.00 us | 320.00 us | -193.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 75.94% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.19 ms | roi_bound | 1.00 ms | 1.16 ms | 1.03 ms | -191.00 us | 98.00 us | 190.00 us | -28.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.96% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.16 ms | roi_bound | 999.00 us | 1.06 ms | 1.10 ms | -158.00 us | 101.00 us | 291.00 us | -99.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.69% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.05 ms | aggregate_under_stage_targets | 997.00 us | 1.11 ms | 942.00 us | -50.00 us | 103.00 us | 240.00 us | 58.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 60.08% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.38 ms | roi_bound | 1.00 ms | 1.22 ms | 1.15 ms | -377.00 us | 96.00 us | 131.00 us | -153.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.46% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.43 ms | roi_bound | 1.07 ms | 1.30 ms | 1.06 ms | -428.00 us | 30.00 us | 50.00 us | -58.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.36% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.92 ms | mixed | 1.06 ms | 1.69 ms | 1.18 ms | -922.00 us | 41.00 us | -336.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.35% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.91 ms | on_target | 996.00 us | 1.05 ms | 866.00 us | 86.00 us | 104.00 us | 299.00 us | 134.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 86.02% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.99 ms | on_target | 1.00 ms | 1.02 ms | 970.00 us | 7.00 us | 95.00 us | 332.00 us | 30.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.70% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.77 ms | on_target | 998.00 us | 1.04 ms | 733.00 us | 230.00 us | 102.00 us | 312.00 us | 267.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 52.66% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.31 ms | ccl_bound | 999.00 us | 1.36 ms | 954.00 us | -315.00 us | 101.00 us | -11.00 us | 46.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.97% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.06 ms | 1.69 ms | 1.18 ms | -922.00 us | 41.00 us | -336.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.35% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.92 ms | on_target | 1.00 ms | 1.50 ms | 411.00 us | 82.00 us | 97.00 us | -153.00 us | 589.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.90% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 997.00 us | 1.48 ms | 753.00 us | -229.00 us | 103.00 us | -127.00 us | 247.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.47% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.90 ms | on_target | 994.00 us | 1.44 ms | 474.00 us | 95.00 us | 106.00 us | -86.00 us | 526.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 80.80% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.15 ms | ccl_bound | 999.00 us | 1.53 ms | 625.00 us | -151.00 us | 101.00 us | -176.00 us | 375.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.48% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 3.04 ms | ccl_bound | 1.05 ms | 1.46 ms | 525.00 us | -35.00 us | 51.00 us | -110.00 us | 475.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.19% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.31 ms | ccl_bound | 999.00 us | 1.36 ms | 954.00 us | -315.00 us | 101.00 us | -11.00 us | 46.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.97% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.12 ms | ccl_bound | 1.02 ms | 1.41 ms | 692.00 us | -116.00 us | 83.00 us | -57.00 us | 308.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.29% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.96 ms | on_target | 991.00 us | 1.38 ms | 582.00 us | 44.00 us | 109.00 us | -33.00 us | 418.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.96% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 931.00 us | -280.00 us | 94.00 us | 7.00 us | 69.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.22% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.12 ms | aggregate_under_stage_targets | 996.00 us | 1.30 ms | 817.00 us | -120.00 us | 104.00 us | 45.00 us | 183.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.46% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.96 ms | on_target | 1.21 ms | 1.40 ms | 339.00 us | 44.00 us | -114.00 us | -53.00 us | 661.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.54% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.92 ms | on_target | 1.01 ms | 1.33 ms | 566.00 us | 84.00 us | 86.00 us | 15.00 us | 434.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.54% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.96 ms | on_target | 1.04 ms | 1.29 ms | 626.00 us | 36.00 us | 58.00 us | 56.00 us | 374.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 53.83% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.42 ms | mixed | 995.00 us | 1.40 ms | 1.02 ms | -419.00 us | 105.00 us | -52.00 us | -22.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.80% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.13 ms | ccl_bound | 998.00 us | 1.38 ms | 756.00 us | -135.00 us | 102.00 us | -30.00 us | 244.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.01% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.21 ms | aggregate_under_stage_targets | 1.05 ms | 1.33 ms | 838.00 us | -215.00 us | 53.00 us | 21.00 us | 162.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.09% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.91 ms | on_target | 999.00 us | 1.32 ms | 589.00 us | 93.00 us | 101.00 us | 31.00 us | 411.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.58% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.04 ms | ccl_bound | 1.01 ms | 1.41 ms | 623.00 us | -43.00 us | 94.00 us | -63.00 us | 377.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.33% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 3.09 ms | ccl_bound | 1.03 ms | 1.42 ms | 634.00 us | -92.00 us | 67.00 us | -74.00 us | 366.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.45% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.06 ms | 1.69 ms | 1.18 ms | -922.00 us | 41.00 us | -336.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.35% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.92 ms | on_target | 1.00 ms | 1.50 ms | 411.00 us | 82.00 us | 97.00 us | -153.00 us | 589.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.90% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 997.00 us | 1.48 ms | 753.00 us | -229.00 us | 103.00 us | -127.00 us | 247.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.47% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.15 ms | ccl_bound | 999.00 us | 1.53 ms | 625.00 us | -151.00 us | 101.00 us | -176.00 us | 375.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.48% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.90 ms | on_target | 994.00 us | 1.44 ms | 474.00 us | 95.00 us | 106.00 us | -86.00 us | 526.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 80.80% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 3.04 ms | ccl_bound | 1.05 ms | 1.46 ms | 525.00 us | -35.00 us | 51.00 us | -110.00 us | 475.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.19% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.12 ms | ccl_bound | 1.02 ms | 1.41 ms | 692.00 us | -116.00 us | 83.00 us | -57.00 us | 308.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.29% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.42 ms | mixed | 995.00 us | 1.40 ms | 1.02 ms | -419.00 us | 105.00 us | -52.00 us | -22.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.80% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.04 ms | ccl_bound | 1.01 ms | 1.41 ms | 623.00 us | -43.00 us | 94.00 us | -63.00 us | 377.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.33% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.96 ms | on_target | 1.21 ms | 1.40 ms | 339.00 us | 44.00 us | -114.00 us | -53.00 us | 661.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.54% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.13 ms | ccl_bound | 998.00 us | 1.38 ms | 756.00 us | -135.00 us | 102.00 us | -30.00 us | 244.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.01% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.19 ms | ccl_bound | 1.00 ms | 1.39 ms | 794.00 us | -188.00 us | 95.00 us | -38.00 us | 206.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.23% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 3.09 ms | ccl_bound | 1.03 ms | 1.42 ms | 634.00 us | -92.00 us | 67.00 us | -74.00 us | 366.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.45% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.96 ms | on_target | 991.00 us | 1.38 ms | 582.00 us | 44.00 us | 109.00 us | -33.00 us | 418.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.96% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 931.00 us | -280.00 us | 94.00 us | 7.00 us | 69.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.22% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.31 ms | ccl_bound | 999.00 us | 1.36 ms | 954.00 us | -315.00 us | 101.00 us | -11.00 us | 46.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.97% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.92 ms | on_target | 1.01 ms | 1.33 ms | 566.00 us | 84.00 us | 86.00 us | 15.00 us | 434.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.54% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 4.70 ms | ccl_bound | 1.01 ms | 3.17 ms | 522.00 us | -1.70 ms | 89.00 us | -1.82 ms | 478.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 72.98% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.91 ms | on_target | 999.00 us | 1.32 ms | 589.00 us | 93.00 us | 101.00 us | 31.00 us | 411.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.58% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.93 ms | on_target | 1.00 ms | 1.31 ms | 612.00 us | 71.00 us | 99.00 us | 35.00 us | 388.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 69.44% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

