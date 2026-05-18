# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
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
| estimated_total | 971.55 us | 968.22 us | 1.18 ms | 1.51 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 262.89 us | 258.00 us | 281.07 us | 623.94 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 447.58 us | 442.44 us | 558.33 us | 658.08 us |
| run_length_ccl_scan | 432.17 us | 427.84 us | 538.43 us | 634.44 us |
| run_length_ccl_finalize | 15.04 us | 14.52 us | 21.81 us | 26.12 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 15.04 us | 14.52 us | 21.81 us | 26.12 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 261.08 us | 252.19 us | 427.89 us | 689.88 us |
| roi_decode | 3.94 us | 3.54 us | 7.78 us | 13.21 us |
| roi_prefilter_candidate_decode_total | 265.15 us | 255.82 us | 437.68 us | 693.42 us |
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
| > 2.50 ms | 0 |
| > 3.00 ms | 0 |
| > 3.50 ms | 0 |
| > 4.00 ms | 0 |
| real max | 1.51 ms |
| diagnostic max without single slowest frame | 1.40 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 0 |
| ccl_bound | 0 |
| roi_bound | 0 |
| mixed | 0 |
| aggregate_under_stage_targets | 0 |
| total | 0 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 0 |
| ccl | 0 |
| roi | 0 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 0 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 0 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 0 | 1.51 ms | 623.00 us | 517.00 us | 368.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 66.57% | 3389 |
| ccl | 38 | 1.40 ms | 263.00 us | 658.00 us | 481.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 81.28% | 7905 |
| roi | 3 | 1.37 ms | 255.00 us | 421.00 us | 689.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 83.16% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.51 ms | 517.00 us | 368.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.40 ms | 658.00 us | 481.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.37 ms | 421.00 us | 689.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.37 ms | 255.00 us | 421.00 us | 689.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 83.16% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 199 | 1.18 ms | 258.00 us | 417.00 us | 501.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 73.25% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 161 | 1.21 ms | 258.00 us | 453.00 us | 499.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 39.67% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 13 | 1.14 ms | 266.00 us | 410.00 us | 468.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 63.24% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 163 | 1.13 ms | 249.00 us | 422.00 us | 454.00 us | 10 | 28709 | 10 | 28709 | 2870 | 7242 | 9 | 92.00% | 79.73% | 1 | 4382 | 16354 | 30.24% | 66.46% | 3.28% |
| 150 | 1.02 ms | 248.00 us | 379.00 us | 392.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 72.95% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 689.00 us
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
- roi_time: 689.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 164.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 23.80% | 31.60% |
| 2 | 150.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.77% | 25.59% |
| 3 | 46.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.67% | 7.12% |
| 4 | 36.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.22% | 5.47% |
| 5 | 36.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.22% | 5.21% |
| 6 | 26.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.77% | 4.01% |
| 7 | 25.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.62% | 4.05% |
| 8 | 24.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.48% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 28.81 ms | 81.98% | 367 | 6.33 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 35.14 ms | 25.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.99 ms | 64.07% | 72 | 2.24 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 6.23 ms | 46.00 us | 8 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 933.00 us | 71.43% | 2 | 373.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.31 ms | 163.00 us | 6 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 193.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 188.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.55% | 1.12% |
| 3 | 164.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.48% | 1.61% |
| 4 | 161.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.47% | 2.09% |
| 5 | 150.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.44% | 2.53% |
| 6 | 149.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.44% | 2.97% |
| 7 | 134.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.39% | 3.37% |
| 8 | 133.00 us | 7790 | 1659 | 21.29% | 437 | 1758 | 0 | 82 | 0.39% | 3.77% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.37 ms | 689.00 us | 573.00 us | 83.16% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 1.40 ms | 481.00 us | 391.00 us | 81.28% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 1.18 ms | 501.00 us | 367.00 us | 73.25% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 163 | 1.13 ms | 454.00 us | 362.00 us | 79.73% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 5 | 20 | 1.22 ms | 472.00 us | 335.00 us | 70.97% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 6 | 49 | 1.19 ms | 419.00 us | 335.00 us | 79.95% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 7 | 116 | 1.17 ms | 421.00 us | 332.00 us | 78.85% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 8 | 117 | 1.16 ms | 451.00 us | 328.00 us | 72.72% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 121 | 1.23 ms | 467.00 us | 320.00 us | 68.52% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 10 | 27 | 1.19 ms | 411.00 us | 320.00 us | 77.85% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 11 | 7 | 1.03 ms | 362.00 us | 298.00 us | 82.32% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |
| 12 | 13 | 1.14 ms | 468.00 us | 296.00 us | 63.24% | 27412 | 77.38% | 7 | 9 | 35425 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 573.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 391.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 367.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 163 | 362.00 us | 9 | 26413 | 8 | 1 | 0 | small |
| 5 | 20 | 335.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 6 | 49 | 335.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 7 | 116 | 332.00 us | 6 | 40701 | 5 | 0 | 1 | small |
| 8 | 117 | 328.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.88 ms | 86.00 us | 33.00 us | 200.00 us |
| 4-7 | 125 | 672 | 1751330 | 21.50 ms | 172.00 us | 31.00 us | 332.00 us |
| 8-11 | 29 | 259 | 639834 | 8.03 ms | 276.00 us | 30.00 us | 573.00 us |
| 12+ | 1 | 12 | 26041 | 320.00 us | 320.00 us | 26.00 us | 320.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 14.16 us | 13.00 us | 25.00 us | 94.00 us | 14.99 ms |
| background_clear | 6 ns | 0 ns | 0 ns | 6.00 us | 7.00 us |
| background_scan | 14.05 us | 12.00 us | 25.00 us | 93.00 us | 14.87 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.93 us | 13.00 us | 23.00 us | 96.00 us | 14.74 ms |
| quad_filter | 1.85 us | 2.00 us | 3.00 us | 13.00 us | 1.96 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2989 |


## Count Equality Against Baseline CSV

- baseline: `metrics/current/component_prefilter_ccl_direct_index_overlap_x86_1280x800_200f.csv`
- baseline_frames: 200
- compared_frames: 200
- mismatches: 0

Counts match for compared frames.


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.51 ms | on_target | 623.00 us | 517.00 us | 368.00 us | 1.49 ms | 477.00 us | 833.00 us | 632.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 66.57% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 38 | 1.40 ms | on_target | 263.00 us | 658.00 us | 481.00 us | 1.60 ms | 837.00 us | 692.00 us | 519.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.28% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 1.37 ms | on_target | 255.00 us | 421.00 us | 689.00 us | 1.63 ms | 845.00 us | 929.00 us | 311.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 83.16% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 121 | 1.23 ms | on_target | 255.00 us | 506.00 us | 467.00 us | 1.77 ms | 845.00 us | 844.00 us | 533.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.52% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 1.22 ms | on_target | 272.00 us | 473.00 us | 472.00 us | 1.78 ms | 828.00 us | 877.00 us | 528.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.97% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 110 | 1.22 ms | on_target | 287.00 us | 629.00 us | 298.00 us | 1.78 ms | 813.00 us | 721.00 us | 702.00 us | 5125 | 6 | 6 | 16649 | 4 | 59.91% | 62.41% | 2 | 1 | 19721 | 5619 | 13645 | 457 | 18884 | 14634 | 14634 | 0 | 0 | 532 | 494 |
| 161 | 1.21 ms | on_target | 258.00 us | 453.00 us | 499.00 us | 1.79 ms | 842.00 us | 897.00 us | 501.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.67% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 27 | 1.19 ms | on_target | 247.00 us | 535.00 us | 411.00 us | 1.81 ms | 853.00 us | 815.00 us | 589.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 77.85% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 49 | 1.19 ms | on_target | 257.00 us | 512.00 us | 419.00 us | 1.81 ms | 843.00 us | 838.00 us | 581.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.95% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 199 | 1.18 ms | on_target | 258.00 us | 417.00 us | 501.00 us | 1.82 ms | 842.00 us | 933.00 us | 499.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.25% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 169 | 1.17 ms | on_target | 262.00 us | 518.00 us | 392.00 us | 1.83 ms | 838.00 us | 832.00 us | 608.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.59% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 171 | 1.17 ms | on_target | 261.00 us | 563.00 us | 345.00 us | 1.83 ms | 839.00 us | 787.00 us | 655.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 66.95% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 116 | 1.17 ms | on_target | 257.00 us | 487.00 us | 421.00 us | 1.83 ms | 843.00 us | 863.00 us | 579.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 78.85% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 117 | 1.16 ms | on_target | 251.00 us | 460.00 us | 451.00 us | 1.84 ms | 849.00 us | 890.00 us | 549.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.72% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.16 ms | on_target | 261.00 us | 512.00 us | 385.00 us | 1.84 ms | 839.00 us | 838.00 us | 615.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.18% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 28 | 1.16 ms | on_target | 263.00 us | 588.00 us | 304.00 us | 1.84 ms | 837.00 us | 762.00 us | 696.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.31% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 34 | 1.16 ms | on_target | 279.00 us | 541.00 us | 335.00 us | 1.84 ms | 821.00 us | 809.00 us | 665.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.17% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 148 | 1.16 ms | on_target | 337.00 us | 505.00 us | 312.00 us | 1.84 ms | 763.00 us | 845.00 us | 688.00 us | 3412 | 7 | 7 | 16471 | 5 | 59.41% | 62.82% | 2 | 2 | 14768 | 4000 | 10222 | 546 | 13952 | 11421 | 11421 | 0 | 0 | 653 | 588 |
| 173 | 1.15 ms | on_target | 330.00 us | 447.00 us | 370.00 us | 1.85 ms | 770.00 us | 903.00 us | 630.00 us | 4671 | 12 | 12 | 27959 | 7 | 50.42% | 52.16% | 5 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |
| 13 | 1.14 ms | on_target | 266.00 us | 410.00 us | 468.00 us | 1.86 ms | 834.00 us | 940.00 us | 532.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.24% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.51 ms | on_target | 623.00 us | 517.00 us | 368.00 us | 1.49 ms | 477.00 us | 833.00 us | 632.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 66.57% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 72 | 1.07 ms | on_target | 393.00 us | 448.00 us | 223.00 us | 1.93 ms | 707.00 us | 902.00 us | 777.00 us | 3794 | 7 | 7 | 13922 | 5 | 70.20% | 65.91% | 2 | 1 | 15065 | 4215 | 10437 | 413 | 14234 | 11316 | 11316 | 0 | 0 | 466 | 421 |
| 91 | 954.00 us | on_target | 370.00 us | 467.00 us | 115.00 us | 2.05 ms | 730.00 us | 883.00 us | 885.00 us | 4830 | 4 | 4 | 9908 | 2 | 55.65% | 48.69% | 2 | 1 | 17386 | 5258 | 11722 | 406 | 16554 | 12596 | 12596 | 0 | 0 | 468 | 428 |
| 148 | 1.16 ms | on_target | 337.00 us | 505.00 us | 312.00 us | 1.84 ms | 763.00 us | 845.00 us | 688.00 us | 3412 | 7 | 7 | 16471 | 5 | 59.41% | 62.82% | 2 | 2 | 14768 | 4000 | 10222 | 546 | 13952 | 11421 | 11421 | 0 | 0 | 653 | 588 |
| 173 | 1.15 ms | on_target | 330.00 us | 447.00 us | 370.00 us | 1.85 ms | 770.00 us | 903.00 us | 630.00 us | 4671 | 12 | 12 | 27959 | 7 | 50.42% | 52.16% | 5 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |
| 83 | 1.00 ms | on_target | 324.00 us | 458.00 us | 218.00 us | 2.00 ms | 776.00 us | 892.00 us | 782.00 us | 3556 | 8 | 8 | 17041 | 5 | 63.02% | 62.38% | 3 | 2 | 13901 | 3977 | 9527 | 397 | 13100 | 10408 | 10408 | 0 | 0 | 484 | 421 |
| 181 | 1.05 ms | on_target | 289.00 us | 565.00 us | 194.00 us | 1.95 ms | 811.00 us | 785.00 us | 806.00 us | 4253 | 5 | 5 | 13534 | 3 | 39.19% | 43.81% | 2 | 1 | 17880 | 4799 | 12527 | 554 | 17047 | 13712 | 13712 | 0 | 0 | 631 | 546 |
| 110 | 1.22 ms | on_target | 287.00 us | 629.00 us | 298.00 us | 1.78 ms | 813.00 us | 721.00 us | 702.00 us | 5125 | 6 | 6 | 16649 | 4 | 59.91% | 62.41% | 2 | 1 | 19721 | 5619 | 13645 | 457 | 18884 | 14634 | 14634 | 0 | 0 | 532 | 494 |
| 2 | 894.00 us | on_target | 282.00 us | 431.00 us | 180.00 us | 2.11 ms | 818.00 us | 919.00 us | 820.00 us | 2968 | 6 | 6 | 12247 | 4 | 85.60% | 75.55% | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |
| 9 | 1.09 ms | on_target | 281.00 us | 448.00 us | 361.00 us | 1.91 ms | 819.00 us | 902.00 us | 639.00 us | 3014 | 10 | 10 | 24264 | 9 | 95.93% | 81.44% | 1 | 0 | 17250 | 3566 | 13197 | 487 | 16419 | 14290 | 14290 | 0 | 0 | 606 | 552 |
| 34 | 1.16 ms | on_target | 279.00 us | 541.00 us | 335.00 us | 1.84 ms | 821.00 us | 809.00 us | 665.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.17% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 25 | 990.00 us | on_target | 277.00 us | 468.00 us | 243.00 us | 2.01 ms | 823.00 us | 882.00 us | 757.00 us | 4115 | 7 | 7 | 16315 | 5 | 84.81% | 74.48% | 2 | 0 | 18833 | 4692 | 13629 | 512 | 18007 | 14770 | 14770 | 0 | 0 | 629 | 577 |
| 36 | 1.14 ms | on_target | 275.00 us | 545.00 us | 323.00 us | 1.86 ms | 825.00 us | 805.00 us | 677.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.25% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 47 | 1.05 ms | on_target | 273.00 us | 498.00 us | 274.00 us | 1.95 ms | 827.00 us | 852.00 us | 726.00 us | 4780 | 8 | 8 | 20622 | 6 | 88.32% | 76.64% | 2 | 1 | 19770 | 5274 | 14038 | 458 | 18978 | 15042 | 15042 | 0 | 0 | 546 | 494 |
| 167 | 1.09 ms | on_target | 273.00 us | 468.00 us | 352.00 us | 1.91 ms | 827.00 us | 882.00 us | 648.00 us | 5054 | 11 | 11 | 23963 | 9 | 71.20% | 65.62% | 2 | 1 | 18612 | 5603 | 12495 | 514 | 17806 | 13637 | 13637 | 0 | 0 | 628 | 549 |
| 20 | 1.22 ms | on_target | 272.00 us | 473.00 us | 472.00 us | 1.78 ms | 828.00 us | 877.00 us | 528.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.97% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 32 | 982.00 us | on_target | 271.00 us | 558.00 us | 152.00 us | 2.02 ms | 829.00 us | 792.00 us | 848.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 86.18% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 44 | 1.03 ms | on_target | 270.00 us | 476.00 us | 279.00 us | 1.97 ms | 830.00 us | 874.00 us | 721.00 us | 4328 | 7 | 7 | 18036 | 7 | 100.00% | 85.66% | 0 | 0 | 18720 | 4818 | 13443 | 459 | 17903 | 14431 | 14431 | 0 | 0 | 529 | 490 |
| 12 | 948.00 us | on_target | 269.00 us | 409.00 us | 269.00 us | 2.05 ms | 831.00 us | 941.00 us | 731.00 us | 2932 | 7 | 7 | 19821 | 5 | 62.36% | 64.31% | 2 | 1 | 17044 | 3429 | 13182 | 433 | 16206 | 14158 | 14158 | 0 | 0 | 543 | 497 |
| 17 | 1.04 ms | on_target | 268.00 us | 430.00 us | 345.00 us | 1.96 ms | 832.00 us | 920.00 us | 655.00 us | 3378 | 8 | 8 | 24167 | 6 | 79.76% | 75.36% | 2 | 0 | 17587 | 3849 | 13308 | 430 | 16765 | 14253 | 14253 | 0 | 0 | 515 | 471 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.40 ms | on_target | 263.00 us | 658.00 us | 481.00 us | 1.60 ms | 837.00 us | 692.00 us | 519.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.28% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 110 | 1.22 ms | on_target | 287.00 us | 629.00 us | 298.00 us | 1.78 ms | 813.00 us | 721.00 us | 702.00 us | 5125 | 6 | 6 | 16649 | 4 | 59.91% | 62.41% | 2 | 1 | 19721 | 5619 | 13645 | 457 | 18884 | 14634 | 14634 | 0 | 0 | 532 | 494 |
| 39 | 1.04 ms | on_target | 268.00 us | 596.00 us | 179.00 us | 1.96 ms | 832.00 us | 754.00 us | 821.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 64.24% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.16 ms | on_target | 263.00 us | 588.00 us | 304.00 us | 1.84 ms | 837.00 us | 762.00 us | 696.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.31% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.09 ms | on_target | 256.00 us | 579.00 us | 257.00 us | 1.91 ms | 844.00 us | 771.00 us | 743.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.09% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 1.02 ms | on_target | 255.00 us | 569.00 us | 196.00 us | 1.98 ms | 845.00 us | 781.00 us | 804.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.06% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 181 | 1.05 ms | on_target | 289.00 us | 565.00 us | 194.00 us | 1.95 ms | 811.00 us | 785.00 us | 806.00 us | 4253 | 5 | 5 | 13534 | 3 | 39.19% | 43.81% | 2 | 1 | 17880 | 4799 | 12527 | 554 | 17047 | 13712 | 13712 | 0 | 0 | 631 | 546 |
| 31 | 1.03 ms | on_target | 255.00 us | 563.00 us | 217.00 us | 1.97 ms | 845.00 us | 787.00 us | 783.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.03% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 171 | 1.17 ms | on_target | 261.00 us | 563.00 us | 345.00 us | 1.83 ms | 839.00 us | 787.00 us | 655.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 66.95% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 32 | 982.00 us | on_target | 271.00 us | 558.00 us | 152.00 us | 2.02 ms | 829.00 us | 792.00 us | 848.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 86.18% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 40 | 1.06 ms | on_target | 263.00 us | 551.00 us | 245.00 us | 1.94 ms | 837.00 us | 799.00 us | 755.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 66.53% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 30 | 1.09 ms | on_target | 255.00 us | 546.00 us | 294.00 us | 1.91 ms | 845.00 us | 804.00 us | 706.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.69% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 36 | 1.14 ms | on_target | 275.00 us | 545.00 us | 323.00 us | 1.86 ms | 825.00 us | 805.00 us | 677.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.25% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 35 | 1.08 ms | on_target | 255.00 us | 543.00 us | 280.00 us | 1.92 ms | 845.00 us | 807.00 us | 720.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.71% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 34 | 1.16 ms | on_target | 279.00 us | 541.00 us | 335.00 us | 1.84 ms | 821.00 us | 809.00 us | 665.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.17% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 1.02 ms | on_target | 257.00 us | 537.00 us | 224.00 us | 1.98 ms | 843.00 us | 813.00 us | 776.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.07% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 27 | 1.19 ms | on_target | 247.00 us | 535.00 us | 411.00 us | 1.81 ms | 853.00 us | 815.00 us | 589.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 77.85% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 51 | 1.07 ms | on_target | 260.00 us | 530.00 us | 276.00 us | 1.93 ms | 840.00 us | 820.00 us | 724.00 us | 5086 | 8 | 8 | 18143 | 6 | 84.70% | 75.00% | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 118 | 919.00 us | on_target | 257.00 us | 526.00 us | 134.00 us | 2.08 ms | 843.00 us | 824.00 us | 866.00 us | 5604 | 4 | 4 | 10818 | 3 | 67.82% | 67.16% | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 123 | 1.02 ms | on_target | 257.00 us | 525.00 us | 238.00 us | 1.98 ms | 843.00 us | 825.00 us | 762.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 55.88% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.37 ms | on_target | 255.00 us | 421.00 us | 689.00 us | 1.63 ms | 845.00 us | 929.00 us | 311.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 83.16% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 199 | 1.18 ms | on_target | 258.00 us | 417.00 us | 501.00 us | 1.82 ms | 842.00 us | 933.00 us | 499.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.25% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 161 | 1.21 ms | on_target | 258.00 us | 453.00 us | 499.00 us | 1.79 ms | 842.00 us | 897.00 us | 501.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.67% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 1.40 ms | on_target | 263.00 us | 658.00 us | 481.00 us | 1.60 ms | 837.00 us | 692.00 us | 519.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.28% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 1.22 ms | on_target | 272.00 us | 473.00 us | 472.00 us | 1.78 ms | 828.00 us | 877.00 us | 528.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.97% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 1.14 ms | on_target | 266.00 us | 410.00 us | 468.00 us | 1.86 ms | 834.00 us | 940.00 us | 532.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.24% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 121 | 1.23 ms | on_target | 255.00 us | 506.00 us | 467.00 us | 1.77 ms | 845.00 us | 844.00 us | 533.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.52% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 163 | 1.13 ms | on_target | 249.00 us | 422.00 us | 454.00 us | 1.87 ms | 851.00 us | 928.00 us | 546.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 79.73% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 117 | 1.16 ms | on_target | 251.00 us | 460.00 us | 451.00 us | 1.84 ms | 849.00 us | 890.00 us | 549.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.72% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 1.13 ms | on_target | 257.00 us | 442.00 us | 427.00 us | 1.87 ms | 843.00 us | 908.00 us | 573.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.26% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 116 | 1.17 ms | on_target | 257.00 us | 487.00 us | 421.00 us | 1.83 ms | 843.00 us | 863.00 us | 579.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 78.85% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 49 | 1.19 ms | on_target | 257.00 us | 512.00 us | 419.00 us | 1.81 ms | 843.00 us | 838.00 us | 581.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.95% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 1.19 ms | on_target | 247.00 us | 535.00 us | 411.00 us | 1.81 ms | 853.00 us | 815.00 us | 589.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 77.85% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 157 | 1.11 ms | on_target | 257.00 us | 444.00 us | 409.00 us | 1.89 ms | 843.00 us | 906.00 us | 591.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 54.76% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 153 | 1.14 ms | on_target | 257.00 us | 481.00 us | 400.00 us | 1.86 ms | 843.00 us | 869.00 us | 600.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 65.75% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 90 | 1.05 ms | on_target | 257.00 us | 396.00 us | 393.00 us | 1.95 ms | 843.00 us | 954.00 us | 607.00 us | 3868 | 6 | 6 | 21176 | 4 | 74.22% | 69.97% | 2 | 1 | 15696 | 4295 | 10975 | 426 | 14894 | 11883 | 11883 | 0 | 0 | 482 | 427 |
| 150 | 1.02 ms | on_target | 248.00 us | 379.00 us | 392.00 us | 1.98 ms | 852.00 us | 971.00 us | 608.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 72.95% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 169 | 1.17 ms | on_target | 262.00 us | 518.00 us | 392.00 us | 1.83 ms | 838.00 us | 832.00 us | 608.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.59% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 77 | 1.04 ms | on_target | 263.00 us | 395.00 us | 386.00 us | 1.96 ms | 837.00 us | 955.00 us | 614.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 74.87% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 124 | 1.16 ms | on_target | 261.00 us | 512.00 us | 385.00 us | 1.84 ms | 839.00 us | 838.00 us | 615.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.18% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.23 ms | on_target | 255.00 us | 506.00 us | 467.00 us | 1.77 ms | 845.00 us | 844.00 us | 533.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.52% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.37 ms | on_target | 255.00 us | 421.00 us | 689.00 us | 1.63 ms | 845.00 us | 929.00 us | 311.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 83.16% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.16 ms | on_target | 251.00 us | 460.00 us | 451.00 us | 1.84 ms | 849.00 us | 890.00 us | 549.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.72% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.16 ms | on_target | 261.00 us | 512.00 us | 385.00 us | 1.84 ms | 839.00 us | 838.00 us | 615.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.18% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 1.07 ms | on_target | 264.00 us | 421.00 us | 379.00 us | 1.93 ms | 836.00 us | 929.00 us | 621.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.53% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 1.05 ms | on_target | 263.00 us | 431.00 us | 351.00 us | 1.95 ms | 837.00 us | 919.00 us | 649.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 54.13% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.17 ms | on_target | 257.00 us | 487.00 us | 421.00 us | 1.83 ms | 843.00 us | 863.00 us | 579.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 78.85% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.21 ms | on_target | 258.00 us | 453.00 us | 499.00 us | 1.79 ms | 842.00 us | 897.00 us | 501.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.67% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 993.00 us | on_target | 258.00 us | 404.00 us | 330.00 us | 2.01 ms | 842.00 us | 946.00 us | 670.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 60.60% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.18 ms | on_target | 258.00 us | 417.00 us | 501.00 us | 1.82 ms | 842.00 us | 933.00 us | 499.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.25% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.13 ms | on_target | 257.00 us | 442.00 us | 427.00 us | 1.87 ms | 843.00 us | 908.00 us | 573.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.26% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.14 ms | on_target | 266.00 us | 410.00 us | 468.00 us | 1.86 ms | 834.00 us | 940.00 us | 532.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.24% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.11 ms | on_target | 257.00 us | 444.00 us | 409.00 us | 1.89 ms | 843.00 us | 906.00 us | 591.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 54.76% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.22 ms | on_target | 272.00 us | 473.00 us | 472.00 us | 1.78 ms | 828.00 us | 877.00 us | 528.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.97% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.19 ms | on_target | 257.00 us | 512.00 us | 419.00 us | 1.81 ms | 843.00 us | 838.00 us | 581.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.95% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.40 ms | on_target | 263.00 us | 658.00 us | 481.00 us | 1.60 ms | 837.00 us | 692.00 us | 519.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.28% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 1.03 ms | on_target | 263.00 us | 404.00 us | 362.00 us | 1.97 ms | 837.00 us | 946.00 us | 638.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 82.32% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 1.02 ms | on_target | 248.00 us | 379.00 us | 392.00 us | 1.98 ms | 852.00 us | 971.00 us | 608.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 72.95% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 974.00 us | on_target | 258.00 us | 405.00 us | 310.00 us | 2.03 ms | 842.00 us | 945.00 us | 690.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 51.29% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.17 ms | on_target | 262.00 us | 518.00 us | 392.00 us | 1.83 ms | 838.00 us | 832.00 us | 608.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.59% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.40 ms | on_target | 263.00 us | 658.00 us | 481.00 us | 1.60 ms | 837.00 us | 692.00 us | 519.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.28% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 1.04 ms | on_target | 268.00 us | 596.00 us | 179.00 us | 1.96 ms | 832.00 us | 754.00 us | 821.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 64.24% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.16 ms | on_target | 263.00 us | 588.00 us | 304.00 us | 1.84 ms | 837.00 us | 762.00 us | 696.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.31% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 1.02 ms | on_target | 255.00 us | 569.00 us | 196.00 us | 1.98 ms | 845.00 us | 781.00 us | 804.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.06% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.09 ms | on_target | 256.00 us | 579.00 us | 257.00 us | 1.91 ms | 844.00 us | 771.00 us | 743.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.09% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 1.03 ms | on_target | 255.00 us | 563.00 us | 217.00 us | 1.97 ms | 845.00 us | 787.00 us | 783.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.03% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.17 ms | on_target | 262.00 us | 518.00 us | 392.00 us | 1.83 ms | 838.00 us | 832.00 us | 608.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.59% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.09 ms | on_target | 255.00 us | 546.00 us | 294.00 us | 1.91 ms | 845.00 us | 804.00 us | 706.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.69% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 1.06 ms | on_target | 263.00 us | 551.00 us | 245.00 us | 1.94 ms | 837.00 us | 799.00 us | 755.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 66.53% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.16 ms | on_target | 261.00 us | 512.00 us | 385.00 us | 1.84 ms | 839.00 us | 838.00 us | 615.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.18% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.10 ms | on_target | 251.00 us | 504.00 us | 342.00 us | 1.90 ms | 849.00 us | 846.00 us | 658.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 62.86% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 982.00 us | on_target | 271.00 us | 558.00 us | 152.00 us | 2.02 ms | 829.00 us | 792.00 us | 848.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 86.18% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 1.02 ms | on_target | 257.00 us | 525.00 us | 238.00 us | 1.98 ms | 843.00 us | 825.00 us | 762.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 55.88% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 1.01 ms | on_target | 255.00 us | 502.00 us | 251.00 us | 1.99 ms | 845.00 us | 848.00 us | 749.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 53.38% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.19 ms | on_target | 247.00 us | 535.00 us | 411.00 us | 1.81 ms | 853.00 us | 815.00 us | 589.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 77.85% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.14 ms | on_target | 275.00 us | 545.00 us | 323.00 us | 1.86 ms | 825.00 us | 805.00 us | 677.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.25% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.17 ms | on_target | 261.00 us | 563.00 us | 345.00 us | 1.83 ms | 839.00 us | 787.00 us | 655.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 66.95% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 1.02 ms | on_target | 258.00 us | 512.00 us | 252.00 us | 1.98 ms | 842.00 us | 838.00 us | 748.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.93% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 1.08 ms | on_target | 255.00 us | 543.00 us | 280.00 us | 1.92 ms | 845.00 us | 807.00 us | 720.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.71% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 1.02 ms | on_target | 257.00 us | 537.00 us | 224.00 us | 1.98 ms | 843.00 us | 813.00 us | 776.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.07% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.40 ms | on_target | 263.00 us | 658.00 us | 481.00 us | 1.60 ms | 837.00 us | 692.00 us | 519.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.28% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 1.04 ms | on_target | 268.00 us | 596.00 us | 179.00 us | 1.96 ms | 832.00 us | 754.00 us | 821.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 64.24% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.16 ms | on_target | 263.00 us | 588.00 us | 304.00 us | 1.84 ms | 837.00 us | 762.00 us | 696.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.31% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.09 ms | on_target | 256.00 us | 579.00 us | 257.00 us | 1.91 ms | 844.00 us | 771.00 us | 743.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.09% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 1.02 ms | on_target | 255.00 us | 569.00 us | 196.00 us | 1.98 ms | 845.00 us | 781.00 us | 804.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.06% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 1.03 ms | on_target | 255.00 us | 563.00 us | 217.00 us | 1.97 ms | 845.00 us | 787.00 us | 783.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.03% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.09 ms | on_target | 255.00 us | 546.00 us | 294.00 us | 1.91 ms | 845.00 us | 804.00 us | 706.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.69% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.19 ms | on_target | 247.00 us | 535.00 us | 411.00 us | 1.81 ms | 853.00 us | 815.00 us | 589.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 77.85% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 1.08 ms | on_target | 255.00 us | 543.00 us | 280.00 us | 1.92 ms | 845.00 us | 807.00 us | 720.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.71% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 982.00 us | on_target | 271.00 us | 558.00 us | 152.00 us | 2.02 ms | 829.00 us | 792.00 us | 848.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 86.18% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.14 ms | on_target | 275.00 us | 545.00 us | 323.00 us | 1.86 ms | 825.00 us | 805.00 us | 677.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.25% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.16 ms | on_target | 279.00 us | 541.00 us | 335.00 us | 1.84 ms | 821.00 us | 809.00 us | 665.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.17% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 1.02 ms | on_target | 257.00 us | 537.00 us | 224.00 us | 1.98 ms | 843.00 us | 813.00 us | 776.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.07% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 1.06 ms | on_target | 263.00 us | 551.00 us | 245.00 us | 1.94 ms | 837.00 us | 799.00 us | 755.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 66.53% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.16 ms | on_target | 261.00 us | 512.00 us | 385.00 us | 1.84 ms | 839.00 us | 838.00 us | 615.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.18% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.17 ms | on_target | 262.00 us | 518.00 us | 392.00 us | 1.83 ms | 838.00 us | 832.00 us | 608.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.59% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 1.02 ms | on_target | 257.00 us | 525.00 us | 238.00 us | 1.98 ms | 843.00 us | 825.00 us | 762.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 55.88% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 971.00 us | on_target | 252.00 us | 516.00 us | 203.00 us | 2.03 ms | 848.00 us | 834.00 us | 797.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 70.93% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 1.02 ms | on_target | 258.00 us | 512.00 us | 252.00 us | 1.98 ms | 842.00 us | 838.00 us | 748.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.93% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 1.02 ms | on_target | 262.00 us | 511.00 us | 249.00 us | 1.98 ms | 838.00 us | 839.00 us | 751.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 67.87% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

