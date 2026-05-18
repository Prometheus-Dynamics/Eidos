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
| estimated_total | 946.18 us | 937.92 us | 1.17 ms | 1.53 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 262.79 us | 257.05 us | 311.09 us | 631.13 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 409.58 us | 401.96 us | 511.06 us | 627.24 us |
| run_length_ccl_scan | 394.00 us | 385.88 us | 491.23 us | 602.75 us |
| run_length_ccl_finalize | 15.24 us | 14.20 us | 20.32 us | 84.34 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 15.24 us | 14.20 us | 20.32 us | 84.34 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 273.81 us | 265.39 us | 456.82 us | 715.79 us |
| roi_decode | 3.80 us | 3.43 us | 7.14 us | 20.50 us |
| roi_prefilter_candidate_decode_total | 277.73 us | 268.07 us | 460.00 us | 719.68 us |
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
| real max | 1.53 ms |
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
| total | 0 | 1.53 ms | 631.00 us | 464.00 us | 431.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 70.99% | 3389 |
| ccl | 38 | 1.40 ms | 258.00 us | 627.00 us | 515.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 81.94% | 7905 |
| roi | 3 | 1.37 ms | 268.00 us | 383.00 us | 715.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 82.93% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.53 ms | 464.00 us | 431.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.40 ms | 627.00 us | 515.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.37 ms | 383.00 us | 715.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.37 ms | 268.00 us | 383.00 us | 715.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 82.93% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 1.15 ms | 249.00 us | 393.00 us | 510.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 40.58% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 1.11 ms | 249.00 us | 355.00 us | 505.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 74.05% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 20 | 1.20 ms | 256.00 us | 442.00 us | 504.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 72.61% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 117 | 1.22 ms | 266.00 us | 473.00 us | 484.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 71.90% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 13 | 1.13 ms | 263.00 us | 385.00 us | 483.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 64.59% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 116 | 1.16 ms | 250.00 us | 431.00 us | 476.00 us | 6 | 40701 | 6 | 40701 | 6783 | 28270 | 6 | 100.00% | 82.77% | 0 | 5045 | 18987 | 29.55% | 67.74% | 2.70% |
| 77 | 1.06 ms | 247.00 us | 361.00 us | 452.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 77.43% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |
| 160 | 1.10 ms | 251.00 us | 408.00 us | 437.00 us | 9 | 36760 | 8 | 35434 | 4429 | 19440 | 3 | 14.62% | 17.62% | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 150 | 1.08 ms | 249.00 us | 413.00 us | 416.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 74.03% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 191 | 994.00 us | 249.00 us | 341.00 us | 403.00 us | 7 | 26530 | 7 | 26530 | 3790 | 7820 | 5 | 66.61% | 72.45% | 2 | 3270 | 15570 | 24.63% | 71.83% | 3.53% |
| 130 | 1.04 ms | 270.00 us | 373.00 us | 400.00 us | 9 | 43921 | 9 | 43921 | 4880 | 26565 | 6 | 81.18% | 64.25% | 3 | 3807 | 15991 | 27.62% | 68.76% | 3.61% |
| 157 | 1.03 ms | 250.00 us | 379.00 us | 397.00 us | 12 | 34474 | 12 | 34474 | 2872 | 11520 | 7 | 65.89% | 55.66% | 5 | 4482 | 16723 | 29.73% | 67.46% | 2.79% |
| 163 | 1.04 ms | 260.00 us | 388.00 us | 390.00 us | 10 | 28709 | 10 | 28709 | 2870 | 7242 | 9 | 92.00% | 78.97% | 1 | 4382 | 16354 | 30.24% | 66.46% | 3.28% |
| 9 | 1.03 ms | 260.00 us | 386.00 us | 388.00 us | 10 | 24264 | 10 | 24264 | 2426 | 3780 | 9 | 95.93% | 82.47% | 1 | 3014 | 17250 | 20.67% | 76.50% | 2.82% |
| 164 | 999.00 us | 246.00 us | 366.00 us | 385.00 us | 11 | 28866 | 11 | 28866 | 2624 | 6900 | 9 | 81.06% | 70.90% | 2 | 4197 | 16042 | 29.49% | 67.28% | 3.21% |
| 7 | 1.01 ms | 261.00 us | 371.00 us | 376.00 us | 10 | 30125 | 10 | 30125 | 3012 | 13260 | 10 | 100.00% | 82.44% | 0 | 2854 | 16830 | 19.76% | 77.62% | 2.60% |
| 86 | 969.00 us | 256.00 us | 337.00 us | 375.00 us | 10 | 21648 | 10 | 21648 | 2164 | 2739 | 7 | 70.30% | 73.33% | 3 | 3141 | 13689 | 26.61% | 70.07% | 3.31% |
| 100 | 963.00 us | 257.00 us | 345.00 us | 361.00 us | 9 | 21929 | 9 | 21929 | 2436 | 3192 | 7 | 72.91% | 75.90% | 2 | 2943 | 13495 | 24.90% | 72.24% | 2.84% |
| 151 | 1.01 ms | 318.00 us | 345.00 us | 352.00 us | 12 | 26367 | 12 | 26367 | 2197 | 3905 | 8 | 55.85% | 55.96% | 4 | 3166 | 14787 | 24.94% | 71.56% | 3.48% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 715.00 us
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
- roi_time: 715.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 178.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.89% | 31.60% |
| 2 | 144.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 20.13% | 25.59% |
| 3 | 48.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.71% | 7.12% |
| 4 | 38.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.31% | 5.47% |
| 5 | 36.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.03% | 5.21% |
| 6 | 27.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.77% | 4.01% |
| 7 | 26.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.63% | 4.05% |
| 8 | 26.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.63% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 30.53 ms | 82.04% | 367 | 6.68 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 37.21 ms | 27.00 us | 12 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 4.29 ms | 64.43% | 72 | 2.37 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 6.67 ms | 49.00 us | 8 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 1.02 ms | 72.50% | 2 | 386.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.40 ms | 175.00 us | 6 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 240.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.66% | 0.66% |
| 2 | 204.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.56% | 1.23% |
| 3 | 178.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.49% | 1.73% |
| 4 | 174.00 us | 9672 | 2696 | 27.87% | 600 | 2596 | 2 | 76 | 0.48% | 2.22% |
| 5 | 171.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.47% | 2.69% |
| 6 | 147.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.41% | 3.10% |
| 7 | 147.00 us | 7820 | 2150 | 27.49% | 549 | 2152 | 2 | 83 | 0.41% | 3.51% |
| 8 | 144.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 3.91% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.37 ms | 715.00 us | 593.00 us | 82.93% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 1.40 ms | 515.00 us | 422.00 us | 81.94% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 116 | 1.16 ms | 476.00 us | 394.00 us | 82.77% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 4 | 199 | 1.11 ms | 505.00 us | 374.00 us | 74.05% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 5 | 20 | 1.20 ms | 504.00 us | 366.00 us | 72.61% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 6 | 27 | 1.22 ms | 456.00 us | 362.00 us | 79.38% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 49 | 1.26 ms | 443.00 us | 357.00 us | 80.58% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 8 | 77 | 1.06 ms | 452.00 us | 350.00 us | 77.43% | 22554 | 82.73% | 10 | 12 | 27260 | 2 |
| 9 | 117 | 1.22 ms | 484.00 us | 348.00 us | 71.90% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 10 | 121 | 1.28 ms | 490.00 us | 341.00 us | 69.59% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 11 | 9 | 1.03 ms | 388.00 us | 320.00 us | 82.47% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |
| 12 | 13 | 1.13 ms | 483.00 us | 312.00 us | 64.59% | 27412 | 77.38% | 7 | 9 | 35425 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 593.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 422.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 116 | 394.00 us | 6 | 40701 | 5 | 0 | 1 | small |
| 4 | 199 | 374.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 5 | 20 | 366.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 6 | 27 | 362.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 49 | 357.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 8 | 77 | 350.00 us | 10 | 22554 | 10 | 0 | 0 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 4.05 ms | 89.00 us | 35.00 us | 257.00 us |
| 4-7 | 125 | 672 | 1751330 | 23.00 ms | 183.00 us | 34.00 us | 394.00 us |
| 8-11 | 29 | 259 | 639834 | 8.44 ms | 290.00 us | 32.00 us | 593.00 us |
| 12+ | 1 | 12 | 26041 | 362.00 us | 362.00 us | 30.00 us | 362.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 14.85 us | 13.00 us | 26.00 us | 141.00 us | 15.72 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 14.75 us | 13.00 us | 26.00 us | 140.00 us | 15.60 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 15.02 us | 13.00 us | 25.00 us | 119.00 us | 15.89 ms |
| quad_filter | 2.08 us | 2.00 us | 4.00 us | 12.00 us | 2.20 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2895 |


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
| 0 | 1.53 ms | on_target | 631.00 us | 464.00 us | 431.00 us | 1.47 ms | 469.00 us | 886.00 us | 569.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 70.99% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 38 | 1.40 ms | on_target | 258.00 us | 627.00 us | 515.00 us | 1.60 ms | 842.00 us | 723.00 us | 485.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.94% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 1.37 ms | on_target | 268.00 us | 383.00 us | 715.00 us | 1.63 ms | 832.00 us | 967.00 us | 285.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.93% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 121 | 1.28 ms | on_target | 257.00 us | 531.00 us | 490.00 us | 1.72 ms | 843.00 us | 819.00 us | 510.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 69.59% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 1.26 ms | on_target | 324.00 us | 493.00 us | 443.00 us | 1.74 ms | 776.00 us | 857.00 us | 557.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.58% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 1.22 ms | on_target | 261.00 us | 505.00 us | 456.00 us | 1.78 ms | 839.00 us | 845.00 us | 544.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 79.38% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 117 | 1.22 ms | on_target | 266.00 us | 473.00 us | 484.00 us | 1.78 ms | 834.00 us | 877.00 us | 516.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 71.90% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 20 | 1.20 ms | on_target | 256.00 us | 442.00 us | 504.00 us | 1.80 ms | 844.00 us | 908.00 us | 496.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 72.61% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 124 | 1.20 ms | on_target | 262.00 us | 537.00 us | 402.00 us | 1.80 ms | 838.00 us | 813.00 us | 598.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.40% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 11 | 1.17 ms | on_target | 323.00 us | 465.00 us | 382.00 us | 1.83 ms | 777.00 us | 885.00 us | 618.00 us | 3123 | 9 | 9 | 25207 | 7 | 69.29% | 68.06% | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 116 | 1.16 ms | on_target | 250.00 us | 431.00 us | 476.00 us | 1.84 ms | 850.00 us | 919.00 us | 524.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 82.77% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.15 ms | on_target | 249.00 us | 393.00 us | 510.00 us | 1.85 ms | 851.00 us | 957.00 us | 490.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 40.58% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 48 | 1.14 ms | on_target | 270.00 us | 455.00 us | 418.00 us | 1.86 ms | 830.00 us | 895.00 us | 582.00 us | 5097 | 8 | 8 | 18476 | 6 | 86.20% | 73.68% | 2 | 1 | 20139 | 5620 | 14033 | 486 | 19331 | 15093 | 15093 | 0 | 0 | 574 | 523 |
| 1 | 1.14 ms | on_target | 263.00 us | 474.00 us | 400.00 us | 1.86 ms | 837.00 us | 876.00 us | 600.00 us | 3159 | 8 | 8 | 17073 | 5 | 72.22% | 67.25% | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |
| 28 | 1.14 ms | on_target | 265.00 us | 531.00 us | 337.00 us | 1.86 ms | 835.00 us | 819.00 us | 663.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 78.33% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 13 | 1.13 ms | on_target | 263.00 us | 385.00 us | 483.00 us | 1.87 ms | 837.00 us | 965.00 us | 517.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 64.59% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 199 | 1.11 ms | on_target | 249.00 us | 355.00 us | 505.00 us | 1.89 ms | 851.00 us | 995.00 us | 495.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 74.05% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 169 | 1.10 ms | on_target | 247.00 us | 458.00 us | 396.00 us | 1.90 ms | 853.00 us | 892.00 us | 604.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.53% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 36 | 1.10 ms | on_target | 258.00 us | 500.00 us | 341.00 us | 1.90 ms | 842.00 us | 850.00 us | 659.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 77.41% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 155 | 1.10 ms | on_target | 287.00 us | 432.00 us | 377.00 us | 1.90 ms | 813.00 us | 918.00 us | 623.00 us | 5415 | 10 | 10 | 27279 | 6 | 51.24% | 53.84% | 4 | 1 | 18632 | 5995 | 12067 | 570 | 17792 | 13294 | 13294 | 0 | 0 | 657 | 580 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.53 ms | on_target | 631.00 us | 464.00 us | 431.00 us | 1.47 ms | 469.00 us | 886.00 us | 569.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 70.99% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 2 | 998.00 us | on_target | 392.00 us | 401.00 us | 204.00 us | 2.00 ms | 708.00 us | 949.00 us | 796.00 us | 2968 | 6 | 6 | 12247 | 4 | 85.60% | 76.96% | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |
| 104 | 892.00 us | on_target | 331.00 us | 348.00 us | 211.00 us | 2.11 ms | 769.00 us | 1.00 ms | 789.00 us | 3583 | 6 | 6 | 16331 | 3 | 43.04% | 49.28% | 3 | 1 | 14762 | 3981 | 10401 | 380 | 13942 | 11217 | 11217 | 0 | 0 | 436 | 398 |
| 96 | 862.00 us | on_target | 329.00 us | 365.00 us | 166.00 us | 2.14 ms | 771.00 us | 985.00 us | 834.00 us | 3979 | 6 | 6 | 13733 | 4 | 58.71% | 59.03% | 2 | 2 | 15176 | 4444 | 10295 | 437 | 14361 | 11246 | 11246 | 0 | 0 | 514 | 465 |
| 49 | 1.26 ms | on_target | 324.00 us | 493.00 us | 443.00 us | 1.74 ms | 776.00 us | 857.00 us | 557.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.58% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 138 | 966.00 us | on_target | 324.00 us | 421.00 us | 220.00 us | 2.03 ms | 776.00 us | 929.00 us | 780.00 us | 5040 | 5 | 5 | 16328 | 3 | 54.00% | 58.18% | 2 | 1 | 18109 | 5517 | 12121 | 471 | 17305 | 13124 | 13124 | 0 | 0 | 532 | 477 |
| 11 | 1.17 ms | on_target | 323.00 us | 465.00 us | 382.00 us | 1.83 ms | 777.00 us | 885.00 us | 618.00 us | 3123 | 9 | 9 | 25207 | 7 | 69.29% | 68.06% | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 105 | 1.01 ms | on_target | 318.00 us | 378.00 us | 313.00 us | 1.99 ms | 782.00 us | 972.00 us | 687.00 us | 4147 | 9 | 9 | 23315 | 6 | 59.53% | 61.02% | 3 | 1 | 15906 | 4658 | 10790 | 458 | 15081 | 11793 | 11793 | 0 | 0 | 545 | 511 |
| 151 | 1.01 ms | on_target | 318.00 us | 345.00 us | 352.00 us | 1.99 ms | 782.00 us | 1.00 ms | 648.00 us | 3166 | 12 | 12 | 26367 | 8 | 55.85% | 55.96% | 4 | 1 | 14787 | 3689 | 10583 | 515 | 13977 | 11698 | 11698 | 0 | 0 | 600 | 523 |
| 82 | 853.00 us | on_target | 311.00 us | 399.00 us | 142.00 us | 2.15 ms | 789.00 us | 951.00 us | 858.00 us | 4197 | 4 | 4 | 9370 | 3 | 73.85% | 64.78% | 1 | 1 | 15321 | 4623 | 10308 | 390 | 14543 | 11166 | 11166 | 0 | 0 | 468 | 426 |
| 125 | 950.00 us | on_target | 308.00 us | 435.00 us | 206.00 us | 2.05 ms | 792.00 us | 915.00 us | 794.00 us | 4891 | 7 | 7 | 16518 | 3 | 41.13% | 45.14% | 4 | 0 | 18036 | 5437 | 12060 | 539 | 17196 | 13207 | 13207 | 0 | 0 | 608 | 546 |
| 158 | 1.04 ms | on_target | 308.00 us | 398.00 us | 329.00 us | 1.96 ms | 792.00 us | 952.00 us | 671.00 us | 4705 | 11 | 11 | 24990 | 6 | 56.56% | 57.44% | 5 | 0 | 17008 | 5305 | 11136 | 567 | 16191 | 12385 | 12385 | 0 | 0 | 682 | 600 |
| 178 | 996.00 us | on_target | 308.00 us | 389.00 us | 299.00 us | 2.00 ms | 792.00 us | 961.00 us | 701.00 us | 3958 | 10 | 10 | 22828 | 6 | 49.90% | 56.52% | 4 | 1 | 17335 | 4538 | 12256 | 541 | 16506 | 13452 | 13452 | 0 | 0 | 655 | 580 |
| 196 | 836.00 us | on_target | 308.00 us | 392.00 us | 135.00 us | 2.16 ms | 792.00 us | 958.00 us | 865.00 us | 4200 | 4 | 4 | 13609 | 2 | 27.42% | 39.25% | 2 | 2 | 17430 | 4748 | 12139 | 543 | 16596 | 13328 | 13328 | 0 | 0 | 646 | 548 |
| 155 | 1.10 ms | on_target | 287.00 us | 432.00 us | 377.00 us | 1.90 ms | 813.00 us | 918.00 us | 623.00 us | 5415 | 10 | 10 | 27279 | 6 | 51.24% | 53.84% | 4 | 1 | 18632 | 5995 | 12067 | 570 | 17792 | 13294 | 13294 | 0 | 0 | 657 | 580 |
| 87 | 813.00 us | on_target | 273.00 us | 382.00 us | 157.00 us | 2.19 ms | 827.00 us | 968.00 us | 843.00 us | 3023 | 5 | 5 | 11522 | 4 | 77.43% | 73.24% | 1 | 1 | 13505 | 3449 | 9670 | 386 | 12692 | 10526 | 10526 | 0 | 0 | 470 | 426 |
| 44 | 996.00 us | on_target | 272.00 us | 433.00 us | 290.00 us | 2.00 ms | 828.00 us | 917.00 us | 710.00 us | 4328 | 7 | 7 | 18036 | 7 | 100.00% | 86.20% | 0 | 0 | 18720 | 4818 | 13443 | 459 | 17903 | 14431 | 14431 | 0 | 0 | 529 | 490 |
| 16 | 895.00 us | on_target | 270.00 us | 369.00 us | 255.00 us | 2.10 ms | 830.00 us | 981.00 us | 745.00 us | 3090 | 8 | 8 | 17698 | 8 | 100.00% | 84.31% | 0 | 0 | 16747 | 3600 | 12711 | 436 | 15931 | 13683 | 13683 | 0 | 0 | 536 | 510 |
| 39 | 986.00 us | on_target | 270.00 us | 537.00 us | 179.00 us | 2.01 ms | 830.00 us | 813.00 us | 821.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.68% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 48 | 1.14 ms | on_target | 270.00 us | 455.00 us | 418.00 us | 1.86 ms | 830.00 us | 895.00 us | 582.00 us | 5097 | 8 | 8 | 18476 | 6 | 86.20% | 73.68% | 2 | 1 | 20139 | 5620 | 14033 | 486 | 19331 | 15093 | 15093 | 0 | 0 | 574 | 523 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.40 ms | on_target | 258.00 us | 627.00 us | 515.00 us | 1.60 ms | 842.00 us | 723.00 us | 485.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.94% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 986.00 us | on_target | 270.00 us | 537.00 us | 179.00 us | 2.01 ms | 830.00 us | 813.00 us | 821.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.68% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 124 | 1.20 ms | on_target | 262.00 us | 537.00 us | 402.00 us | 1.80 ms | 838.00 us | 813.00 us | 598.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.40% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 28 | 1.14 ms | on_target | 265.00 us | 531.00 us | 337.00 us | 1.86 ms | 835.00 us | 819.00 us | 663.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 78.33% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 121 | 1.28 ms | on_target | 257.00 us | 531.00 us | 490.00 us | 1.72 ms | 843.00 us | 819.00 us | 510.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 69.59% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 37 | 1.06 ms | on_target | 259.00 us | 528.00 us | 272.00 us | 1.94 ms | 841.00 us | 822.00 us | 728.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.73% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 120 | 1.04 ms | on_target | 246.00 us | 526.00 us | 267.00 us | 1.96 ms | 854.00 us | 824.00 us | 733.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 83.89% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 29 | 988.00 us | on_target | 257.00 us | 522.00 us | 208.00 us | 2.01 ms | 843.00 us | 828.00 us | 792.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.36% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 1.01 ms | on_target | 257.00 us | 515.00 us | 236.00 us | 1.99 ms | 843.00 us | 835.00 us | 764.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.11% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 32 | 910.00 us | on_target | 259.00 us | 511.00 us | 139.00 us | 2.09 ms | 841.00 us | 839.00 us | 861.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.89% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 40 | 1.02 ms | on_target | 265.00 us | 508.00 us | 251.00 us | 1.98 ms | 835.00 us | 842.00 us | 749.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.92% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 30 | 1.08 ms | on_target | 265.00 us | 507.00 us | 303.00 us | 1.92 ms | 835.00 us | 843.00 us | 697.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 85.14% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.22 ms | on_target | 261.00 us | 505.00 us | 456.00 us | 1.78 ms | 839.00 us | 845.00 us | 544.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 79.38% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 113 | 1.08 ms | on_target | 251.00 us | 505.00 us | 328.00 us | 1.92 ms | 849.00 us | 845.00 us | 672.00 us | 5440 | 8 | 8 | 23637 | 5 | 65.82% | 63.71% | 3 | 1 | 19526 | 5999 | 13027 | 500 | 18698 | 14124 | 14124 | 0 | 0 | 597 | 559 |
| 36 | 1.10 ms | on_target | 258.00 us | 500.00 us | 341.00 us | 1.90 ms | 842.00 us | 850.00 us | 659.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 77.41% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 49 | 1.26 ms | on_target | 324.00 us | 493.00 us | 443.00 us | 1.74 ms | 776.00 us | 857.00 us | 557.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.58% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 34 | 1.09 ms | on_target | 257.00 us | 492.00 us | 346.00 us | 1.91 ms | 843.00 us | 858.00 us | 654.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.16% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 35 | 1.03 ms | on_target | 265.00 us | 490.00 us | 274.00 us | 1.97 ms | 835.00 us | 860.00 us | 726.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.18% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 982.00 us | on_target | 263.00 us | 484.00 us | 234.00 us | 2.02 ms | 837.00 us | 866.00 us | 766.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.66% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 154 | 1.01 ms | on_target | 256.00 us | 484.00 us | 267.00 us | 1.99 ms | 844.00 us | 866.00 us | 733.00 us | 5414 | 7 | 7 | 20709 | 5 | 59.69% | 60.67% | 2 | 1 | 19032 | 5978 | 12498 | 556 | 18213 | 13692 | 13692 | 0 | 0 | 638 | 564 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.37 ms | on_target | 268.00 us | 383.00 us | 715.00 us | 1.63 ms | 832.00 us | 967.00 us | 285.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.93% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 38 | 1.40 ms | on_target | 258.00 us | 627.00 us | 515.00 us | 1.60 ms | 842.00 us | 723.00 us | 485.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.94% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 161 | 1.15 ms | on_target | 249.00 us | 393.00 us | 510.00 us | 1.85 ms | 851.00 us | 957.00 us | 490.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 40.58% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 1.11 ms | on_target | 249.00 us | 355.00 us | 505.00 us | 1.89 ms | 851.00 us | 995.00 us | 495.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 74.05% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 20 | 1.20 ms | on_target | 256.00 us | 442.00 us | 504.00 us | 1.80 ms | 844.00 us | 908.00 us | 496.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 72.61% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 1.28 ms | on_target | 257.00 us | 531.00 us | 490.00 us | 1.72 ms | 843.00 us | 819.00 us | 510.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 69.59% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 117 | 1.22 ms | on_target | 266.00 us | 473.00 us | 484.00 us | 1.78 ms | 834.00 us | 877.00 us | 516.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 71.90% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 13 | 1.13 ms | on_target | 263.00 us | 385.00 us | 483.00 us | 1.87 ms | 837.00 us | 965.00 us | 517.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 64.59% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 116 | 1.16 ms | on_target | 250.00 us | 431.00 us | 476.00 us | 1.84 ms | 850.00 us | 919.00 us | 524.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 82.77% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 27 | 1.22 ms | on_target | 261.00 us | 505.00 us | 456.00 us | 1.78 ms | 839.00 us | 845.00 us | 544.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 79.38% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 77 | 1.06 ms | on_target | 247.00 us | 361.00 us | 452.00 us | 1.94 ms | 853.00 us | 989.00 us | 548.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 77.43% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 49 | 1.26 ms | on_target | 324.00 us | 493.00 us | 443.00 us | 1.74 ms | 776.00 us | 857.00 us | 557.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.58% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 1.10 ms | on_target | 251.00 us | 408.00 us | 437.00 us | 1.90 ms | 849.00 us | 942.00 us | 563.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.62% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 0 | 1.53 ms | on_target | 631.00 us | 464.00 us | 431.00 us | 1.47 ms | 469.00 us | 886.00 us | 569.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 70.99% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 48 | 1.14 ms | on_target | 270.00 us | 455.00 us | 418.00 us | 1.86 ms | 830.00 us | 895.00 us | 582.00 us | 5097 | 8 | 8 | 18476 | 6 | 86.20% | 73.68% | 2 | 1 | 20139 | 5620 | 14033 | 486 | 19331 | 15093 | 15093 | 0 | 0 | 574 | 523 |
| 150 | 1.08 ms | on_target | 249.00 us | 413.00 us | 416.00 us | 1.92 ms | 851.00 us | 937.00 us | 584.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 74.03% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 159 | 1.07 ms | on_target | 260.00 us | 408.00 us | 405.00 us | 1.93 ms | 840.00 us | 942.00 us | 595.00 us | 4643 | 12 | 12 | 26828 | 7 | 57.62% | 61.72% | 5 | 0 | 17262 | 5303 | 11355 | 604 | 16456 | 12680 | 12680 | 0 | 0 | 721 | 660 |
| 191 | 994.00 us | on_target | 249.00 us | 341.00 us | 403.00 us | 2.01 ms | 851.00 us | 1.01 ms | 597.00 us | 3270 | 7 | 7 | 26530 | 5 | 66.61% | 72.45% | 2 | 2 | 15570 | 3835 | 11184 | 551 | 14733 | 12383 | 12383 | 0 | 0 | 648 | 565 |
| 124 | 1.20 ms | on_target | 262.00 us | 537.00 us | 402.00 us | 1.80 ms | 838.00 us | 813.00 us | 598.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.40% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 153 | 1.07 ms | on_target | 245.00 us | 419.00 us | 401.00 us | 1.93 ms | 855.00 us | 931.00 us | 599.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 65.83% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.28 ms | on_target | 257.00 us | 531.00 us | 490.00 us | 1.72 ms | 843.00 us | 819.00 us | 510.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 69.59% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.37 ms | on_target | 268.00 us | 383.00 us | 715.00 us | 1.63 ms | 832.00 us | 967.00 us | 285.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.93% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.22 ms | on_target | 266.00 us | 473.00 us | 484.00 us | 1.78 ms | 834.00 us | 877.00 us | 516.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 71.90% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.20 ms | on_target | 262.00 us | 537.00 us | 402.00 us | 1.80 ms | 838.00 us | 813.00 us | 598.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.40% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 1.04 ms | on_target | 270.00 us | 373.00 us | 400.00 us | 1.96 ms | 830.00 us | 977.00 us | 600.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 64.25% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 1.01 ms | on_target | 250.00 us | 405.00 us | 359.00 us | 1.99 ms | 850.00 us | 945.00 us | 641.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 55.71% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.16 ms | on_target | 250.00 us | 431.00 us | 476.00 us | 1.84 ms | 850.00 us | 919.00 us | 524.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 82.77% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.15 ms | on_target | 249.00 us | 393.00 us | 510.00 us | 1.85 ms | 851.00 us | 957.00 us | 490.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 40.58% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 937.00 us | on_target | 245.00 us | 359.00 us | 332.00 us | 2.06 ms | 855.00 us | 991.00 us | 668.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 60.54% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.11 ms | on_target | 249.00 us | 355.00 us | 505.00 us | 1.89 ms | 851.00 us | 995.00 us | 495.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 74.05% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.10 ms | on_target | 251.00 us | 408.00 us | 437.00 us | 1.90 ms | 849.00 us | 942.00 us | 563.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.62% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.13 ms | on_target | 263.00 us | 385.00 us | 483.00 us | 1.87 ms | 837.00 us | 965.00 us | 517.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 64.59% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.03 ms | on_target | 250.00 us | 379.00 us | 397.00 us | 1.97 ms | 850.00 us | 971.00 us | 603.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 55.66% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.20 ms | on_target | 256.00 us | 442.00 us | 504.00 us | 1.80 ms | 844.00 us | 908.00 us | 496.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 72.61% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.26 ms | on_target | 324.00 us | 493.00 us | 443.00 us | 1.74 ms | 776.00 us | 857.00 us | 557.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.58% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.40 ms | on_target | 258.00 us | 627.00 us | 515.00 us | 1.60 ms | 842.00 us | 723.00 us | 485.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.94% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 1.01 ms | on_target | 261.00 us | 371.00 us | 376.00 us | 1.99 ms | 839.00 us | 979.00 us | 624.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 82.44% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 1.08 ms | on_target | 249.00 us | 413.00 us | 416.00 us | 1.92 ms | 851.00 us | 937.00 us | 584.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 74.03% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 910.00 us | on_target | 253.00 us | 348.00 us | 308.00 us | 2.09 ms | 847.00 us | 1.00 ms | 692.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 51.62% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.10 ms | on_target | 247.00 us | 458.00 us | 396.00 us | 1.90 ms | 853.00 us | 892.00 us | 604.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.53% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.40 ms | on_target | 258.00 us | 627.00 us | 515.00 us | 1.60 ms | 842.00 us | 723.00 us | 485.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.94% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 986.00 us | on_target | 270.00 us | 537.00 us | 179.00 us | 2.01 ms | 830.00 us | 813.00 us | 821.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.68% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.14 ms | on_target | 265.00 us | 531.00 us | 337.00 us | 1.86 ms | 835.00 us | 819.00 us | 663.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 78.33% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 988.00 us | on_target | 257.00 us | 522.00 us | 208.00 us | 2.01 ms | 843.00 us | 828.00 us | 792.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.36% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.06 ms | on_target | 259.00 us | 528.00 us | 272.00 us | 1.94 ms | 841.00 us | 822.00 us | 728.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.73% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 1.01 ms | on_target | 257.00 us | 515.00 us | 236.00 us | 1.99 ms | 843.00 us | 835.00 us | 764.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.11% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.10 ms | on_target | 247.00 us | 458.00 us | 396.00 us | 1.90 ms | 853.00 us | 892.00 us | 604.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.53% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.08 ms | on_target | 265.00 us | 507.00 us | 303.00 us | 1.92 ms | 835.00 us | 843.00 us | 697.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 85.14% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 1.02 ms | on_target | 265.00 us | 508.00 us | 251.00 us | 1.98 ms | 835.00 us | 842.00 us | 749.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.92% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.20 ms | on_target | 262.00 us | 537.00 us | 402.00 us | 1.80 ms | 838.00 us | 813.00 us | 598.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.40% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.05 ms | on_target | 248.00 us | 454.00 us | 348.00 us | 1.95 ms | 852.00 us | 896.00 us | 652.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 63.50% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 910.00 us | on_target | 259.00 us | 511.00 us | 139.00 us | 2.09 ms | 841.00 us | 839.00 us | 861.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.89% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 956.00 us | on_target | 248.00 us | 467.00 us | 239.00 us | 2.04 ms | 852.00 us | 883.00 us | 761.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.90% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 966.00 us | on_target | 246.00 us | 455.00 us | 264.00 us | 2.03 ms | 854.00 us | 895.00 us | 736.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 54.16% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.22 ms | on_target | 261.00 us | 505.00 us | 456.00 us | 1.78 ms | 839.00 us | 845.00 us | 544.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 79.38% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.10 ms | on_target | 258.00 us | 500.00 us | 341.00 us | 1.90 ms | 842.00 us | 850.00 us | 659.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 77.41% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.05 ms | on_target | 254.00 us | 441.00 us | 358.00 us | 1.95 ms | 846.00 us | 909.00 us | 642.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 67.59% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 1.04 ms | on_target | 246.00 us | 526.00 us | 267.00 us | 1.96 ms | 854.00 us | 824.00 us | 733.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 83.89% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 1.03 ms | on_target | 265.00 us | 490.00 us | 274.00 us | 1.97 ms | 835.00 us | 860.00 us | 726.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.18% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 982.00 us | on_target | 263.00 us | 484.00 us | 234.00 us | 2.02 ms | 837.00 us | 866.00 us | 766.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.66% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.40 ms | on_target | 258.00 us | 627.00 us | 515.00 us | 1.60 ms | 842.00 us | 723.00 us | 485.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.94% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 986.00 us | on_target | 270.00 us | 537.00 us | 179.00 us | 2.01 ms | 830.00 us | 813.00 us | 821.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.68% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.14 ms | on_target | 265.00 us | 531.00 us | 337.00 us | 1.86 ms | 835.00 us | 819.00 us | 663.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 78.33% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.06 ms | on_target | 259.00 us | 528.00 us | 272.00 us | 1.94 ms | 841.00 us | 822.00 us | 728.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.73% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 988.00 us | on_target | 257.00 us | 522.00 us | 208.00 us | 2.01 ms | 843.00 us | 828.00 us | 792.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.36% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 1.01 ms | on_target | 257.00 us | 515.00 us | 236.00 us | 1.99 ms | 843.00 us | 835.00 us | 764.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.11% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.08 ms | on_target | 265.00 us | 507.00 us | 303.00 us | 1.92 ms | 835.00 us | 843.00 us | 697.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 85.14% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.22 ms | on_target | 261.00 us | 505.00 us | 456.00 us | 1.78 ms | 839.00 us | 845.00 us | 544.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 79.38% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 1.03 ms | on_target | 265.00 us | 490.00 us | 274.00 us | 1.97 ms | 835.00 us | 860.00 us | 726.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.18% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 910.00 us | on_target | 259.00 us | 511.00 us | 139.00 us | 2.09 ms | 841.00 us | 839.00 us | 861.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.89% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.10 ms | on_target | 258.00 us | 500.00 us | 341.00 us | 1.90 ms | 842.00 us | 850.00 us | 659.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 77.41% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.09 ms | on_target | 257.00 us | 492.00 us | 346.00 us | 1.91 ms | 843.00 us | 858.00 us | 654.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.16% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 982.00 us | on_target | 263.00 us | 484.00 us | 234.00 us | 2.02 ms | 837.00 us | 866.00 us | 766.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.66% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 1.02 ms | on_target | 265.00 us | 508.00 us | 251.00 us | 1.98 ms | 835.00 us | 842.00 us | 749.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.92% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.20 ms | on_target | 262.00 us | 537.00 us | 402.00 us | 1.80 ms | 838.00 us | 813.00 us | 598.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.40% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.10 ms | on_target | 247.00 us | 458.00 us | 396.00 us | 1.90 ms | 853.00 us | 892.00 us | 604.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.53% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 956.00 us | on_target | 248.00 us | 467.00 us | 239.00 us | 2.04 ms | 852.00 us | 883.00 us | 761.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.90% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 926.00 us | on_target | 261.00 us | 455.00 us | 209.00 us | 2.07 ms | 839.00 us | 895.00 us | 791.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.77% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 1.04 ms | on_target | 246.00 us | 526.00 us | 267.00 us | 1.96 ms | 854.00 us | 824.00 us | 733.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 83.89% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 979.00 us | on_target | 256.00 us | 467.00 us | 255.00 us | 2.02 ms | 844.00 us | 883.00 us | 745.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 68.23% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

