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
| estimated_total | 910.79 us | 904.39 us | 1.12 ms | 1.43 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 260.73 us | 254.95 us | 275.51 us | 631.08 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 397.19 us | 391.04 us | 489.83 us | 598.55 us |
| run_length_ccl_scan | 382.26 us | 375.88 us | 470.56 us | 574.80 us |
| run_length_ccl_finalize | 14.61 us | 14.30 us | 19.69 us | 26.05 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 14.61 us | 14.30 us | 19.69 us | 26.05 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 252.87 us | 245.70 us | 423.66 us | 671.99 us |
| roi_decode | 3.72 us | 3.40 us | 7.09 us | 10.02 us |
| roi_prefilter_candidate_decode_total | 256.70 us | 249.92 us | 427.30 us | 675.63 us |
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
| real max | 1.43 ms |
| diagnostic max without single slowest frame | 1.32 ms |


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
| total | 0 | 1.43 ms | 631.00 us | 451.00 us | 351.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 67.23% | 3389 |
| ccl | 38 | 1.32 ms | 253.00 us | 598.00 us | 470.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 81.06% | 7905 |
| roi | 3 | 1.31 ms | 260.00 us | 378.00 us | 671.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 82.11% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.43 ms | 451.00 us | 351.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | 598.00 us | 470.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.31 ms | 378.00 us | 671.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.31 ms | 260.00 us | 378.00 us | 671.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 82.11% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 1.14 ms | 258.00 us | 395.00 us | 491.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 40.32% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 1.11 ms | 259.00 us | 355.00 us | 491.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 73.52% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 121 | 1.16 ms | 260.00 us | 442.00 us | 457.00 us | 12 | 62970 | 8 | 57681 | 7210 | 38640 | 6 | 88.21% | 68.70% | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 20 | 1.13 ms | 259.00 us | 421.00 us | 452.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 71.90% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 13 | 1.05 ms | 251.00 us | 358.00 us | 436.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 63.76% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 117 | 1.09 ms | 253.00 us | 413.00 us | 426.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 72.06% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 160 | 1.08 ms | 254.00 us | 410.00 us | 414.00 us | 9 | 36760 | 8 | 35434 | 4429 | 19440 | 3 | 14.62% | 18.11% | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 70 | 1.06 ms | 253.00 us | 395.00 us | 407.00 us | 10 | 25338 | 10 | 25338 | 2533 | 3900 | 9 | 91.28% | 78.13% | 1 | 4667 | 17116 | 29.84% | 67.72% | 2.43% |
| 150 | 999.00 us | 263.00 us | 345.00 us | 390.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 73.07% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 157 | 1.02 ms | 255.00 us | 381.00 us | 382.00 us | 12 | 34474 | 12 | 34474 | 2872 | 11520 | 7 | 65.89% | 54.71% | 5 | 4482 | 16723 | 29.73% | 67.46% | 2.79% |
| 130 | 991.00 us | 257.00 us | 364.00 us | 369.00 us | 9 | 43921 | 9 | 43921 | 4880 | 26565 | 6 | 81.18% | 62.05% | 3 | 3807 | 15991 | 27.62% | 68.76% | 3.61% |
| 77 | 956.00 us | 252.00 us | 336.00 us | 367.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 75.74% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 671.00 us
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
- roi_time: 671.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 161.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 23.99% | 31.60% |
| 2 | 137.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 20.41% | 25.59% |
| 3 | 43.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.40% | 7.12% |
| 4 | 34.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.06% | 5.47% |
| 5 | 32.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 4.76% | 5.21% |
| 6 | 31.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.61% | 4.01% |
| 7 | 24.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.57% | 4.05% |
| 8 | 24.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.57% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 27.90 ms | 82.03% | 367 | 6.11 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 34.01 ms | 25.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.88 ms | 64.37% | 72 | 2.15 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 6.04 ms | 45.00 us | 7 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 871.00 us | 70.58% | 2 | 363.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.23 ms | 154.00 us | 5 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 183.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.56% | 0.56% |
| 2 | 161.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.49% | 1.05% |
| 3 | 161.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.49% | 1.54% |
| 4 | 154.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.47% | 2.01% |
| 5 | 137.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.41% | 2.43% |
| 6 | 137.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.41% | 2.85% |
| 7 | 134.00 us | 9672 | 2696 | 27.87% | 600 | 2596 | 2 | 76 | 0.41% | 3.26% |
| 8 | 128.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.39% | 3.65% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.31 ms | 671.00 us | 551.00 us | 82.11% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 1.32 ms | 470.00 us | 381.00 us | 81.06% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 1.11 ms | 491.00 us | 361.00 us | 73.52% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 1.13 ms | 423.00 us | 339.00 us | 80.14% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 27 | 1.15 ms | 417.00 us | 326.00 us | 78.17% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 6 | 20 | 1.13 ms | 452.00 us | 325.00 us | 71.90% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 7 | 70 | 1.06 ms | 407.00 us | 318.00 us | 78.13% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |
| 8 | 121 | 1.16 ms | 457.00 us | 314.00 us | 68.70% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 117 | 1.09 ms | 426.00 us | 307.00 us | 72.06% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 10 | 116 | 1.05 ms | 378.00 us | 303.00 us | 80.15% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 163 | 1.01 ms | 375.00 us | 294.00 us | 78.40% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 191 | 1.12 ms | 432.00 us | 291.00 us | 67.36% | 17674 | 66.61% | 5 | 7 | 26530 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 551.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 381.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 361.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 339.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 27 | 326.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 6 | 20 | 325.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 7 | 70 | 318.00 us | 9 | 23129 | 9 | 0 | 0 | small |
| 8 | 121 | 314.00 us | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.81 ms | 84.00 us | 33.00 us | 214.00 us |
| 4-7 | 125 | 672 | 1751330 | 20.74 ms | 165.00 us | 30.00 us | 314.00 us |
| 8-11 | 29 | 259 | 639834 | 7.78 ms | 268.00 us | 30.00 us | 551.00 us |
| 12+ | 1 | 12 | 26041 | 326.00 us | 326.00 us | 27.00 us | 326.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 13.71 us | 12.00 us | 24.00 us | 81.00 us | 14.51 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 13.59 us | 12.00 us | 24.00 us | 81.00 us | 14.37 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.45 us | 12.00 us | 22.00 us | 91.00 us | 14.23 ms |
| quad_filter | 1.75 us | 2.00 us | 3.00 us | 14.00 us | 1.86 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.3053 |


## Count Equality Against Baseline CSV

- baseline: `metrics/current/component_prefilter_ccl_direct_index_overlap_x86_1280x800_200f.csv`
- baseline_frames: 200
- compared_frames: 200
- mismatches: 0

Counts match for compared frames.


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.43 ms | on_target | 631.00 us | 451.00 us | 351.00 us | 1.57 ms | 469.00 us | 899.00 us | 649.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 38 | 1.32 ms | on_target | 253.00 us | 598.00 us | 470.00 us | 1.68 ms | 847.00 us | 752.00 us | 530.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 1.31 ms | on_target | 260.00 us | 378.00 us | 671.00 us | 1.69 ms | 840.00 us | 972.00 us | 329.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 121 | 1.16 ms | on_target | 260.00 us | 442.00 us | 457.00 us | 1.84 ms | 840.00 us | 908.00 us | 543.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 27 | 1.15 ms | on_target | 253.00 us | 481.00 us | 417.00 us | 1.85 ms | 847.00 us | 869.00 us | 583.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 161 | 1.14 ms | on_target | 258.00 us | 395.00 us | 491.00 us | 1.86 ms | 842.00 us | 955.00 us | 509.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 1.13 ms | on_target | 259.00 us | 421.00 us | 452.00 us | 1.87 ms | 841.00 us | 929.00 us | 548.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.13 ms | on_target | 253.00 us | 449.00 us | 423.00 us | 1.87 ms | 847.00 us | 901.00 us | 577.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 105 | 1.12 ms | on_target | 384.00 us | 421.00 us | 317.00 us | 1.88 ms | 716.00 us | 929.00 us | 683.00 us | 4147 | 9 | 9 | 23315 | 3 | 1 | 15906 | 4658 | 10790 | 458 | 15081 | 11793 | 11793 | 0 | 0 | 545 | 511 |
| 191 | 1.12 ms | on_target | 253.00 us | 433.00 us | 432.00 us | 1.88 ms | 847.00 us | 917.00 us | 568.00 us | 3270 | 7 | 7 | 26530 | 2 | 2 | 15570 | 3835 | 11184 | 551 | 14733 | 12383 | 12383 | 0 | 0 | 648 | 565 |
| 199 | 1.11 ms | on_target | 259.00 us | 355.00 us | 491.00 us | 1.89 ms | 841.00 us | 995.00 us | 509.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 124 | 1.10 ms | on_target | 252.00 us | 463.00 us | 386.00 us | 1.90 ms | 848.00 us | 887.00 us | 614.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.09 ms | on_target | 256.00 us | 456.00 us | 381.00 us | 1.91 ms | 844.00 us | 894.00 us | 619.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 117 | 1.09 ms | on_target | 253.00 us | 413.00 us | 426.00 us | 1.91 ms | 847.00 us | 937.00 us | 574.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 1.08 ms | on_target | 254.00 us | 410.00 us | 414.00 us | 1.92 ms | 846.00 us | 940.00 us | 586.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 36 | 1.07 ms | on_target | 261.00 us | 489.00 us | 322.00 us | 1.93 ms | 839.00 us | 861.00 us | 678.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 28 | 1.07 ms | on_target | 253.00 us | 512.00 us | 300.00 us | 1.93 ms | 847.00 us | 838.00 us | 700.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 168 | 1.06 ms | on_target | 260.00 us | 470.00 us | 332.00 us | 1.94 ms | 840.00 us | 880.00 us | 668.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 18 | 1.06 ms | on_target | 262.00 us | 456.00 us | 337.00 us | 1.94 ms | 838.00 us | 894.00 us | 663.00 us | 3879 | 9 | 9 | 25843 | 2 | 0 | 18475 | 4370 | 13650 | 455 | 17651 | 14647 | 14647 | 0 | 0 | 542 | 491 |
| 70 | 1.06 ms | on_target | 253.00 us | 395.00 us | 407.00 us | 1.94 ms | 847.00 us | 955.00 us | 593.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.43 ms | on_target | 631.00 us | 451.00 us | 351.00 us | 1.57 ms | 469.00 us | 899.00 us | 649.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 105 | 1.12 ms | on_target | 384.00 us | 421.00 us | 317.00 us | 1.88 ms | 716.00 us | 929.00 us | 683.00 us | 4147 | 9 | 9 | 23315 | 3 | 1 | 15906 | 4658 | 10790 | 458 | 15081 | 11793 | 11793 | 0 | 0 | 545 | 511 |
| 6 | 1.01 ms | on_target | 314.00 us | 451.00 us | 247.00 us | 1.99 ms | 786.00 us | 899.00 us | 753.00 us | 2692 | 5 | 5 | 16160 | 1 | 0 | 16975 | 3163 | 13370 | 442 | 16154 | 14339 | 14339 | 0 | 0 | 527 | 471 |
| 48 | 999.00 us | on_target | 304.00 us | 442.00 us | 252.00 us | 2.00 ms | 796.00 us | 908.00 us | 748.00 us | 5097 | 8 | 8 | 18476 | 2 | 1 | 20139 | 5620 | 14033 | 486 | 19331 | 15093 | 15093 | 0 | 0 | 574 | 523 |
| 44 | 984.00 us | on_target | 294.00 us | 424.00 us | 265.00 us | 2.02 ms | 806.00 us | 926.00 us | 735.00 us | 4328 | 7 | 7 | 18036 | 0 | 0 | 18720 | 4818 | 13443 | 459 | 17903 | 14431 | 14431 | 0 | 0 | 529 | 490 |
| 136 | 784.00 us | on_target | 292.00 us | 307.00 us | 184.00 us | 2.22 ms | 808.00 us | 1.04 ms | 816.00 us | 2593 | 6 | 6 | 15262 | 3 | 2 | 13254 | 3042 | 9760 | 452 | 12443 | 10722 | 10722 | 0 | 0 | 510 | 449 |
| 59 | 815.00 us | on_target | 289.00 us | 393.00 us | 132.00 us | 2.19 ms | 811.00 us | 957.00 us | 868.00 us | 4254 | 5 | 5 | 9566 | 2 | 0 | 17434 | 4738 | 12237 | 459 | 16621 | 13230 | 13230 | 0 | 0 | 534 | 484 |
| 120 | 986.00 us | on_target | 289.00 us | 458.00 us | 239.00 us | 2.01 ms | 811.00 us | 892.00 us | 761.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 11 | 988.00 us | on_target | 282.00 us | 368.00 us | 337.00 us | 2.01 ms | 818.00 us | 982.00 us | 663.00 us | 3123 | 9 | 9 | 25207 | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 192 | 922.00 us | on_target | 275.00 us | 457.00 us | 189.00 us | 2.08 ms | 825.00 us | 893.00 us | 811.00 us | 3474 | 5 | 5 | 14664 | 2 | 2 | 16089 | 4005 | 11578 | 506 | 15249 | 12692 | 12692 | 0 | 0 | 608 | 531 |
| 50 | 942.00 us | on_target | 273.00 us | 465.00 us | 203.00 us | 2.06 ms | 827.00 us | 885.00 us | 797.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 53 | 961.00 us | on_target | 269.00 us | 450.00 us | 241.00 us | 2.04 ms | 831.00 us | 900.00 us | 759.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 107 | 742.00 us | on_target | 269.00 us | 363.00 us | 108.00 us | 2.26 ms | 831.00 us | 987.00 us | 892.00 us | 3742 | 3 | 3 | 9519 | 1 | 1 | 15932 | 4191 | 11324 | 417 | 15082 | 12216 | 12216 | 0 | 0 | 475 | 449 |
| 17 | 996.00 us | on_target | 268.00 us | 385.00 us | 342.00 us | 2.00 ms | 832.00 us | 965.00 us | 658.00 us | 3378 | 8 | 8 | 24167 | 2 | 0 | 17587 | 3849 | 13308 | 430 | 16765 | 14253 | 14253 | 0 | 0 | 515 | 471 |
| 99 | 821.00 us | on_target | 268.00 us | 316.00 us | 236.00 us | 2.18 ms | 832.00 us | 1.03 ms | 764.00 us | 2946 | 8 | 8 | 17940 | 2 | 2 | 13195 | 3383 | 9398 | 414 | 12393 | 10290 | 10290 | 0 | 0 | 478 | 437 |
| 2 | 825.00 us | on_target | 267.00 us | 382.00 us | 175.00 us | 2.17 ms | 833.00 us | 968.00 us | 825.00 us | 2968 | 6 | 6 | 12247 | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |
| 95 | 908.00 us | on_target | 267.00 us | 388.00 us | 251.00 us | 2.09 ms | 833.00 us | 962.00 us | 749.00 us | 4777 | 9 | 9 | 20419 | 3 | 2 | 16662 | 5227 | 11007 | 428 | 15841 | 11924 | 11924 | 0 | 0 | 489 | 450 |
| 104 | 808.00 us | on_target | 267.00 us | 344.00 us | 196.00 us | 2.19 ms | 833.00 us | 1.01 ms | 804.00 us | 3583 | 6 | 6 | 16331 | 3 | 1 | 14762 | 3981 | 10401 | 380 | 13942 | 11217 | 11217 | 0 | 0 | 436 | 398 |
| 1 | 919.00 us | on_target | 266.00 us | 402.00 us | 250.00 us | 2.08 ms | 834.00 us | 948.00 us | 750.00 us | 3159 | 8 | 8 | 17073 | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |
| 91 | 779.00 us | on_target | 266.00 us | 398.00 us | 114.00 us | 2.22 ms | 834.00 us | 952.00 us | 886.00 us | 4830 | 4 | 4 | 9908 | 2 | 1 | 17386 | 5258 | 11722 | 406 | 16554 | 12596 | 12596 | 0 | 0 | 468 | 428 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 253.00 us | 598.00 us | 470.00 us | 1.68 ms | 847.00 us | 752.00 us | 530.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 29 | 997.00 us | on_target | 253.00 us | 548.00 us | 195.00 us | 2.00 ms | 847.00 us | 802.00 us | 805.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 28 | 1.07 ms | on_target | 253.00 us | 512.00 us | 300.00 us | 1.93 ms | 847.00 us | 838.00 us | 700.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 39 | 933.00 us | on_target | 252.00 us | 512.00 us | 167.00 us | 2.07 ms | 848.00 us | 838.00 us | 833.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 40 | 995.00 us | on_target | 253.00 us | 510.00 us | 231.00 us | 2.00 ms | 847.00 us | 840.00 us | 769.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 37 | 1.01 ms | on_target | 254.00 us | 504.00 us | 253.00 us | 1.99 ms | 846.00 us | 846.00 us | 747.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 51 | 1.03 ms | on_target | 262.00 us | 503.00 us | 268.00 us | 1.97 ms | 838.00 us | 847.00 us | 732.00 us | 5086 | 8 | 8 | 18143 | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 33 | 965.00 us | on_target | 253.00 us | 494.00 us | 218.00 us | 2.04 ms | 847.00 us | 856.00 us | 782.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 31 | 960.00 us | on_target | 260.00 us | 490.00 us | 209.00 us | 2.04 ms | 840.00 us | 860.00 us | 791.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 36 | 1.07 ms | on_target | 261.00 us | 489.00 us | 322.00 us | 1.93 ms | 839.00 us | 861.00 us | 678.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 30 | 1.02 ms | on_target | 253.00 us | 488.00 us | 280.00 us | 1.98 ms | 847.00 us | 862.00 us | 720.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.15 ms | on_target | 253.00 us | 481.00 us | 417.00 us | 1.85 ms | 847.00 us | 869.00 us | 583.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 55 | 984.00 us | on_target | 254.00 us | 476.00 us | 253.00 us | 2.02 ms | 846.00 us | 874.00 us | 747.00 us | 5482 | 9 | 9 | 18187 | 2 | 1 | 19908 | 6051 | 13352 | 505 | 19083 | 14469 | 14469 | 0 | 0 | 612 | 569 |
| 32 | 861.00 us | on_target | 253.00 us | 475.00 us | 132.00 us | 2.14 ms | 847.00 us | 875.00 us | 868.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 35 | 983.00 us | on_target | 253.00 us | 472.00 us | 257.00 us | 2.02 ms | 847.00 us | 878.00 us | 743.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 168 | 1.06 ms | on_target | 260.00 us | 470.00 us | 332.00 us | 1.94 ms | 840.00 us | 880.00 us | 668.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 50 | 942.00 us | on_target | 273.00 us | 465.00 us | 203.00 us | 2.06 ms | 827.00 us | 885.00 us | 797.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 34 | 1.05 ms | on_target | 260.00 us | 464.00 us | 325.00 us | 1.95 ms | 840.00 us | 886.00 us | 675.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 124 | 1.10 ms | on_target | 252.00 us | 463.00 us | 386.00 us | 1.90 ms | 848.00 us | 887.00 us | 614.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 123 | 948.00 us | on_target | 258.00 us | 461.00 us | 229.00 us | 2.05 ms | 842.00 us | 889.00 us | 771.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.31 ms | on_target | 260.00 us | 378.00 us | 671.00 us | 1.69 ms | 840.00 us | 972.00 us | 329.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 1.14 ms | on_target | 258.00 us | 395.00 us | 491.00 us | 1.86 ms | 842.00 us | 955.00 us | 509.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 1.11 ms | on_target | 259.00 us | 355.00 us | 491.00 us | 1.89 ms | 841.00 us | 995.00 us | 509.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 1.32 ms | on_target | 253.00 us | 598.00 us | 470.00 us | 1.68 ms | 847.00 us | 752.00 us | 530.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 1.16 ms | on_target | 260.00 us | 442.00 us | 457.00 us | 1.84 ms | 840.00 us | 908.00 us | 543.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 1.13 ms | on_target | 259.00 us | 421.00 us | 452.00 us | 1.87 ms | 841.00 us | 929.00 us | 548.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 1.05 ms | on_target | 251.00 us | 358.00 us | 436.00 us | 1.95 ms | 849.00 us | 992.00 us | 564.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 191 | 1.12 ms | on_target | 253.00 us | 433.00 us | 432.00 us | 1.88 ms | 847.00 us | 917.00 us | 568.00 us | 3270 | 7 | 7 | 26530 | 2 | 2 | 15570 | 3835 | 11184 | 551 | 14733 | 12383 | 12383 | 0 | 0 | 648 | 565 |
| 117 | 1.09 ms | on_target | 253.00 us | 413.00 us | 426.00 us | 1.91 ms | 847.00 us | 937.00 us | 574.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 1.13 ms | on_target | 253.00 us | 449.00 us | 423.00 us | 1.87 ms | 847.00 us | 901.00 us | 577.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 1.15 ms | on_target | 253.00 us | 481.00 us | 417.00 us | 1.85 ms | 847.00 us | 869.00 us | 583.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 160 | 1.08 ms | on_target | 254.00 us | 410.00 us | 414.00 us | 1.92 ms | 846.00 us | 940.00 us | 586.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 70 | 1.06 ms | on_target | 253.00 us | 395.00 us | 407.00 us | 1.94 ms | 847.00 us | 955.00 us | 593.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 150 | 999.00 us | on_target | 263.00 us | 345.00 us | 390.00 us | 2.00 ms | 837.00 us | 1.00 ms | 610.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 124 | 1.10 ms | on_target | 252.00 us | 463.00 us | 386.00 us | 1.90 ms | 848.00 us | 887.00 us | 614.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 153 | 1.06 ms | on_target | 259.00 us | 413.00 us | 383.00 us | 1.94 ms | 841.00 us | 937.00 us | 617.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 157 | 1.02 ms | on_target | 255.00 us | 381.00 us | 382.00 us | 1.98 ms | 845.00 us | 969.00 us | 618.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 169 | 1.09 ms | on_target | 256.00 us | 456.00 us | 381.00 us | 1.91 ms | 844.00 us | 894.00 us | 619.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 116 | 1.05 ms | on_target | 253.00 us | 419.00 us | 378.00 us | 1.95 ms | 847.00 us | 931.00 us | 622.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 163 | 1.01 ms | on_target | 254.00 us | 378.00 us | 375.00 us | 1.99 ms | 846.00 us | 972.00 us | 625.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.16 ms | on_target | 260.00 us | 442.00 us | 457.00 us | 1.84 ms | 840.00 us | 908.00 us | 543.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.31 ms | on_target | 260.00 us | 378.00 us | 671.00 us | 1.69 ms | 840.00 us | 972.00 us | 329.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.09 ms | on_target | 253.00 us | 413.00 us | 426.00 us | 1.91 ms | 847.00 us | 937.00 us | 574.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.10 ms | on_target | 252.00 us | 463.00 us | 386.00 us | 1.90 ms | 848.00 us | 887.00 us | 614.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 991.00 us | on_target | 257.00 us | 364.00 us | 369.00 us | 2.01 ms | 843.00 us | 986.00 us | 631.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 984.00 us | on_target | 257.00 us | 389.00 us | 336.00 us | 2.02 ms | 843.00 us | 961.00 us | 664.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.05 ms | on_target | 253.00 us | 419.00 us | 378.00 us | 1.95 ms | 847.00 us | 931.00 us | 622.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.14 ms | on_target | 258.00 us | 395.00 us | 491.00 us | 1.86 ms | 842.00 us | 955.00 us | 509.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 922.00 us | on_target | 253.00 us | 348.00 us | 320.00 us | 2.08 ms | 847.00 us | 1.00 ms | 680.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.11 ms | on_target | 259.00 us | 355.00 us | 491.00 us | 1.89 ms | 841.00 us | 995.00 us | 509.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.08 ms | on_target | 254.00 us | 410.00 us | 414.00 us | 1.92 ms | 846.00 us | 940.00 us | 586.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.05 ms | on_target | 251.00 us | 358.00 us | 436.00 us | 1.95 ms | 849.00 us | 992.00 us | 564.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.02 ms | on_target | 255.00 us | 381.00 us | 382.00 us | 1.98 ms | 845.00 us | 969.00 us | 618.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.13 ms | on_target | 259.00 us | 421.00 us | 452.00 us | 1.87 ms | 841.00 us | 929.00 us | 548.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.13 ms | on_target | 253.00 us | 449.00 us | 423.00 us | 1.87 ms | 847.00 us | 901.00 us | 577.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.32 ms | on_target | 253.00 us | 598.00 us | 470.00 us | 1.68 ms | 847.00 us | 752.00 us | 530.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 947.00 us | on_target | 257.00 us | 347.00 us | 342.00 us | 2.05 ms | 843.00 us | 1.00 ms | 658.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 999.00 us | on_target | 263.00 us | 345.00 us | 390.00 us | 2.00 ms | 837.00 us | 1.00 ms | 610.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 902.00 us | on_target | 253.00 us | 350.00 us | 298.00 us | 2.10 ms | 847.00 us | 1.00 ms | 702.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.09 ms | on_target | 256.00 us | 456.00 us | 381.00 us | 1.91 ms | 844.00 us | 894.00 us | 619.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 253.00 us | 598.00 us | 470.00 us | 1.68 ms | 847.00 us | 752.00 us | 530.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 933.00 us | on_target | 252.00 us | 512.00 us | 167.00 us | 2.07 ms | 848.00 us | 838.00 us | 833.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.07 ms | on_target | 253.00 us | 512.00 us | 300.00 us | 1.93 ms | 847.00 us | 838.00 us | 700.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 997.00 us | on_target | 253.00 us | 548.00 us | 195.00 us | 2.00 ms | 847.00 us | 802.00 us | 805.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.01 ms | on_target | 254.00 us | 504.00 us | 253.00 us | 1.99 ms | 846.00 us | 846.00 us | 747.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 960.00 us | on_target | 260.00 us | 490.00 us | 209.00 us | 2.04 ms | 840.00 us | 860.00 us | 791.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.09 ms | on_target | 256.00 us | 456.00 us | 381.00 us | 1.91 ms | 844.00 us | 894.00 us | 619.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.02 ms | on_target | 253.00 us | 488.00 us | 280.00 us | 1.98 ms | 847.00 us | 862.00 us | 720.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 995.00 us | on_target | 253.00 us | 510.00 us | 231.00 us | 2.00 ms | 847.00 us | 840.00 us | 769.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.10 ms | on_target | 252.00 us | 463.00 us | 386.00 us | 1.90 ms | 848.00 us | 887.00 us | 614.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.06 ms | on_target | 260.00 us | 470.00 us | 332.00 us | 1.94 ms | 840.00 us | 880.00 us | 668.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 861.00 us | on_target | 253.00 us | 475.00 us | 132.00 us | 2.14 ms | 847.00 us | 875.00 us | 868.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 948.00 us | on_target | 258.00 us | 461.00 us | 229.00 us | 2.05 ms | 842.00 us | 889.00 us | 771.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 948.00 us | on_target | 253.00 us | 448.00 us | 246.00 us | 2.05 ms | 847.00 us | 902.00 us | 754.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.15 ms | on_target | 253.00 us | 481.00 us | 417.00 us | 1.85 ms | 847.00 us | 869.00 us | 583.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.07 ms | on_target | 261.00 us | 489.00 us | 322.00 us | 1.93 ms | 839.00 us | 861.00 us | 678.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.02 ms | on_target | 253.00 us | 438.00 us | 328.00 us | 1.98 ms | 847.00 us | 912.00 us | 672.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 986.00 us | on_target | 289.00 us | 458.00 us | 239.00 us | 2.01 ms | 811.00 us | 892.00 us | 761.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 983.00 us | on_target | 253.00 us | 472.00 us | 257.00 us | 2.02 ms | 847.00 us | 878.00 us | 743.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 965.00 us | on_target | 253.00 us | 494.00 us | 218.00 us | 2.04 ms | 847.00 us | 856.00 us | 782.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 253.00 us | 598.00 us | 470.00 us | 1.68 ms | 847.00 us | 752.00 us | 530.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 933.00 us | on_target | 252.00 us | 512.00 us | 167.00 us | 2.07 ms | 848.00 us | 838.00 us | 833.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.07 ms | on_target | 253.00 us | 512.00 us | 300.00 us | 1.93 ms | 847.00 us | 838.00 us | 700.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.01 ms | on_target | 254.00 us | 504.00 us | 253.00 us | 1.99 ms | 846.00 us | 846.00 us | 747.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 997.00 us | on_target | 253.00 us | 548.00 us | 195.00 us | 2.00 ms | 847.00 us | 802.00 us | 805.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 960.00 us | on_target | 260.00 us | 490.00 us | 209.00 us | 2.04 ms | 840.00 us | 860.00 us | 791.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.02 ms | on_target | 253.00 us | 488.00 us | 280.00 us | 1.98 ms | 847.00 us | 862.00 us | 720.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.15 ms | on_target | 253.00 us | 481.00 us | 417.00 us | 1.85 ms | 847.00 us | 869.00 us | 583.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 983.00 us | on_target | 253.00 us | 472.00 us | 257.00 us | 2.02 ms | 847.00 us | 878.00 us | 743.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 861.00 us | on_target | 253.00 us | 475.00 us | 132.00 us | 2.14 ms | 847.00 us | 875.00 us | 868.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.07 ms | on_target | 261.00 us | 489.00 us | 322.00 us | 1.93 ms | 839.00 us | 861.00 us | 678.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.05 ms | on_target | 260.00 us | 464.00 us | 325.00 us | 1.95 ms | 840.00 us | 886.00 us | 675.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 965.00 us | on_target | 253.00 us | 494.00 us | 218.00 us | 2.04 ms | 847.00 us | 856.00 us | 782.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 995.00 us | on_target | 253.00 us | 510.00 us | 231.00 us | 2.00 ms | 847.00 us | 840.00 us | 769.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.10 ms | on_target | 252.00 us | 463.00 us | 386.00 us | 1.90 ms | 848.00 us | 887.00 us | 614.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.09 ms | on_target | 256.00 us | 456.00 us | 381.00 us | 1.91 ms | 844.00 us | 894.00 us | 619.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 948.00 us | on_target | 258.00 us | 461.00 us | 229.00 us | 2.05 ms | 842.00 us | 889.00 us | 771.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 942.00 us | on_target | 273.00 us | 465.00 us | 203.00 us | 2.06 ms | 827.00 us | 885.00 us | 797.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 986.00 us | on_target | 289.00 us | 458.00 us | 239.00 us | 2.01 ms | 811.00 us | 892.00 us | 761.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 930.00 us | on_target | 252.00 us | 443.00 us | 234.00 us | 2.07 ms | 848.00 us | 907.00 us | 766.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

