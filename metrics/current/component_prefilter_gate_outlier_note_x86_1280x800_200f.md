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
| estimated_total | 942.63 us | 938.69 us | 1.16 ms | 1.40 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 272.81 us | 263.83 us | 351.80 us | 608.57 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 407.94 us | 397.19 us | 511.76 us | 620.79 us |
| run_length_ccl_scan | 391.82 us | 380.21 us | 490.04 us | 594.58 us |
| run_length_ccl_finalize | 15.66 us | 15.28 us | 21.97 us | 25.77 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 15.66 us | 15.28 us | 21.97 us | 25.77 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 261.88 us | 251.66 us | 448.26 us | 690.75 us |
| roi_decode | 3.94 us | 3.55 us | 7.59 us | 12.75 us |
| roi_prefilter_candidate_decode_total | 266.02 us | 256.73 us | 451.68 us | 694.36 us |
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
| real max | 1.40 ms |
| diagnostic max without single slowest frame | 1.38 ms |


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
| total | 0 | 1.40 ms | 608.00 us | 445.00 us | 347.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 66.57% | 3389 |
| ccl | 38 | 1.38 ms | 265.00 us | 620.00 us | 491.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 81.46% | 7905 |
| roi | 3 | 1.33 ms | 262.00 us | 377.00 us | 690.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 83.04% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.40 ms | 445.00 us | 347.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.38 ms | 620.00 us | 491.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.33 ms | 377.00 us | 690.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.33 ms | 262.00 us | 377.00 us | 690.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 83.04% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 199 | 1.13 ms | 250.00 us | 344.00 us | 539.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 74.95% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 161 | 1.14 ms | 251.00 us | 397.00 us | 488.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 39.54% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 121 | 1.22 ms | 272.00 us | 464.00 us | 480.00 us | 12 | 62970 | 8 | 57681 | 7210 | 38640 | 6 | 88.21% | 69.16% | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 20 | 1.18 ms | 265.00 us | 442.00 us | 471.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 71.33% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 70 | 1.10 ms | 250.00 us | 389.00 us | 463.00 us | 10 | 25338 | 10 | 25338 | 2533 | 3900 | 9 | 91.28% | 80.56% | 1 | 4667 | 17116 | 29.84% | 67.72% | 2.43% |
| 74 | 1.10 ms | 249.00 us | 392.00 us | 463.00 us | 10 | 23773 | 9 | 22669 | 2518 | 3774 | 7 | 81.31% | 75.37% | 2 | 3538 | 14928 | 26.82% | 70.25% | 2.92% |
| 13 | 1.09 ms | 267.00 us | 367.00 us | 456.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 63.81% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 117 | 1.15 ms | 270.00 us | 432.00 us | 448.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 72.99% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 160 | 1.10 ms | 259.00 us | 399.00 us | 438.00 us | 9 | 36760 | 8 | 35434 | 4429 | 19440 | 3 | 14.62% | 17.57% | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 157 | 1.05 ms | 256.00 us | 392.00 us | 404.00 us | 12 | 34474 | 12 | 34474 | 2872 | 11520 | 7 | 65.89% | 57.67% | 5 | 4482 | 16723 | 29.73% | 67.46% | 2.79% |
| 150 | 1.05 ms | 309.00 us | 342.00 us | 401.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 74.06% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 130 | 1.04 ms | 260.00 us | 387.00 us | 391.00 us | 9 | 43921 | 9 | 43921 | 4880 | 26565 | 6 | 81.18% | 62.40% | 3 | 3807 | 15991 | 27.62% | 68.76% | 3.61% |
| 163 | 1.01 ms | 252.00 us | 372.00 us | 381.00 us | 10 | 28709 | 10 | 28709 | 2870 | 7242 | 9 | 92.00% | 79.00% | 1 | 4382 | 16354 | 30.24% | 66.46% | 3.28% |
| 77 | 992.00 us | 262.00 us | 352.00 us | 376.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 75.53% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 690.00 us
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
- roi_time: 690.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 162.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 23.47% | 31.60% |
| 2 | 146.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.15% | 25.59% |
| 3 | 50.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.24% | 7.12% |
| 4 | 41.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.94% | 5.47% |
| 5 | 34.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 4.92% | 5.21% |
| 6 | 26.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.76% | 4.01% |
| 7 | 24.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.47% | 4.05% |
| 8 | 24.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.47% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 28.98 ms | 82.02% | 367 | 6.35 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 35.33 ms | 26.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 4.06 ms | 64.72% | 72 | 2.21 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 6.28 ms | 46.00 us | 8 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 922.00 us | 70.86% | 2 | 379.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.30 ms | 162.00 us | 6 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 196.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 166.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.48% | 1.06% |
| 3 | 164.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.48% | 1.54% |
| 4 | 162.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.47% | 2.02% |
| 5 | 153.00 us | 9672 | 2696 | 27.87% | 600 | 2596 | 2 | 76 | 0.45% | 2.47% |
| 6 | 152.00 us | 7790 | 1659 | 21.29% | 437 | 1758 | 0 | 82 | 0.44% | 2.92% |
| 7 | 146.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.42% | 3.35% |
| 8 | 143.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 3.77% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.33 ms | 690.00 us | 573.00 us | 83.04% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 199 | 1.13 ms | 539.00 us | 404.00 us | 74.95% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 3 | 38 | 1.38 ms | 491.00 us | 400.00 us | 81.46% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 70 | 1.10 ms | 463.00 us | 373.00 us | 80.56% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |
| 5 | 49 | 1.17 ms | 437.00 us | 351.00 us | 80.32% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 6 | 74 | 1.10 ms | 463.00 us | 349.00 us | 75.37% | 18433 | 81.31% | 7 | 9 | 22669 | 2 |
| 7 | 27 | 1.21 ms | 435.00 us | 340.00 us | 78.16% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 8 | 20 | 1.18 ms | 471.00 us | 336.00 us | 71.33% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 9 | 121 | 1.22 ms | 480.00 us | 332.00 us | 69.16% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 10 | 117 | 1.15 ms | 448.00 us | 327.00 us | 72.99% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 11 | 116 | 1.09 ms | 397.00 us | 315.00 us | 79.34% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 12 | 90 | 1.28 ms | 422.00 us | 306.00 us | 72.51% | 15717 | 74.22% | 4 | 6 | 21176 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 573.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 199 | 404.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 3 | 38 | 400.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 70 | 373.00 us | 9 | 23129 | 9 | 0 | 0 | small |
| 5 | 49 | 351.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 6 | 74 | 349.00 us | 7 | 18433 | 7 | 0 | 0 | small |
| 7 | 27 | 340.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 8 | 20 | 336.00 us | 10 | 26715 | 9 | 1 | 0 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.91 ms | 86.00 us | 33.00 us | 243.00 us |
| 4-7 | 125 | 672 | 1751330 | 21.64 ms | 173.00 us | 32.00 us | 349.00 us |
| 8-11 | 29 | 259 | 639834 | 8.08 ms | 278.00 us | 31.00 us | 573.00 us |
| 12+ | 1 | 12 | 26041 | 340.00 us | 340.00 us | 28.00 us | 340.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 14.26 us | 13.00 us | 26.00 us | 86.00 us | 15.09 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 14.14 us | 13.00 us | 26.00 us | 86.00 us | 14.96 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 14.03 us | 13.00 us | 24.00 us | 98.00 us | 14.85 ms |
| quad_filter | 1.85 us | 2.00 us | 3.00 us | 10.00 us | 1.96 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2995 |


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
| 0 | 1.40 ms | on_target | 608.00 us | 445.00 us | 347.00 us | 1.60 ms | 492.00 us | 905.00 us | 653.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 66.57% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 38 | 1.38 ms | on_target | 265.00 us | 620.00 us | 491.00 us | 1.62 ms | 835.00 us | 730.00 us | 509.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.46% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 1.33 ms | on_target | 262.00 us | 377.00 us | 690.00 us | 1.67 ms | 838.00 us | 973.00 us | 310.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 83.04% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 90 | 1.28 ms | on_target | 373.00 us | 488.00 us | 422.00 us | 1.72 ms | 727.00 us | 862.00 us | 578.00 us | 3868 | 6 | 6 | 21176 | 4 | 74.22% | 72.51% | 2 | 1 | 15696 | 4295 | 10975 | 426 | 14894 | 11883 | 11883 | 0 | 0 | 482 | 427 |
| 173 | 1.28 ms | on_target | 378.00 us | 521.00 us | 379.00 us | 1.72 ms | 722.00 us | 829.00 us | 621.00 us | 4671 | 12 | 12 | 27959 | 7 | 50.42% | 53.03% | 5 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |
| 121 | 1.22 ms | on_target | 272.00 us | 464.00 us | 480.00 us | 1.78 ms | 828.00 us | 886.00 us | 520.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 69.16% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 27 | 1.21 ms | on_target | 270.00 us | 501.00 us | 435.00 us | 1.79 ms | 830.00 us | 849.00 us | 565.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.16% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 20 | 1.18 ms | on_target | 265.00 us | 442.00 us | 471.00 us | 1.82 ms | 835.00 us | 908.00 us | 529.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.33% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.17 ms | on_target | 269.00 us | 463.00 us | 437.00 us | 1.83 ms | 831.00 us | 887.00 us | 563.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.32% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 124 | 1.16 ms | on_target | 264.00 us | 486.00 us | 404.00 us | 1.84 ms | 836.00 us | 864.00 us | 596.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.31% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 117 | 1.15 ms | on_target | 270.00 us | 432.00 us | 448.00 us | 1.85 ms | 830.00 us | 918.00 us | 552.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.99% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 161 | 1.14 ms | on_target | 251.00 us | 397.00 us | 488.00 us | 1.86 ms | 849.00 us | 953.00 us | 512.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.54% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 1.13 ms | on_target | 250.00 us | 344.00 us | 539.00 us | 1.87 ms | 850.00 us | 1.01 ms | 461.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 74.95% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 169 | 1.13 ms | on_target | 254.00 us | 479.00 us | 392.00 us | 1.87 ms | 846.00 us | 871.00 us | 608.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.08% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 75 | 1.12 ms | on_target | 573.00 us | 355.00 us | 194.00 us | 1.88 ms | 527.00 us | 995.00 us | 806.00 us | 3722 | 6 | 6 | 13668 | 5 | 83.15% | 75.25% | 1 | 1 | 15065 | 4224 | 10374 | 467 | 14243 | 11393 | 11393 | 0 | 0 | 552 | 502 |
| 63 | 1.12 ms | on_target | 351.00 us | 552.00 us | 218.00 us | 1.88 ms | 749.00 us | 798.00 us | 782.00 us | 4479 | 6 | 6 | 13541 | 4 | 74.60% | 70.18% | 2 | 1 | 17805 | 5007 | 12316 | 482 | 16993 | 13368 | 13368 | 0 | 0 | 570 | 528 |
| 94 | 1.11 ms | on_target | 257.00 us | 526.00 us | 330.00 us | 1.89 ms | 843.00 us | 824.00 us | 670.00 us | 5112 | 7 | 7 | 17698 | 5 | 67.66% | 65.15% | 2 | 2 | 17680 | 5571 | 11674 | 435 | 16868 | 12616 | 12616 | 0 | 0 | 507 | 459 |
| 28 | 1.11 ms | on_target | 262.00 us | 533.00 us | 312.00 us | 1.89 ms | 838.00 us | 817.00 us | 688.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.60% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 74 | 1.10 ms | on_target | 249.00 us | 392.00 us | 463.00 us | 1.90 ms | 851.00 us | 958.00 us | 537.00 us | 3538 | 10 | 9 | 22669 | 7 | 81.31% | 75.37% | 2 | 0 | 14928 | 4004 | 10487 | 437 | 14112 | 11432 | 11432 | 0 | 0 | 508 | 466 |
| 70 | 1.10 ms | on_target | 250.00 us | 389.00 us | 463.00 us | 1.90 ms | 850.00 us | 961.00 us | 537.00 us | 4667 | 10 | 10 | 25338 | 9 | 91.28% | 80.56% | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.40 ms | on_target | 608.00 us | 445.00 us | 347.00 us | 1.60 ms | 492.00 us | 905.00 us | 653.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 66.57% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 75 | 1.12 ms | on_target | 573.00 us | 355.00 us | 194.00 us | 1.88 ms | 527.00 us | 995.00 us | 806.00 us | 3722 | 6 | 6 | 13668 | 5 | 83.15% | 75.25% | 1 | 1 | 15065 | 4224 | 10374 | 467 | 14243 | 11393 | 11393 | 0 | 0 | 552 | 502 |
| 96 | 934.00 us | on_target | 400.00 us | 365.00 us | 168.00 us | 2.07 ms | 700.00 us | 985.00 us | 832.00 us | 3979 | 6 | 6 | 13733 | 4 | 58.71% | 58.92% | 2 | 2 | 15176 | 4444 | 10295 | 437 | 14361 | 11246 | 11246 | 0 | 0 | 514 | 465 |
| 83 | 995.00 us | on_target | 392.00 us | 385.00 us | 217.00 us | 2.00 ms | 708.00 us | 965.00 us | 783.00 us | 3556 | 8 | 8 | 17041 | 5 | 63.02% | 63.13% | 3 | 2 | 13901 | 3977 | 9527 | 397 | 13100 | 10408 | 10408 | 0 | 0 | 484 | 421 |
| 82 | 1.08 ms | on_target | 390.00 us | 503.00 us | 189.00 us | 1.92 ms | 710.00 us | 847.00 us | 811.00 us | 4197 | 4 | 4 | 9370 | 3 | 73.85% | 65.60% | 1 | 1 | 15321 | 4623 | 10308 | 390 | 14543 | 11166 | 11166 | 0 | 0 | 468 | 426 |
| 173 | 1.28 ms | on_target | 378.00 us | 521.00 us | 379.00 us | 1.72 ms | 722.00 us | 829.00 us | 621.00 us | 4671 | 12 | 12 | 27959 | 7 | 50.42% | 53.03% | 5 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |
| 90 | 1.28 ms | on_target | 373.00 us | 488.00 us | 422.00 us | 1.72 ms | 727.00 us | 862.00 us | 578.00 us | 3868 | 6 | 6 | 21176 | 4 | 74.22% | 72.51% | 2 | 1 | 15696 | 4295 | 10975 | 426 | 14894 | 11883 | 11883 | 0 | 0 | 482 | 427 |
| 190 | 983.00 us | on_target | 367.00 us | 404.00 us | 210.00 us | 2.02 ms | 733.00 us | 946.00 us | 790.00 us | 3520 | 5 | 5 | 16176 | 3 | 47.27% | 58.57% | 2 | 2 | 15737 | 4050 | 11165 | 522 | 14912 | 12302 | 12302 | 0 | 0 | 615 | 530 |
| 91 | 895.00 us | on_target | 356.00 us | 420.00 us | 119.00 us | 2.10 ms | 744.00 us | 930.00 us | 881.00 us | 4830 | 4 | 4 | 9908 | 2 | 55.65% | 49.57% | 2 | 1 | 17386 | 5258 | 11722 | 406 | 16554 | 12596 | 12596 | 0 | 0 | 468 | 428 |
| 63 | 1.12 ms | on_target | 351.00 us | 552.00 us | 218.00 us | 1.88 ms | 749.00 us | 798.00 us | 782.00 us | 4479 | 6 | 6 | 13541 | 4 | 74.60% | 70.18% | 2 | 1 | 17805 | 5007 | 12316 | 482 | 16993 | 13368 | 13368 | 0 | 0 | 570 | 528 |
| 118 | 972.00 us | on_target | 345.00 us | 496.00 us | 130.00 us | 2.03 ms | 755.00 us | 854.00 us | 870.00 us | 5604 | 4 | 4 | 10818 | 3 | 67.82% | 66.92% | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 182 | 1.04 ms | on_target | 333.00 us | 454.00 us | 252.00 us | 1.96 ms | 767.00 us | 896.00 us | 748.00 us | 4589 | 8 | 8 | 19496 | 5 | 49.63% | 54.36% | 3 | 2 | 18425 | 5137 | 12743 | 545 | 17611 | 13924 | 13924 | 0 | 0 | 636 | 548 |
| 86 | 940.00 us | on_target | 329.00 us | 327.00 us | 283.00 us | 2.06 ms | 771.00 us | 1.02 ms | 717.00 us | 3141 | 10 | 10 | 21648 | 7 | 70.30% | 68.19% | 3 | 1 | 13689 | 3643 | 9592 | 454 | 12888 | 10598 | 10598 | 0 | 0 | 552 | 502 |
| 193 | 988.00 us | on_target | 329.00 us | 397.00 us | 262.00 us | 2.01 ms | 771.00 us | 953.00 us | 738.00 us | 3805 | 7 | 7 | 19508 | 3 | 30.17% | 31.67% | 4 | 2 | 16845 | 4370 | 11924 | 551 | 16014 | 13125 | 13125 | 0 | 0 | 650 | 565 |
| 136 | 878.00 us | on_target | 328.00 us | 350.00 us | 199.00 us | 2.12 ms | 772.00 us | 1.00 ms | 801.00 us | 2593 | 6 | 6 | 15262 | 3 | 44.29% | 51.25% | 3 | 2 | 13254 | 3042 | 9760 | 452 | 12443 | 10722 | 10722 | 0 | 0 | 510 | 449 |
| 127 | 886.00 us | on_target | 326.00 us | 394.00 us | 164.00 us | 2.11 ms | 774.00 us | 956.00 us | 836.00 us | 4076 | 5 | 5 | 13080 | 3 | 51.80% | 51.82% | 2 | 1 | 16233 | 4591 | 11156 | 486 | 15398 | 12215 | 12215 | 0 | 0 | 573 | 515 |
| 78 | 889.00 us | on_target | 318.00 us | 362.00 us | 208.00 us | 2.11 ms | 782.00 us | 988.00 us | 792.00 us | 3990 | 7 | 7 | 16200 | 5 | 70.03% | 66.82% | 2 | 1 | 15185 | 4407 | 10383 | 395 | 14372 | 11246 | 11246 | 0 | 0 | 468 | 417 |
| 104 | 879.00 us | on_target | 311.00 us | 358.00 us | 209.00 us | 2.12 ms | 789.00 us | 992.00 us | 791.00 us | 3583 | 6 | 6 | 16331 | 3 | 43.04% | 49.28% | 3 | 1 | 14762 | 3981 | 10401 | 380 | 13942 | 11217 | 11217 | 0 | 0 | 436 | 398 |
| 150 | 1.05 ms | on_target | 309.00 us | 342.00 us | 401.00 us | 1.95 ms | 791.00 us | 1.01 ms | 599.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 74.06% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 98 | 782.00 us | on_target | 283.00 us | 330.00 us | 168.00 us | 2.22 ms | 817.00 us | 1.02 ms | 832.00 us | 3295 | 6 | 6 | 14131 | 4 | 59.50% | 55.95% | 2 | 2 | 13814 | 3707 | 9708 | 399 | 12999 | 10563 | 10563 | 0 | 0 | 456 | 412 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.38 ms | on_target | 265.00 us | 620.00 us | 491.00 us | 1.62 ms | 835.00 us | 730.00 us | 509.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.46% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 63 | 1.12 ms | on_target | 351.00 us | 552.00 us | 218.00 us | 1.88 ms | 749.00 us | 798.00 us | 782.00 us | 4479 | 6 | 6 | 13541 | 4 | 74.60% | 70.18% | 2 | 1 | 17805 | 5007 | 12316 | 482 | 16993 | 13368 | 13368 | 0 | 0 | 570 | 528 |
| 39 | 974.00 us | on_target | 265.00 us | 538.00 us | 169.00 us | 2.03 ms | 835.00 us | 812.00 us | 831.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.31% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.11 ms | on_target | 262.00 us | 533.00 us | 312.00 us | 1.89 ms | 838.00 us | 817.00 us | 688.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.60% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 94 | 1.11 ms | on_target | 257.00 us | 526.00 us | 330.00 us | 1.89 ms | 843.00 us | 824.00 us | 670.00 us | 5112 | 7 | 7 | 17698 | 5 | 67.66% | 65.15% | 2 | 2 | 17680 | 5571 | 11674 | 435 | 16868 | 12616 | 12616 | 0 | 0 | 507 | 459 |
| 173 | 1.28 ms | on_target | 378.00 us | 521.00 us | 379.00 us | 1.72 ms | 722.00 us | 829.00 us | 621.00 us | 4671 | 12 | 12 | 27959 | 7 | 50.42% | 53.03% | 5 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |
| 37 | 1.04 ms | on_target | 262.00 us | 517.00 us | 262.00 us | 1.96 ms | 838.00 us | 833.00 us | 738.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.57% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 977.00 us | on_target | 266.00 us | 514.00 us | 196.00 us | 2.02 ms | 834.00 us | 836.00 us | 804.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.57% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 1.00 ms | on_target | 268.00 us | 512.00 us | 219.00 us | 2.00 ms | 832.00 us | 838.00 us | 781.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.16% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.07 ms | on_target | 263.00 us | 511.00 us | 290.00 us | 1.93 ms | 837.00 us | 839.00 us | 710.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 85.17% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 33 | 1.00 ms | on_target | 264.00 us | 510.00 us | 226.00 us | 2.00 ms | 836.00 us | 840.00 us | 774.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.92% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 1.03 ms | on_target | 281.00 us | 507.00 us | 238.00 us | 1.97 ms | 819.00 us | 843.00 us | 762.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.48% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 82 | 1.08 ms | on_target | 390.00 us | 503.00 us | 189.00 us | 1.92 ms | 710.00 us | 847.00 us | 811.00 us | 4197 | 4 | 4 | 9370 | 3 | 73.85% | 65.60% | 1 | 1 | 15321 | 4623 | 10308 | 390 | 14543 | 11166 | 11166 | 0 | 0 | 468 | 426 |
| 27 | 1.21 ms | on_target | 270.00 us | 501.00 us | 435.00 us | 1.79 ms | 830.00 us | 849.00 us | 565.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.16% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 118 | 972.00 us | on_target | 345.00 us | 496.00 us | 130.00 us | 2.03 ms | 755.00 us | 854.00 us | 870.00 us | 5604 | 4 | 4 | 10818 | 3 | 67.82% | 66.92% | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 32 | 894.00 us | on_target | 262.00 us | 494.00 us | 136.00 us | 2.11 ms | 838.00 us | 856.00 us | 864.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 86.02% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.08 ms | on_target | 264.00 us | 494.00 us | 316.00 us | 1.92 ms | 836.00 us | 856.00 us | 684.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.79% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 35 | 1.02 ms | on_target | 266.00 us | 493.00 us | 263.00 us | 1.98 ms | 834.00 us | 857.00 us | 737.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.52% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 90 | 1.28 ms | on_target | 373.00 us | 488.00 us | 422.00 us | 1.72 ms | 727.00 us | 862.00 us | 578.00 us | 3868 | 6 | 6 | 21176 | 4 | 74.22% | 72.51% | 2 | 1 | 15696 | 4295 | 10975 | 426 | 14894 | 11883 | 11883 | 0 | 0 | 482 | 427 |
| 124 | 1.16 ms | on_target | 264.00 us | 486.00 us | 404.00 us | 1.84 ms | 836.00 us | 864.00 us | 596.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.31% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.33 ms | on_target | 262.00 us | 377.00 us | 690.00 us | 1.67 ms | 838.00 us | 973.00 us | 310.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 83.04% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 199 | 1.13 ms | on_target | 250.00 us | 344.00 us | 539.00 us | 1.87 ms | 850.00 us | 1.01 ms | 461.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 74.95% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 1.38 ms | on_target | 265.00 us | 620.00 us | 491.00 us | 1.62 ms | 835.00 us | 730.00 us | 509.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.46% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 161 | 1.14 ms | on_target | 251.00 us | 397.00 us | 488.00 us | 1.86 ms | 849.00 us | 953.00 us | 512.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.54% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 121 | 1.22 ms | on_target | 272.00 us | 464.00 us | 480.00 us | 1.78 ms | 828.00 us | 886.00 us | 520.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 69.16% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 1.18 ms | on_target | 265.00 us | 442.00 us | 471.00 us | 1.82 ms | 835.00 us | 908.00 us | 529.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.33% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 70 | 1.10 ms | on_target | 250.00 us | 389.00 us | 463.00 us | 1.90 ms | 850.00 us | 961.00 us | 537.00 us | 4667 | 10 | 10 | 25338 | 9 | 91.28% | 80.56% | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 74 | 1.10 ms | on_target | 249.00 us | 392.00 us | 463.00 us | 1.90 ms | 851.00 us | 958.00 us | 537.00 us | 3538 | 10 | 9 | 22669 | 7 | 81.31% | 75.37% | 2 | 0 | 14928 | 4004 | 10487 | 437 | 14112 | 11432 | 11432 | 0 | 0 | 508 | 466 |
| 13 | 1.09 ms | on_target | 267.00 us | 367.00 us | 456.00 us | 1.91 ms | 833.00 us | 983.00 us | 544.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.81% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 1.15 ms | on_target | 270.00 us | 432.00 us | 448.00 us | 1.85 ms | 830.00 us | 918.00 us | 552.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.99% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 1.10 ms | on_target | 259.00 us | 399.00 us | 438.00 us | 1.90 ms | 841.00 us | 951.00 us | 562.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.57% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 49 | 1.17 ms | on_target | 269.00 us | 463.00 us | 437.00 us | 1.83 ms | 831.00 us | 887.00 us | 563.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.32% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 1.21 ms | on_target | 270.00 us | 501.00 us | 435.00 us | 1.79 ms | 830.00 us | 849.00 us | 565.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.16% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 90 | 1.28 ms | on_target | 373.00 us | 488.00 us | 422.00 us | 1.72 ms | 727.00 us | 862.00 us | 578.00 us | 3868 | 6 | 6 | 21176 | 4 | 74.22% | 72.51% | 2 | 1 | 15696 | 4295 | 10975 | 426 | 14894 | 11883 | 11883 | 0 | 0 | 482 | 427 |
| 124 | 1.16 ms | on_target | 264.00 us | 486.00 us | 404.00 us | 1.84 ms | 836.00 us | 864.00 us | 596.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.31% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 157 | 1.05 ms | on_target | 256.00 us | 392.00 us | 404.00 us | 1.95 ms | 844.00 us | 958.00 us | 596.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 57.67% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 150 | 1.05 ms | on_target | 309.00 us | 342.00 us | 401.00 us | 1.95 ms | 791.00 us | 1.01 ms | 599.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 74.06% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 116 | 1.09 ms | on_target | 263.00 us | 433.00 us | 397.00 us | 1.91 ms | 837.00 us | 917.00 us | 603.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.34% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 169 | 1.13 ms | on_target | 254.00 us | 479.00 us | 392.00 us | 1.87 ms | 846.00 us | 871.00 us | 608.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.08% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 130 | 1.04 ms | on_target | 260.00 us | 387.00 us | 391.00 us | 1.96 ms | 840.00 us | 963.00 us | 609.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.40% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.22 ms | on_target | 272.00 us | 464.00 us | 480.00 us | 1.78 ms | 828.00 us | 886.00 us | 520.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 69.16% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.33 ms | on_target | 262.00 us | 377.00 us | 690.00 us | 1.67 ms | 838.00 us | 973.00 us | 310.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 83.04% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.15 ms | on_target | 270.00 us | 432.00 us | 448.00 us | 1.85 ms | 830.00 us | 918.00 us | 552.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.99% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.16 ms | on_target | 264.00 us | 486.00 us | 404.00 us | 1.84 ms | 836.00 us | 864.00 us | 596.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.31% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 1.04 ms | on_target | 260.00 us | 387.00 us | 391.00 us | 1.96 ms | 840.00 us | 963.00 us | 609.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.40% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 1.02 ms | on_target | 267.00 us | 406.00 us | 349.00 us | 1.98 ms | 833.00 us | 944.00 us | 651.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 55.01% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.09 ms | on_target | 263.00 us | 433.00 us | 397.00 us | 1.91 ms | 837.00 us | 917.00 us | 603.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.34% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.14 ms | on_target | 251.00 us | 397.00 us | 488.00 us | 1.86 ms | 849.00 us | 953.00 us | 512.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.54% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 954.00 us | on_target | 263.00 us | 364.00 us | 326.00 us | 2.05 ms | 837.00 us | 986.00 us | 674.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 60.12% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.13 ms | on_target | 250.00 us | 344.00 us | 539.00 us | 1.87 ms | 850.00 us | 1.01 ms | 461.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 74.95% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.10 ms | on_target | 259.00 us | 399.00 us | 438.00 us | 1.90 ms | 841.00 us | 951.00 us | 562.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.57% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.09 ms | on_target | 267.00 us | 367.00 us | 456.00 us | 1.91 ms | 833.00 us | 983.00 us | 544.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.81% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.05 ms | on_target | 256.00 us | 392.00 us | 404.00 us | 1.95 ms | 844.00 us | 958.00 us | 596.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 57.67% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.18 ms | on_target | 265.00 us | 442.00 us | 471.00 us | 1.82 ms | 835.00 us | 908.00 us | 529.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.33% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.17 ms | on_target | 269.00 us | 463.00 us | 437.00 us | 1.83 ms | 831.00 us | 887.00 us | 563.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.32% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.38 ms | on_target | 265.00 us | 620.00 us | 491.00 us | 1.62 ms | 835.00 us | 730.00 us | 509.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.46% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 989.00 us | on_target | 267.00 us | 365.00 us | 356.00 us | 2.01 ms | 833.00 us | 985.00 us | 644.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 82.30% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 1.05 ms | on_target | 309.00 us | 342.00 us | 401.00 us | 1.95 ms | 791.00 us | 1.01 ms | 599.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 74.06% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 940.00 us | on_target | 261.00 us | 368.00 us | 310.00 us | 2.06 ms | 839.00 us | 982.00 us | 690.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 51.29% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.13 ms | on_target | 254.00 us | 479.00 us | 392.00 us | 1.87 ms | 846.00 us | 871.00 us | 608.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.08% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.38 ms | on_target | 265.00 us | 620.00 us | 491.00 us | 1.62 ms | 835.00 us | 730.00 us | 509.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.46% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 974.00 us | on_target | 265.00 us | 538.00 us | 169.00 us | 2.03 ms | 835.00 us | 812.00 us | 831.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.31% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.11 ms | on_target | 262.00 us | 533.00 us | 312.00 us | 1.89 ms | 838.00 us | 817.00 us | 688.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.60% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 977.00 us | on_target | 266.00 us | 514.00 us | 196.00 us | 2.02 ms | 834.00 us | 836.00 us | 804.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.57% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.04 ms | on_target | 262.00 us | 517.00 us | 262.00 us | 1.96 ms | 838.00 us | 833.00 us | 738.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.57% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 1.00 ms | on_target | 268.00 us | 512.00 us | 219.00 us | 2.00 ms | 832.00 us | 838.00 us | 781.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.16% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.13 ms | on_target | 254.00 us | 479.00 us | 392.00 us | 1.87 ms | 846.00 us | 871.00 us | 608.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.08% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.07 ms | on_target | 263.00 us | 511.00 us | 290.00 us | 1.93 ms | 837.00 us | 839.00 us | 710.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 85.17% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 1.03 ms | on_target | 281.00 us | 507.00 us | 238.00 us | 1.97 ms | 819.00 us | 843.00 us | 762.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.48% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.16 ms | on_target | 264.00 us | 486.00 us | 404.00 us | 1.84 ms | 836.00 us | 864.00 us | 596.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.31% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.04 ms | on_target | 251.00 us | 447.00 us | 338.00 us | 1.96 ms | 849.00 us | 903.00 us | 662.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 63.60% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 894.00 us | on_target | 262.00 us | 494.00 us | 136.00 us | 2.11 ms | 838.00 us | 856.00 us | 864.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 86.02% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 982.00 us | on_target | 266.00 us | 476.00 us | 238.00 us | 2.02 ms | 834.00 us | 874.00 us | 762.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.30% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 945.00 us | on_target | 258.00 us | 439.00 us | 247.00 us | 2.06 ms | 842.00 us | 911.00 us | 753.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 53.84% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.21 ms | on_target | 270.00 us | 501.00 us | 435.00 us | 1.79 ms | 830.00 us | 849.00 us | 565.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.16% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.08 ms | on_target | 264.00 us | 494.00 us | 316.00 us | 1.92 ms | 836.00 us | 856.00 us | 684.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.79% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.04 ms | on_target | 252.00 us | 433.00 us | 350.00 us | 1.96 ms | 848.00 us | 917.00 us | 650.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 68.28% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 993.00 us | on_target | 263.00 us | 480.00 us | 249.00 us | 2.01 ms | 837.00 us | 870.00 us | 751.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 81.92% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 1.02 ms | on_target | 266.00 us | 493.00 us | 263.00 us | 1.98 ms | 834.00 us | 857.00 us | 737.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.52% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 1.00 ms | on_target | 264.00 us | 510.00 us | 226.00 us | 2.00 ms | 836.00 us | 840.00 us | 774.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.92% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.38 ms | on_target | 265.00 us | 620.00 us | 491.00 us | 1.62 ms | 835.00 us | 730.00 us | 509.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.46% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 974.00 us | on_target | 265.00 us | 538.00 us | 169.00 us | 2.03 ms | 835.00 us | 812.00 us | 831.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.31% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.11 ms | on_target | 262.00 us | 533.00 us | 312.00 us | 1.89 ms | 838.00 us | 817.00 us | 688.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.60% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.04 ms | on_target | 262.00 us | 517.00 us | 262.00 us | 1.96 ms | 838.00 us | 833.00 us | 738.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.57% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 977.00 us | on_target | 266.00 us | 514.00 us | 196.00 us | 2.02 ms | 834.00 us | 836.00 us | 804.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.57% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 1.00 ms | on_target | 268.00 us | 512.00 us | 219.00 us | 2.00 ms | 832.00 us | 838.00 us | 781.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.16% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.07 ms | on_target | 263.00 us | 511.00 us | 290.00 us | 1.93 ms | 837.00 us | 839.00 us | 710.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 85.17% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.21 ms | on_target | 270.00 us | 501.00 us | 435.00 us | 1.79 ms | 830.00 us | 849.00 us | 565.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.16% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 1.02 ms | on_target | 266.00 us | 493.00 us | 263.00 us | 1.98 ms | 834.00 us | 857.00 us | 737.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.52% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 894.00 us | on_target | 262.00 us | 494.00 us | 136.00 us | 2.11 ms | 838.00 us | 856.00 us | 864.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 86.02% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.08 ms | on_target | 264.00 us | 494.00 us | 316.00 us | 1.92 ms | 836.00 us | 856.00 us | 684.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.79% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.08 ms | on_target | 268.00 us | 482.00 us | 326.00 us | 1.92 ms | 832.00 us | 868.00 us | 674.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.11% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 1.00 ms | on_target | 264.00 us | 510.00 us | 226.00 us | 2.00 ms | 836.00 us | 840.00 us | 774.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.92% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 1.03 ms | on_target | 281.00 us | 507.00 us | 238.00 us | 1.97 ms | 819.00 us | 843.00 us | 762.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.48% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.16 ms | on_target | 264.00 us | 486.00 us | 404.00 us | 1.84 ms | 836.00 us | 864.00 us | 596.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.31% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.13 ms | on_target | 254.00 us | 479.00 us | 392.00 us | 1.87 ms | 846.00 us | 871.00 us | 608.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.08% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 982.00 us | on_target | 266.00 us | 476.00 us | 238.00 us | 2.02 ms | 834.00 us | 874.00 us | 762.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.30% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 942.00 us | on_target | 262.00 us | 473.00 us | 205.00 us | 2.06 ms | 838.00 us | 877.00 us | 795.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.21% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 993.00 us | on_target | 263.00 us | 480.00 us | 249.00 us | 2.01 ms | 837.00 us | 870.00 us | 751.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 81.92% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 975.00 us | on_target | 266.00 us | 463.00 us | 246.00 us | 2.02 ms | 834.00 us | 887.00 us | 754.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 67.47% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

