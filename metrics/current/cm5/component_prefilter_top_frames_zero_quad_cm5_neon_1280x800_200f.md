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
| estimated_total | 2.77 ms | 2.76 ms | 3.30 ms | 3.83 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 989.32 us | 1.07 ms | 1.64 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.14 ms | 1.12 ms | 1.39 ms | 1.67 ms |
| run_length_ccl_scan | 1.11 ms | 1.10 ms | 1.35 ms | 1.62 ms |
| run_length_ccl_finalize | 26.27 us | 25.63 us | 35.26 us | 50.37 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.27 us | 25.63 us | 35.26 us | 50.37 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 623.84 us | 603.93 us | 1.04 ms | 1.59 ms |
| roi_decode | 10.77 us | 9.59 us | 21.00 us | 52.15 us |
| roi_prefilter_candidate_decode_total | 635.01 us | 615.67 us | 1.05 ms | 1.60 ms |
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
| > 3.00 ms | 37 |
| > 3.50 ms | 2 |
| > 4.00 ms | 0 |
| real max | 3.83 ms |
| diagnostic max without single slowest frame | 3.68 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 6 |
| ccl_bound | 5 |
| roi_bound | 9 |
| mixed | 3 |
| aggregate_under_stage_targets | 14 |
| total | 37 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 6 |
| ccl | 5 |
| roi | 9 |
| mask+ccl | 1 |
| mask+roi | 0 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 14 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 38 | 3.83 ms | 994.00 us | 1.67 ms | 1.17 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.30% | 7905 |
| ccl | 38 | 3.83 ms | 994.00 us | 1.67 ms | 1.17 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.30% | 7905 |
| roi | 3 | 3.68 ms | 1.01 ms | 1.08 ms | 1.59 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.72% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | 1.67 ms | 1.17 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | 1.67 ms | 1.17 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.68 ms | 1.08 ms | 1.59 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.68 ms | 1.01 ms | 1.08 ms | 1.59 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.72% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.36 ms | 1.02 ms | 1.14 ms | 1.21 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 41.74% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.23 ms | 995.00 us | 1.04 ms | 1.19 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 76.29% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.12 ms | 989.00 us | 1.04 ms | 1.09 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 66.94% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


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
| 1 | 389.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.46% | 31.60% |
| 2 | 339.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.32% | 25.59% |
| 3 | 113.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.10% | 7.12% |
| 4 | 89.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.59% | 5.47% |
| 5 | 86.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.40% | 5.21% |
| 6 | 64.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.02% | 4.01% |
| 7 | 61.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.83% | 4.05% |
| 8 | 59.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.71% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 71.82 ms | 81.56% | 367 | 16.23 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 88.05 ms | 64.00 us | 28 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 9.96 ms | 62.89% | 72 | 5.88 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 15.83 ms | 118.00 us | 20 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.31 ms | 71.07% | 2 | 942.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.26 ms | 407.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 485.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 432.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.51% | 1.09% |
| 3 | 414.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 1.58% |
| 4 | 389.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.04% |
| 5 | 360.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.47% |
| 6 | 339.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 2.87% |
| 7 | 339.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.27% |
| 8 | 309.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.36% | 3.64% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.68 ms | 1.59 ms | 1.36 ms | 85.72% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 3.83 ms | 1.17 ms | 983.00 us | 84.30% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 3.23 ms | 1.19 ms | 911.00 us | 76.29% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 3.32 ms | 1.05 ms | 885.00 us | 83.96% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 27 | 3.41 ms | 1.04 ms | 849.00 us | 81.55% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 6 | 20 | 3.33 ms | 1.12 ms | 828.00 us | 73.73% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 7 | 121 | 3.40 ms | 1.12 ms | 821.00 us | 73.17% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 8 | 117 | 3.30 ms | 1.08 ms | 818.00 us | 75.81% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 116 | 3.44 ms | 951.00 us | 799.00 us | 84.01% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 163 | 3.01 ms | 929.00 us | 764.00 us | 82.23% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 11 | 150 | 2.96 ms | 967.00 us | 745.00 us | 77.04% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |
| 12 | 7 | 2.87 ms | 862.00 us | 745.00 us | 86.42% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.36 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 983.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 911.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 885.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 27 | 849.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 6 | 20 | 828.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 7 | 121 | 821.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 8 | 117 | 818.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.62 ms | 213.00 us | 83.00 us | 491.00 us |
| 4-7 | 125 | 672 | 1751330 | 53.65 ms | 429.00 us | 79.00 us | 821.00 us |
| 8-11 | 29 | 259 | 639834 | 19.97 ms | 688.00 us | 77.00 us | 1.36 ms |
| 12+ | 1 | 12 | 26041 | 849.00 us | 849.00 us | 70.00 us | 849.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 39.95 us | 36.00 us | 68.00 us | 244.00 us | 42.27 ms |
| background_clear | 1 ns | 0 ns | 0 ns | 2.00 us | 2.00 us |
| background_scan | 39.62 us | 35.00 us | 68.00 us | 243.00 us | 41.92 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 32.78 us | 30.00 us | 53.00 us | 227.00 us | 34.68 ms |
| quad_filter | 2.96 us | 3.00 us | 5.00 us | 15.00 us | 3.14 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2872 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 169 | 3.25 ms | 245.00 us | 993.00 us | 1.33 ms | 921.00 us | 107.00 us | 21.00 us | 79.00 us | 20835 | 12 | 29067 |
| 124 | 3.24 ms | 239.00 us | 982.00 us | 1.33 ms | 928.00 us | 118.00 us | 22.00 us | 72.00 us | 20882 | 8 | 44015 |
| 153 | 3.13 ms | 130.00 us | 977.00 us | 1.20 ms | 951.00 us | 123.00 us | 149.00 us | 49.00 us | 18634 | 11 | 28666 |
| 168 | 3.12 ms | 120.00 us | 1.01 ms | 1.30 ms | 817.00 us | 94.00 us | 53.00 us | 183.00 us | 20310 | 10 | 25278 |
| 173 | 3.12 ms | 117.00 us | 1.07 ms | 1.16 ms | 893.00 us | 33.00 us | 194.00 us | 107.00 us | 17435 | 12 | 27959 |
| 155 | 3.10 ms | 101.00 us | 1.02 ms | 1.22 ms | 856.00 us | 79.00 us | 127.00 us | 144.00 us | 18632 | 10 | 27279 |
| 45 | 3.09 ms | 92.00 us | 993.00 us | 1.25 ms | 851.00 us | 107.00 us | 103.00 us | 149.00 us | 19890 | 11 | 24303 |
| 157 | 3.06 ms | 62.00 us | 1.01 ms | 1.11 ms | 940.00 us | 87.00 us | 242.00 us | 60.00 us | 16723 | 12 | 34474 |
| 171 | 3.06 ms | 60.00 us | 982.00 us | 1.26 ms | 815.00 us | 118.00 us | 88.00 us | 185.00 us | 19474 | 9 | 23900 |
| 163 | 3.01 ms | 14.00 us | 983.00 us | 1.10 ms | 929.00 us | 117.00 us | 250.00 us | 71.00 us | 16354 | 10 | 28709 |
| 18 | 3.01 ms | 10.00 us | 1.04 ms | 1.17 ms | 799.00 us | 62.00 us | 179.00 us | 201.00 us | 18475 | 9 | 25843 |
| 19 | 3.01 ms | 9.00 us | 991.00 us | 1.20 ms | 819.00 us | 109.00 us | 152.00 us | 181.00 us | 19270 | 9 | 26825 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 4 | 216.27 | 830 |
| mask_excess_over_stage_target_us | 0 | 44.57 | 537 |
| ccl_excess_over_stage_target_us | 0 | 22.65 | 319 |
| roi_excess_over_stage_target_us | 0 | 45.86 | 590 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 12 |
| ccl | 12 |
| roi | 13 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 994.00 us | 1.67 ms | 1.17 ms | -830.00 us | 106.00 us | -319.00 us | -166.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.30% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.68 ms | roi_bound | 1.01 ms | 1.08 ms | 1.59 ms | -682.00 us | 86.00 us | 273.00 us | -590.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.72% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 116 | 3.44 ms | mask_bound | 1.18 ms | 1.31 ms | 951.00 us | -444.00 us | -78.00 us | 35.00 us | 49.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.01% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 27 | 3.41 ms | mixed | 985.00 us | 1.39 ms | 1.04 ms | -413.00 us | 115.00 us | -37.00 us | -41.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.55% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 156 | 3.41 ms | mask_bound | 1.48 ms | 1.15 ms | 776.00 us | -409.00 us | -382.00 us | 200.00 us | 224.00 us | 4680 | 9 | 9 | 21287 | 8 | 87.82% | 78.73% | 1 | 0 | 17489 | 5256 | 11679 | 554 | 16661 | 12874 | 12874 | 0 | 0 | 641 | 576 |
| 121 | 3.40 ms | roi_bound | 989.00 us | 1.29 ms | 1.12 ms | -399.00 us | 111.00 us | 63.00 us | -122.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.17% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 161 | 3.36 ms | roi_bound | 1.02 ms | 1.14 ms | 1.21 ms | -362.00 us | 81.00 us | 213.00 us | -205.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.74% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 3.33 ms | roi_bound | 985.00 us | 1.22 ms | 1.12 ms | -327.00 us | 115.00 us | 132.00 us | -123.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.73% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.32 ms | roi_bound | 979.00 us | 1.28 ms | 1.05 ms | -319.00 us | 121.00 us | 65.00 us | -54.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.96% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 117 | 3.30 ms | roi_bound | 994.00 us | 1.23 ms | 1.08 ms | -303.00 us | 106.00 us | 121.00 us | -79.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 75.81% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 993.00 us | 1.33 ms | 921.00 us | -245.00 us | 107.00 us | 21.00 us | 79.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.56% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 124 | 3.24 ms | aggregate_under_stage_targets | 982.00 us | 1.33 ms | 928.00 us | -239.00 us | 118.00 us | 22.00 us | 72.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.18% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 199 | 3.23 ms | roi_bound | 995.00 us | 1.04 ms | 1.19 ms | -229.00 us | 105.00 us | 311.00 us | -194.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.29% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 0 | 3.23 ms | mask_bound | 1.25 ms | 1.19 ms | 783.00 us | -228.00 us | -151.00 us | 157.00 us | 217.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.69% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 28 | 3.23 ms | ccl_bound | 989.00 us | 1.48 ms | 754.00 us | -225.00 us | 111.00 us | -132.00 us | 246.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.63% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 54 | 3.22 ms | mask_bound | 1.32 ms | 1.29 ms | 614.00 us | -224.00 us | -221.00 us | 62.00 us | 386.00 us | 5330 | 7 | 7 | 17320 | 7 | 100.00% | 88.27% | 0 | 0 | 19816 | 5862 | 13480 | 474 | 19009 | 14525 | 14525 | 0 | 0 | 571 | 532 |
| 35 | 3.21 ms | mixed | 1.13 ms | 1.45 ms | 632.00 us | -214.00 us | -27.00 us | -104.00 us | 368.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 77.84% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 160 | 3.21 ms | roi_bound | 1.03 ms | 1.16 ms | 1.03 ms | -212.00 us | 73.00 us | 195.00 us | -28.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.06% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 34 | 3.19 ms | ccl_bound | 1.02 ms | 1.37 ms | 800.00 us | -195.00 us | 78.00 us | -22.00 us | 200.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.75% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 36 | 3.19 ms | ccl_bound | 1.00 ms | 1.41 ms | 770.00 us | -187.00 us | 98.00 us | -64.00 us | 230.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.29% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 72 | 3.15 ms | mask_bound | 1.64 ms | 1.03 ms | 475.00 us | -147.00 us | -537.00 us | 316.00 us | 525.00 us | 3794 | 7 | 7 | 13922 | 5 | 70.20% | 68.00% | 2 | 1 | 15065 | 4215 | 10437 | 413 | 14234 | 11316 | 11316 | 0 | 0 | 466 | 421 |
| 156 | 3.41 ms | mask_bound | 1.48 ms | 1.15 ms | 776.00 us | -409.00 us | -382.00 us | 200.00 us | 224.00 us | 4680 | 9 | 9 | 21287 | 8 | 87.82% | 78.73% | 1 | 0 | 17489 | 5256 | 11679 | 554 | 16661 | 12874 | 12874 | 0 | 0 | 641 | 576 |
| 74 | 3.15 ms | mask_bound | 1.35 ms | 1.02 ms | 773.00 us | -149.00 us | -253.00 us | 327.00 us | 227.00 us | 3538 | 10 | 9 | 22669 | 7 | 81.31% | 76.71% | 2 | 0 | 14928 | 4004 | 10487 | 437 | 14112 | 11432 | 11432 | 0 | 0 | 508 | 466 |
| 54 | 3.22 ms | mask_bound | 1.32 ms | 1.29 ms | 614.00 us | -224.00 us | -221.00 us | 62.00 us | 386.00 us | 5330 | 7 | 7 | 17320 | 7 | 100.00% | 88.27% | 0 | 0 | 19816 | 5862 | 13480 | 474 | 19009 | 14525 | 14525 | 0 | 0 | 571 | 532 |
| 0 | 3.23 ms | mask_bound | 1.25 ms | 1.19 ms | 783.00 us | -228.00 us | -151.00 us | 157.00 us | 217.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.69% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 116 | 3.44 ms | mask_bound | 1.18 ms | 1.31 ms | 951.00 us | -444.00 us | -78.00 us | 35.00 us | 49.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.01% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 16 | 2.83 ms | on_target | 1.14 ms | 1.09 ms | 596.00 us | 171.00 us | -44.00 us | 261.00 us | 404.00 us | 3090 | 8 | 8 | 17698 | 8 | 100.00% | 86.40% | 0 | 0 | 16747 | 3600 | 12711 | 436 | 15931 | 13683 | 13683 | 0 | 0 | 536 | 510 |
| 35 | 3.21 ms | mixed | 1.13 ms | 1.45 ms | 632.00 us | -214.00 us | -27.00 us | -104.00 us | 368.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 77.84% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 194 | 2.59 ms | on_target | 1.08 ms | 1.08 ms | 416.00 us | 413.00 us | 15.00 us | 265.00 us | 584.00 us | 3853 | 5 | 5 | 15395 | 3 | 38.07% | 53.12% | 2 | 2 | 16914 | 4426 | 11932 | 556 | 16090 | 13145 | 13145 | 0 | 0 | 657 | 573 |
| 173 | 3.12 ms | aggregate_under_stage_targets | 1.07 ms | 1.16 ms | 893.00 us | -117.00 us | 33.00 us | 194.00 us | 107.00 us | 4671 | 12 | 12 | 27959 | 7 | 50.42% | 54.98% | 5 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |
| 118 | 2.74 ms | on_target | 1.06 ms | 1.35 ms | 333.00 us | 258.00 us | 41.00 us | 1.00 us | 667.00 us | 5604 | 4 | 4 | 10818 | 3 | 67.82% | 68.16% | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 52 | 2.72 ms | on_target | 1.05 ms | 1.28 ms | 383.00 us | 279.00 us | 45.00 us | 68.00 us | 617.00 us | 5111 | 6 | 6 | 10659 | 3 | 57.51% | 55.35% | 3 | 0 | 19970 | 5638 | 13860 | 472 | 19176 | 14902 | 14902 | 0 | 0 | 570 | 527 |
| 95 | 2.87 ms | on_target | 1.05 ms | 1.19 ms | 624.00 us | 133.00 us | 49.00 us | 160.00 us | 376.00 us | 4777 | 9 | 9 | 20419 | 6 | 58.74% | 59.29% | 3 | 2 | 16662 | 5227 | 11007 | 428 | 15841 | 11924 | 11924 | 0 | 0 | 489 | 450 |
| 53 | 2.96 ms | on_target | 1.05 ms | 1.30 ms | 611.00 us | 36.00 us | 50.00 us | 48.00 us | 389.00 us | 5421 | 8 | 8 | 16169 | 7 | 90.36% | 81.50% | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 136 | 2.40 ms | on_target | 1.04 ms | 896.00 us | 457.00 us | 602.00 us | 56.00 us | 454.00 us | 543.00 us | 2593 | 6 | 6 | 15262 | 3 | 44.29% | 52.29% | 3 | 2 | 13254 | 3042 | 9760 | 452 | 12443 | 10722 | 10722 | 0 | 0 | 510 | 449 |
| 120 | 2.97 ms | on_target | 1.04 ms | 1.33 ms | 598.00 us | 27.00 us | 57.00 us | 19.00 us | 402.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.28% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 94 | 2.80 ms | on_target | 1.04 ms | 1.17 ms | 585.00 us | 204.00 us | 59.00 us | 182.00 us | 415.00 us | 5112 | 7 | 7 | 17698 | 5 | 67.66% | 69.74% | 2 | 2 | 17680 | 5571 | 11674 | 435 | 16868 | 12616 | 12616 | 0 | 0 | 507 | 459 |
| 18 | 3.01 ms | aggregate_under_stage_targets | 1.04 ms | 1.17 ms | 799.00 us | -10.00 us | 62.00 us | 179.00 us | 201.00 us | 3879 | 9 | 9 | 25843 | 7 | 75.66% | 70.96% | 2 | 0 | 18475 | 4370 | 13650 | 455 | 17651 | 14647 | 14647 | 0 | 0 | 542 | 491 |
| 44 | 2.89 ms | on_target | 1.04 ms | 1.18 ms | 674.00 us | 108.00 us | 64.00 us | 168.00 us | 326.00 us | 4328 | 7 | 7 | 18036 | 7 | 100.00% | 88.57% | 0 | 0 | 18720 | 4818 | 13443 | 459 | 17903 | 14431 | 14431 | 0 | 0 | 529 | 490 |
| 25 | 2.80 ms | on_target | 1.03 ms | 1.18 ms | 584.00 us | 203.00 us | 65.00 us | 173.00 us | 416.00 us | 4115 | 7 | 7 | 16315 | 5 | 84.81% | 78.25% | 2 | 0 | 18833 | 4692 | 13629 | 512 | 18007 | 14770 | 14770 | 0 | 0 | 629 | 577 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 994.00 us | 1.67 ms | 1.17 ms | -830.00 us | 106.00 us | -319.00 us | -166.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.30% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.90 ms | on_target | 993.00 us | 1.50 ms | 413.00 us | 96.00 us | 107.00 us | -147.00 us | 587.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 67.07% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 989.00 us | 1.48 ms | 754.00 us | -225.00 us | 111.00 us | -132.00 us | 246.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.63% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.10 ms | ccl_bound | 1.01 ms | 1.46 ms | 626.00 us | -97.00 us | 94.00 us | -114.00 us | 374.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.67% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 35 | 3.21 ms | mixed | 1.13 ms | 1.45 ms | 632.00 us | -214.00 us | -27.00 us | -104.00 us | 368.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 77.84% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 29 | 2.90 ms | on_target | 990.00 us | 1.42 ms | 486.00 us | 101.00 us | 110.00 us | -72.00 us | 514.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.68% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.93 ms | on_target | 986.00 us | 1.42 ms | 519.00 us | 72.00 us | 114.00 us | -72.00 us | 481.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.53% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 36 | 3.19 ms | ccl_bound | 1.00 ms | 1.41 ms | 770.00 us | -187.00 us | 98.00 us | -64.00 us | 230.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.29% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 30 | 3.08 ms | ccl_bound | 988.00 us | 1.40 ms | 690.00 us | -75.00 us | 112.00 us | -46.00 us | 310.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.69% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.41 ms | mixed | 985.00 us | 1.39 ms | 1.04 ms | -413.00 us | 115.00 us | -37.00 us | -41.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.55% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 32 | 2.71 ms | on_target | 1.01 ms | 1.38 ms | 322.00 us | 287.00 us | 90.00 us | -30.00 us | 678.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.88% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 40 | 2.94 ms | on_target | 986.00 us | 1.38 ms | 570.00 us | 63.00 us | 114.00 us | -30.00 us | 430.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.17% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 34 | 3.19 ms | ccl_bound | 1.02 ms | 1.37 ms | 800.00 us | -195.00 us | 78.00 us | -22.00 us | 200.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.75% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.92 ms | on_target | 983.00 us | 1.37 ms | 562.00 us | 82.00 us | 117.00 us | -21.00 us | 438.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.03% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 118 | 2.74 ms | on_target | 1.06 ms | 1.35 ms | 333.00 us | 258.00 us | 41.00 us | 1.00 us | 667.00 us | 5604 | 4 | 4 | 10818 | 3 | 67.82% | 68.16% | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 120 | 2.97 ms | on_target | 1.04 ms | 1.33 ms | 598.00 us | 27.00 us | 57.00 us | 19.00 us | 402.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.28% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 993.00 us | 1.33 ms | 921.00 us | -245.00 us | 107.00 us | 21.00 us | 79.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.56% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 124 | 3.24 ms | aggregate_under_stage_targets | 982.00 us | 1.33 ms | 928.00 us | -239.00 us | 118.00 us | 22.00 us | 72.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.18% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 123 | 2.88 ms | on_target | 986.00 us | 1.32 ms | 569.00 us | 121.00 us | 114.00 us | 27.00 us | 431.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.40% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 116 | 3.44 ms | mask_bound | 1.18 ms | 1.31 ms | 951.00 us | -444.00 us | -78.00 us | 35.00 us | 49.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.01% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.68 ms | roi_bound | 1.01 ms | 1.08 ms | 1.59 ms | -682.00 us | 86.00 us | 273.00 us | -590.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.72% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.36 ms | roi_bound | 1.02 ms | 1.14 ms | 1.21 ms | -362.00 us | 81.00 us | 213.00 us | -205.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.74% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.23 ms | roi_bound | 995.00 us | 1.04 ms | 1.19 ms | -229.00 us | 105.00 us | 311.00 us | -194.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.29% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.83 ms | mixed | 994.00 us | 1.67 ms | 1.17 ms | -830.00 us | 106.00 us | -319.00 us | -166.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.30% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 3.33 ms | roi_bound | 985.00 us | 1.22 ms | 1.12 ms | -327.00 us | 115.00 us | 132.00 us | -123.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.73% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 3.40 ms | roi_bound | 989.00 us | 1.29 ms | 1.12 ms | -399.00 us | 111.00 us | 63.00 us | -122.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.17% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 3.12 ms | roi_bound | 989.00 us | 1.04 ms | 1.09 ms | -124.00 us | 111.00 us | 312.00 us | -95.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.94% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.30 ms | roi_bound | 994.00 us | 1.23 ms | 1.08 ms | -303.00 us | 106.00 us | 121.00 us | -79.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 75.81% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 3.32 ms | roi_bound | 979.00 us | 1.28 ms | 1.05 ms | -319.00 us | 121.00 us | 65.00 us | -54.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.96% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 3.41 ms | mixed | 985.00 us | 1.39 ms | 1.04 ms | -413.00 us | 115.00 us | -37.00 us | -41.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.55% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 160 | 3.21 ms | roi_bound | 1.03 ms | 1.16 ms | 1.03 ms | -212.00 us | 73.00 us | 195.00 us | -28.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.06% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 150 | 2.96 ms | on_target | 991.00 us | 998.00 us | 967.00 us | 44.00 us | 109.00 us | 352.00 us | 33.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.04% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 116 | 3.44 ms | mask_bound | 1.18 ms | 1.31 ms | 951.00 us | -444.00 us | -78.00 us | 35.00 us | 49.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.01% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 3.13 ms | aggregate_under_stage_targets | 977.00 us | 1.20 ms | 951.00 us | -130.00 us | 123.00 us | 149.00 us | 49.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.03% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 157 | 3.06 ms | aggregate_under_stage_targets | 1.01 ms | 1.11 ms | 940.00 us | -62.00 us | 87.00 us | 242.00 us | 60.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.36% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 163 | 3.01 ms | aggregate_under_stage_targets | 983.00 us | 1.10 ms | 929.00 us | -14.00 us | 117.00 us | 250.00 us | 71.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 82.23% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 124 | 3.24 ms | aggregate_under_stage_targets | 982.00 us | 1.33 ms | 928.00 us | -239.00 us | 118.00 us | 22.00 us | 72.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.18% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 993.00 us | 1.33 ms | 921.00 us | -245.00 us | 107.00 us | 21.00 us | 79.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.56% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 130 | 2.95 ms | on_target | 977.00 us | 1.06 ms | 910.00 us | 51.00 us | 123.00 us | 289.00 us | 90.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 65.16% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 77 | 2.87 ms | on_target | 988.00 us | 975.00 us | 909.00 us | 126.00 us | 112.00 us | 375.00 us | 91.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 78.76% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.40 ms | roi_bound | 989.00 us | 1.29 ms | 1.12 ms | -399.00 us | 111.00 us | 63.00 us | -122.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.17% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.68 ms | roi_bound | 1.01 ms | 1.08 ms | 1.59 ms | -682.00 us | 86.00 us | 273.00 us | -590.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.72% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.30 ms | roi_bound | 994.00 us | 1.23 ms | 1.08 ms | -303.00 us | 106.00 us | 121.00 us | -79.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 75.81% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.24 ms | aggregate_under_stage_targets | 982.00 us | 1.33 ms | 928.00 us | -239.00 us | 118.00 us | 22.00 us | 72.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.18% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.95 ms | on_target | 977.00 us | 1.06 ms | 910.00 us | 51.00 us | 123.00 us | 289.00 us | 90.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 65.16% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.95 ms | on_target | 992.00 us | 1.13 ms | 826.00 us | 48.00 us | 108.00 us | 217.00 us | 174.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 57.50% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.44 ms | mask_bound | 1.18 ms | 1.31 ms | 951.00 us | -444.00 us | -78.00 us | 35.00 us | 49.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.01% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.36 ms | roi_bound | 1.02 ms | 1.14 ms | 1.21 ms | -362.00 us | 81.00 us | 213.00 us | -205.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.74% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.79 ms | on_target | 995.00 us | 1.01 ms | 781.00 us | 214.00 us | 105.00 us | 341.00 us | 219.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 62.86% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.23 ms | roi_bound | 995.00 us | 1.04 ms | 1.19 ms | -229.00 us | 105.00 us | 311.00 us | -194.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.29% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.21 ms | roi_bound | 1.03 ms | 1.16 ms | 1.03 ms | -212.00 us | 73.00 us | 195.00 us | -28.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.06% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.12 ms | roi_bound | 989.00 us | 1.04 ms | 1.09 ms | -124.00 us | 111.00 us | 312.00 us | -95.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.94% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.06 ms | aggregate_under_stage_targets | 1.01 ms | 1.11 ms | 940.00 us | -62.00 us | 87.00 us | 242.00 us | 60.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.36% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.33 ms | roi_bound | 985.00 us | 1.22 ms | 1.12 ms | -327.00 us | 115.00 us | 132.00 us | -123.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.73% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.32 ms | roi_bound | 979.00 us | 1.28 ms | 1.05 ms | -319.00 us | 121.00 us | 65.00 us | -54.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.96% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.83 ms | mixed | 994.00 us | 1.67 ms | 1.17 ms | -830.00 us | 106.00 us | -319.00 us | -166.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.30% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.87 ms | on_target | 976.00 us | 1.03 ms | 862.00 us | 131.00 us | 124.00 us | 320.00 us | 138.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 86.42% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.96 ms | on_target | 991.00 us | 998.00 us | 967.00 us | 44.00 us | 109.00 us | 352.00 us | 33.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.04% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.77 ms | on_target | 992.00 us | 1.03 ms | 746.00 us | 230.00 us | 108.00 us | 320.00 us | 254.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 52.14% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 993.00 us | 1.33 ms | 921.00 us | -245.00 us | 107.00 us | 21.00 us | 79.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.56% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 994.00 us | 1.67 ms | 1.17 ms | -830.00 us | 106.00 us | -319.00 us | -166.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.30% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.90 ms | on_target | 993.00 us | 1.50 ms | 413.00 us | 96.00 us | 107.00 us | -147.00 us | 587.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 67.07% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 989.00 us | 1.48 ms | 754.00 us | -225.00 us | 111.00 us | -132.00 us | 246.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.63% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.90 ms | on_target | 990.00 us | 1.42 ms | 486.00 us | 101.00 us | 110.00 us | -72.00 us | 514.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.68% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.10 ms | ccl_bound | 1.01 ms | 1.46 ms | 626.00 us | -97.00 us | 94.00 us | -114.00 us | 374.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.67% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.93 ms | on_target | 986.00 us | 1.42 ms | 519.00 us | 72.00 us | 114.00 us | -72.00 us | 481.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.53% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 993.00 us | 1.33 ms | 921.00 us | -245.00 us | 107.00 us | 21.00 us | 79.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.56% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.08 ms | ccl_bound | 988.00 us | 1.40 ms | 690.00 us | -75.00 us | 112.00 us | -46.00 us | 310.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.69% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.94 ms | on_target | 986.00 us | 1.38 ms | 570.00 us | 63.00 us | 114.00 us | -30.00 us | 430.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.17% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.24 ms | aggregate_under_stage_targets | 982.00 us | 1.33 ms | 928.00 us | -239.00 us | 118.00 us | 22.00 us | 72.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.18% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.12 ms | aggregate_under_stage_targets | 1.01 ms | 1.30 ms | 817.00 us | -120.00 us | 94.00 us | 53.00 us | 183.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.58% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.71 ms | on_target | 1.01 ms | 1.38 ms | 322.00 us | 287.00 us | 90.00 us | -30.00 us | 678.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.88% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.88 ms | on_target | 986.00 us | 1.32 ms | 569.00 us | 121.00 us | 114.00 us | 27.00 us | 431.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.40% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.88 ms | on_target | 982.00 us | 1.29 ms | 612.00 us | 115.00 us | 118.00 us | 60.00 us | 388.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 54.73% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.41 ms | mixed | 985.00 us | 1.39 ms | 1.04 ms | -413.00 us | 115.00 us | -37.00 us | -41.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.55% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.19 ms | ccl_bound | 1.00 ms | 1.41 ms | 770.00 us | -187.00 us | 98.00 us | -64.00 us | 230.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.29% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.06 ms | aggregate_under_stage_targets | 982.00 us | 1.26 ms | 815.00 us | -60.00 us | 118.00 us | 88.00 us | 185.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.93% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.97 ms | on_target | 1.04 ms | 1.33 ms | 598.00 us | 27.00 us | 57.00 us | 19.00 us | 402.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.28% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.21 ms | mixed | 1.13 ms | 1.45 ms | 632.00 us | -214.00 us | -27.00 us | -104.00 us | 368.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 77.84% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.92 ms | on_target | 983.00 us | 1.37 ms | 562.00 us | 82.00 us | 117.00 us | -21.00 us | 438.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.03% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 994.00 us | 1.67 ms | 1.17 ms | -830.00 us | 106.00 us | -319.00 us | -166.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.30% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.90 ms | on_target | 993.00 us | 1.50 ms | 413.00 us | 96.00 us | 107.00 us | -147.00 us | 587.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 67.07% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 989.00 us | 1.48 ms | 754.00 us | -225.00 us | 111.00 us | -132.00 us | 246.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.63% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.10 ms | ccl_bound | 1.01 ms | 1.46 ms | 626.00 us | -97.00 us | 94.00 us | -114.00 us | 374.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.67% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.90 ms | on_target | 990.00 us | 1.42 ms | 486.00 us | 101.00 us | 110.00 us | -72.00 us | 514.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.68% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.93 ms | on_target | 986.00 us | 1.42 ms | 519.00 us | 72.00 us | 114.00 us | -72.00 us | 481.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.53% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.08 ms | ccl_bound | 988.00 us | 1.40 ms | 690.00 us | -75.00 us | 112.00 us | -46.00 us | 310.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.69% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.41 ms | mixed | 985.00 us | 1.39 ms | 1.04 ms | -413.00 us | 115.00 us | -37.00 us | -41.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.55% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.21 ms | mixed | 1.13 ms | 1.45 ms | 632.00 us | -214.00 us | -27.00 us | -104.00 us | 368.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 77.84% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.71 ms | on_target | 1.01 ms | 1.38 ms | 322.00 us | 287.00 us | 90.00 us | -30.00 us | 678.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.88% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.19 ms | ccl_bound | 1.00 ms | 1.41 ms | 770.00 us | -187.00 us | 98.00 us | -64.00 us | 230.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.29% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.19 ms | ccl_bound | 1.02 ms | 1.37 ms | 800.00 us | -195.00 us | 78.00 us | -22.00 us | 200.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.75% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.92 ms | on_target | 983.00 us | 1.37 ms | 562.00 us | 82.00 us | 117.00 us | -21.00 us | 438.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.03% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.94 ms | on_target | 986.00 us | 1.38 ms | 570.00 us | 63.00 us | 114.00 us | -30.00 us | 430.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.17% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.24 ms | aggregate_under_stage_targets | 982.00 us | 1.33 ms | 928.00 us | -239.00 us | 118.00 us | 22.00 us | 72.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.18% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 993.00 us | 1.33 ms | 921.00 us | -245.00 us | 107.00 us | 21.00 us | 79.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.56% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.88 ms | on_target | 986.00 us | 1.32 ms | 569.00 us | 121.00 us | 114.00 us | 27.00 us | 431.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.40% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.77 ms | on_target | 982.00 us | 1.30 ms | 495.00 us | 226.00 us | 118.00 us | 54.00 us | 505.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.74% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.97 ms | on_target | 1.04 ms | 1.33 ms | 598.00 us | 27.00 us | 57.00 us | 19.00 us | 402.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.28% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.86 ms | on_target | 979.00 us | 1.28 ms | 592.00 us | 142.00 us | 121.00 us | 65.00 us | 408.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 70.77% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

