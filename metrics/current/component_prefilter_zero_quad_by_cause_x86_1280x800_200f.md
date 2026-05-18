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
| estimated_total | 905.47 us | 900.46 us | 1.11 ms | 1.41 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 259.78 us | 254.97 us | 268.54 us | 643.46 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 392.90 us | 385.24 us | 479.23 us | 590.35 us |
| run_length_ccl_scan | 377.44 us | 368.99 us | 459.10 us | 565.29 us |
| run_length_ccl_finalize | 15.16 us | 14.91 us | 20.64 us | 24.73 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 15.16 us | 14.91 us | 20.64 us | 24.73 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 252.79 us | 243.13 us | 423.23 us | 667.01 us |
| roi_decode | 3.58 us | 3.26 us | 7.04 us | 12.34 us |
| roi_prefilter_candidate_decode_total | 256.50 us | 247.95 us | 432.42 us | 670.32 us |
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
| real max | 1.41 ms |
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
| total | 0 | 1.41 ms | 643.00 us | 433.00 us | 337.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 64.68% | 3389 |
| ccl | 38 | 1.32 ms | 258.00 us | 590.00 us | 477.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 80.29% | 7905 |
| roi | 3 | 1.28 ms | 252.00 us | 362.00 us | 667.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 82.30% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.41 ms | 433.00 us | 337.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | 590.00 us | 477.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.28 ms | 362.00 us | 667.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.28 ms | 252.00 us | 362.00 us | 667.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 82.30% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 199 | 1.11 ms | 259.00 us | 360.00 us | 490.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 72.85% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 161 | 1.14 ms | 252.00 us | 397.00 us | 486.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 39.91% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 121 | 1.15 ms | 253.00 us | 443.00 us | 453.00 us | 12 | 62970 | 8 | 57681 | 7210 | 38640 | 6 | 88.21% | 68.43% | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 20 | 1.12 ms | 252.00 us | 417.00 us | 451.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 71.17% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 13 | 1.05 ms | 252.00 us | 351.00 us | 443.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 63.88% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 117 | 1.09 ms | 252.00 us | 407.00 us | 432.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 72.91% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 160 | 1.08 ms | 254.00 us | 400.00 us | 423.00 us | 9 | 36760 | 8 | 35434 | 4429 | 19440 | 3 | 14.62% | 17.73% | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 150 | 1.03 ms | 261.00 us | 361.00 us | 407.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 73.21% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 77 | 991.00 us | 263.00 us | 343.00 us | 384.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 76.04% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |
| 157 | 1.02 ms | 253.00 us | 378.00 us | 384.00 us | 12 | 34474 | 12 | 34474 | 2872 | 11520 | 7 | 65.89% | 56.51% | 5 | 4482 | 16723 | 29.73% | 67.46% | 2.79% |
| 163 | 1.01 ms | 251.00 us | 376.00 us | 379.00 us | 10 | 28709 | 10 | 28709 | 2870 | 7242 | 9 | 92.00% | 78.36% | 1 | 4382 | 16354 | 30.24% | 66.46% | 3.28% |
| 130 | 988.00 us | 251.00 us | 361.00 us | 375.00 us | 9 | 43921 | 9 | 43921 | 4880 | 26565 | 6 | 81.18% | 62.66% | 3 | 3807 | 15991 | 27.62% | 68.76% | 3.61% |
| 164 | 992.00 us | 259.00 us | 366.00 us | 366.00 us | 11 | 28866 | 11 | 28866 | 2624 | 6900 | 9 | 81.06% | 72.13% | 2 | 4197 | 16042 | 29.49% | 67.28% | 3.21% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 667.00 us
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
- roi_time: 667.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 162.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.28% | 31.60% |
| 2 | 137.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 20.53% | 25.59% |
| 3 | 45.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.74% | 7.12% |
| 4 | 35.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.24% | 5.47% |
| 5 | 34.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.09% | 5.21% |
| 6 | 25.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.74% | 4.01% |
| 7 | 24.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.59% | 4.10% |
| 8 | 24.00 us | 1974 | 415 | 21.02% | 92 | 372 | 2 | 40 | 0 | 3.59% | 3.81% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 27.94 ms | 82.03% | 367 | 6.12 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 34.05 ms | 25.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.88 ms | 64.49% | 72 | 2.13 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 6.01 ms | 44.00 us | 7 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 896.00 us | 71.11% | 2 | 364.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.26 ms | 157.00 us | 5 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 190.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.58% | 0.58% |
| 2 | 162.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.49% | 1.07% |
| 3 | 159.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.48% | 1.56% |
| 4 | 155.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.47% | 2.03% |
| 5 | 144.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.44% | 2.47% |
| 6 | 137.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.41% | 2.89% |
| 7 | 135.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.41% | 3.30% |
| 8 | 115.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.35% | 3.65% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.28 ms | 667.00 us | 549.00 us | 82.30% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 1.32 ms | 477.00 us | 383.00 us | 80.29% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 1.11 ms | 490.00 us | 357.00 us | 72.85% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 1.17 ms | 443.00 us | 356.00 us | 80.36% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 27 | 1.15 ms | 412.00 us | 322.00 us | 78.15% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 6 | 20 | 1.12 ms | 451.00 us | 321.00 us | 71.17% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 7 | 117 | 1.09 ms | 432.00 us | 315.00 us | 72.91% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 8 | 121 | 1.15 ms | 453.00 us | 310.00 us | 68.43% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 116 | 1.05 ms | 377.00 us | 302.00 us | 80.10% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 150 | 1.03 ms | 407.00 us | 298.00 us | 73.21% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |
| 11 | 163 | 1.01 ms | 379.00 us | 297.00 us | 78.36% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 70 | 1.04 ms | 372.00 us | 295.00 us | 79.30% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 549.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 383.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 357.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 356.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 27 | 322.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 6 | 20 | 321.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 7 | 117 | 315.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 8 | 121 | 310.00 us | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.74 ms | 83.00 us | 32.00 us | 196.00 us |
| 4-7 | 125 | 672 | 1751330 | 20.83 ms | 166.00 us | 31.00 us | 315.00 us |
| 8-11 | 29 | 259 | 639834 | 7.82 ms | 269.00 us | 30.00 us | 549.00 us |
| 12+ | 1 | 12 | 26041 | 322.00 us | 322.00 us | 26.00 us | 322.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 13.71 us | 12.00 us | 24.00 us | 86.00 us | 14.51 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 13.60 us | 12.00 us | 24.00 us | 85.00 us | 14.39 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.56 us | 12.00 us | 23.00 us | 93.00 us | 14.35 ms |
| quad_filter | 1.75 us | 2.00 us | 3.00 us | 10.00 us | 1.85 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.3092 |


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
| 0 | 1.41 ms | on_target | 643.00 us | 433.00 us | 337.00 us | 1.59 ms | 457.00 us | 917.00 us | 663.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 64.68% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 38 | 1.32 ms | on_target | 258.00 us | 590.00 us | 477.00 us | 1.68 ms | 842.00 us | 760.00 us | 523.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.29% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 1.28 ms | on_target | 252.00 us | 362.00 us | 667.00 us | 1.72 ms | 848.00 us | 988.00 us | 333.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.30% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 49 | 1.17 ms | on_target | 264.00 us | 461.00 us | 443.00 us | 1.83 ms | 836.00 us | 889.00 us | 557.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.36% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 37 | 1.15 ms | on_target | 319.00 us | 584.00 us | 249.00 us | 1.85 ms | 781.00 us | 766.00 us | 751.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.69% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 121 | 1.15 ms | on_target | 253.00 us | 443.00 us | 453.00 us | 1.85 ms | 847.00 us | 907.00 us | 547.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.43% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 27 | 1.15 ms | on_target | 251.00 us | 482.00 us | 412.00 us | 1.85 ms | 849.00 us | 868.00 us | 588.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.15% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 161 | 1.14 ms | on_target | 252.00 us | 397.00 us | 486.00 us | 1.86 ms | 848.00 us | 953.00 us | 514.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.91% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 1.12 ms | on_target | 252.00 us | 417.00 us | 451.00 us | 1.88 ms | 848.00 us | 933.00 us | 549.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.17% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 199 | 1.11 ms | on_target | 259.00 us | 360.00 us | 490.00 us | 1.89 ms | 841.00 us | 990.00 us | 510.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 72.85% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 117 | 1.09 ms | on_target | 252.00 us | 407.00 us | 432.00 us | 1.91 ms | 848.00 us | 943.00 us | 568.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.91% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 169 | 1.09 ms | on_target | 252.00 us | 459.00 us | 379.00 us | 1.91 ms | 848.00 us | 891.00 us | 621.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.56% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 124 | 1.09 ms | on_target | 251.00 us | 457.00 us | 381.00 us | 1.91 ms | 849.00 us | 893.00 us | 619.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.63% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 160 | 1.08 ms | on_target | 254.00 us | 400.00 us | 423.00 us | 1.92 ms | 846.00 us | 950.00 us | 577.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.73% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 45 | 1.07 ms | on_target | 263.00 us | 451.00 us | 359.00 us | 1.93 ms | 837.00 us | 899.00 us | 641.00 us | 4728 | 11 | 11 | 24303 | 8 | 84.24% | 73.53% | 3 | 1 | 19890 | 5250 | 14131 | 509 | 19074 | 15215 | 15215 | 0 | 0 | 575 | 522 |
| 153 | 1.07 ms | on_target | 253.00 us | 416.00 us | 399.00 us | 1.93 ms | 847.00 us | 934.00 us | 601.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 65.91% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 28 | 1.06 ms | on_target | 251.00 us | 501.00 us | 303.00 us | 1.94 ms | 849.00 us | 849.00 us | 697.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 77.22% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 13 | 1.05 ms | on_target | 252.00 us | 351.00 us | 443.00 us | 1.95 ms | 848.00 us | 999.00 us | 557.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.88% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 116 | 1.05 ms | on_target | 256.00 us | 412.00 us | 377.00 us | 1.95 ms | 844.00 us | 938.00 us | 623.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 80.10% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 70 | 1.04 ms | on_target | 263.00 us | 408.00 us | 372.00 us | 1.96 ms | 837.00 us | 942.00 us | 628.00 us | 4667 | 10 | 10 | 25338 | 9 | 91.28% | 79.30% | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.41 ms | on_target | 643.00 us | 433.00 us | 337.00 us | 1.59 ms | 457.00 us | 917.00 us | 663.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 64.68% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 37 | 1.15 ms | on_target | 319.00 us | 584.00 us | 249.00 us | 1.85 ms | 781.00 us | 766.00 us | 751.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.69% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 86 | 881.00 us | on_target | 273.00 us | 319.00 us | 287.00 us | 2.12 ms | 827.00 us | 1.03 ms | 713.00 us | 3141 | 10 | 10 | 21648 | 7 | 70.30% | 67.94% | 3 | 1 | 13689 | 3643 | 9592 | 454 | 12888 | 10598 | 10598 | 0 | 0 | 552 | 502 |
| 71 | 916.00 us | on_target | 272.00 us | 378.00 us | 265.00 us | 2.08 ms | 828.00 us | 972.00 us | 735.00 us | 4170 | 8 | 8 | 18936 | 7 | 88.08% | 76.98% | 1 | 0 | 15944 | 4591 | 10960 | 393 | 15120 | 11809 | 11809 | 0 | 0 | 456 | 421 |
| 43 | 872.00 us | on_target | 270.00 us | 420.00 us | 181.00 us | 2.13 ms | 830.00 us | 930.00 us | 819.00 us | 4305 | 5 | 5 | 11738 | 4 | 91.05% | 78.45% | 1 | 0 | 18528 | 4837 | 13210 | 481 | 17697 | 14269 | 14269 | 0 | 0 | 578 | 532 |
| 147 | 871.00 us | on_target | 270.00 us | 370.00 us | 230.00 us | 2.13 ms | 830.00 us | 980.00 us | 770.00 us | 3855 | 8 | 8 | 18767 | 6 | 63.83% | 62.60% | 2 | 2 | 15472 | 4431 | 10468 | 573 | 14661 | 11696 | 11696 | 0 | 0 | 655 | 576 |
| 51 | 987.00 us | on_target | 269.00 us | 448.00 us | 269.00 us | 2.01 ms | 831.00 us | 902.00 us | 731.00 us | 5086 | 8 | 8 | 18143 | 6 | 84.70% | 75.09% | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 46 | 958.00 us | on_target | 268.00 us | 446.00 us | 242.00 us | 2.04 ms | 832.00 us | 904.00 us | 758.00 us | 4640 | 7 | 7 | 16349 | 5 | 85.69% | 76.03% | 2 | 0 | 19906 | 5183 | 14196 | 527 | 19106 | 15316 | 15316 | 0 | 0 | 593 | 543 |
| 105 | 939.00 us | on_target | 268.00 us | 368.00 us | 302.00 us | 2.06 ms | 832.00 us | 982.00 us | 698.00 us | 4147 | 9 | 9 | 23315 | 6 | 59.53% | 60.26% | 3 | 1 | 15906 | 4658 | 10790 | 458 | 15081 | 11793 | 11793 | 0 | 0 | 545 | 511 |
| 148 | 835.00 us | on_target | 268.00 us | 352.00 us | 214.00 us | 2.17 ms | 832.00 us | 998.00 us | 786.00 us | 3412 | 7 | 7 | 16471 | 5 | 59.41% | 63.08% | 2 | 2 | 14768 | 4000 | 10222 | 546 | 13952 | 11421 | 11421 | 0 | 0 | 653 | 588 |
| 151 | 949.00 us | on_target | 268.00 us | 341.00 us | 340.00 us | 2.05 ms | 832.00 us | 1.01 ms | 660.00 us | 3166 | 12 | 12 | 26367 | 8 | 55.85% | 55.29% | 4 | 1 | 14787 | 3689 | 10583 | 515 | 13977 | 11698 | 11698 | 0 | 0 | 600 | 523 |
| 154 | 966.00 us | on_target | 268.00 us | 431.00 us | 266.00 us | 2.03 ms | 832.00 us | 919.00 us | 734.00 us | 5414 | 7 | 7 | 20709 | 5 | 59.69% | 60.15% | 2 | 1 | 19032 | 5978 | 12498 | 556 | 18213 | 13692 | 13692 | 0 | 0 | 638 | 564 |
| 4 | 852.00 us | on_target | 267.00 us | 355.00 us | 229.00 us | 2.15 ms | 833.00 us | 995.00 us | 771.00 us | 2664 | 8 | 8 | 15958 | 6 | 88.60% | 76.85% | 2 | 0 | 17673 | 3174 | 14009 | 490 | 16826 | 15081 | 15081 | 0 | 0 | 582 | 510 |
| 68 | 972.00 us | on_target | 267.00 us | 428.00 us | 276.00 us | 2.03 ms | 833.00 us | 922.00 us | 724.00 us | 5284 | 9 | 9 | 19327 | 7 | 81.28% | 72.82% | 2 | 1 | 18358 | 5732 | 12184 | 442 | 17522 | 13124 | 13124 | 0 | 0 | 498 | 448 |
| 64 | 773.00 us | on_target | 266.00 us | 394.00 us | 111.00 us | 2.23 ms | 834.00 us | 956.00 us | 889.00 us | 4211 | 4 | 4 | 7817 | 3 | 74.09% | 68.46% | 1 | 1 | 16941 | 4684 | 11801 | 456 | 16109 | 12772 | 12772 | 0 | 0 | 515 | 473 |
| 80 | 777.00 us | on_target | 266.00 us | 388.00 us | 122.00 us | 2.22 ms | 834.00 us | 962.00 us | 878.00 us | 4750 | 4 | 4 | 10333 | 2 | 53.02% | 54.91% | 2 | 1 | 16609 | 5184 | 11019 | 406 | 15796 | 11904 | 11904 | 0 | 0 | 479 | 434 |
| 85 | 715.00 us | on_target | 266.00 us | 328.00 us | 120.00 us | 2.29 ms | 834.00 us | 1.02 ms | 880.00 us | 3379 | 4 | 4 | 9494 | 2 | 47.33% | 55.00% | 2 | 2 | 13842 | 3897 | 9493 | 452 | 13032 | 10497 | 10497 | 0 | 0 | 552 | 518 |
| 104 | 805.00 us | on_target | 266.00 us | 339.00 us | 198.00 us | 2.19 ms | 834.00 us | 1.01 ms | 802.00 us | 3583 | 6 | 6 | 16331 | 3 | 43.04% | 49.49% | 3 | 1 | 14762 | 3981 | 10401 | 380 | 13942 | 11217 | 11217 | 0 | 0 | 436 | 398 |
| 47 | 997.00 us | on_target | 265.00 us | 445.00 us | 286.00 us | 2.00 ms | 835.00 us | 905.00 us | 714.00 us | 4780 | 8 | 8 | 20622 | 6 | 88.32% | 76.92% | 2 | 1 | 19770 | 5274 | 14038 | 458 | 18978 | 15042 | 15042 | 0 | 0 | 546 | 494 |
| 50 | 944.00 us | on_target | 265.00 us | 471.00 us | 207.00 us | 2.06 ms | 835.00 us | 879.00 us | 793.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.98% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 258.00 us | 590.00 us | 477.00 us | 1.68 ms | 842.00 us | 760.00 us | 523.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.29% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 37 | 1.15 ms | on_target | 319.00 us | 584.00 us | 249.00 us | 1.85 ms | 781.00 us | 766.00 us | 751.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.69% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 39 | 938.00 us | on_target | 253.00 us | 519.00 us | 164.00 us | 2.06 ms | 847.00 us | 831.00 us | 836.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 64.02% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.06 ms | on_target | 251.00 us | 501.00 us | 303.00 us | 1.94 ms | 849.00 us | 849.00 us | 697.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 77.22% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 940.00 us | on_target | 251.00 us | 496.00 us | 192.00 us | 2.06 ms | 849.00 us | 854.00 us | 808.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.12% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 40 | 988.00 us | on_target | 260.00 us | 492.00 us | 235.00 us | 2.01 ms | 840.00 us | 858.00 us | 765.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.08% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 31 | 960.00 us | on_target | 254.00 us | 489.00 us | 216.00 us | 2.04 ms | 846.00 us | 861.00 us | 784.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.31% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 27 | 1.15 ms | on_target | 251.00 us | 482.00 us | 412.00 us | 1.85 ms | 849.00 us | 868.00 us | 588.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.15% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 30 | 1.02 ms | on_target | 258.00 us | 481.00 us | 281.00 us | 1.98 ms | 842.00 us | 869.00 us | 719.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 85.40% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 32 | 860.00 us | on_target | 252.00 us | 479.00 us | 128.00 us | 2.14 ms | 848.00 us | 871.00 us | 872.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.37% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 35 | 983.00 us | on_target | 254.00 us | 474.00 us | 253.00 us | 2.02 ms | 846.00 us | 876.00 us | 747.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.70% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 50 | 944.00 us | on_target | 265.00 us | 471.00 us | 207.00 us | 2.06 ms | 835.00 us | 879.00 us | 793.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.98% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 36 | 1.03 ms | on_target | 256.00 us | 469.00 us | 306.00 us | 1.97 ms | 844.00 us | 881.00 us | 694.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.08% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.04 ms | on_target | 253.00 us | 463.00 us | 321.00 us | 1.96 ms | 847.00 us | 887.00 us | 679.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.17% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 41 | 862.00 us | on_target | 263.00 us | 463.00 us | 135.00 us | 2.14 ms | 837.00 us | 887.00 us | 865.00 us | 5428 | 5 | 5 | 8385 | 5 | 100.00% | 83.70% | 0 | 0 | 20105 | 5976 | 13624 | 505 | 19281 | 14713 | 14713 | 0 | 0 | 584 | 548 |
| 48 | 984.00 us | on_target | 263.00 us | 463.00 us | 257.00 us | 2.02 ms | 837.00 us | 887.00 us | 743.00 us | 5097 | 8 | 8 | 18476 | 6 | 86.20% | 74.31% | 2 | 1 | 20139 | 5620 | 14033 | 486 | 19331 | 15093 | 15093 | 0 | 0 | 574 | 523 |
| 49 | 1.17 ms | on_target | 264.00 us | 461.00 us | 443.00 us | 1.83 ms | 836.00 us | 889.00 us | 557.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.36% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 33 | 931.00 us | on_target | 255.00 us | 460.00 us | 215.00 us | 2.07 ms | 845.00 us | 890.00 us | 785.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.04% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 53 | 962.00 us | on_target | 259.00 us | 460.00 us | 242.00 us | 2.04 ms | 841.00 us | 890.00 us | 758.00 us | 5421 | 8 | 8 | 16169 | 7 | 90.36% | 78.92% | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 169 | 1.09 ms | on_target | 252.00 us | 459.00 us | 379.00 us | 1.91 ms | 848.00 us | 891.00 us | 621.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.56% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.28 ms | on_target | 252.00 us | 362.00 us | 667.00 us | 1.72 ms | 848.00 us | 988.00 us | 333.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.30% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 199 | 1.11 ms | on_target | 259.00 us | 360.00 us | 490.00 us | 1.89 ms | 841.00 us | 990.00 us | 510.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 72.85% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 161 | 1.14 ms | on_target | 252.00 us | 397.00 us | 486.00 us | 1.86 ms | 848.00 us | 953.00 us | 514.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.91% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 1.32 ms | on_target | 258.00 us | 590.00 us | 477.00 us | 1.68 ms | 842.00 us | 760.00 us | 523.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.29% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 1.15 ms | on_target | 253.00 us | 443.00 us | 453.00 us | 1.85 ms | 847.00 us | 907.00 us | 547.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.43% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 1.12 ms | on_target | 252.00 us | 417.00 us | 451.00 us | 1.88 ms | 848.00 us | 933.00 us | 549.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.17% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 1.05 ms | on_target | 252.00 us | 351.00 us | 443.00 us | 1.95 ms | 848.00 us | 999.00 us | 557.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.88% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 49 | 1.17 ms | on_target | 264.00 us | 461.00 us | 443.00 us | 1.83 ms | 836.00 us | 889.00 us | 557.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.36% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 117 | 1.09 ms | on_target | 252.00 us | 407.00 us | 432.00 us | 1.91 ms | 848.00 us | 943.00 us | 568.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.91% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 1.08 ms | on_target | 254.00 us | 400.00 us | 423.00 us | 1.92 ms | 846.00 us | 950.00 us | 577.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.73% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 1.15 ms | on_target | 251.00 us | 482.00 us | 412.00 us | 1.85 ms | 849.00 us | 868.00 us | 588.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.15% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 1.03 ms | on_target | 261.00 us | 361.00 us | 407.00 us | 1.97 ms | 839.00 us | 989.00 us | 593.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.21% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 1.07 ms | on_target | 253.00 us | 416.00 us | 399.00 us | 1.93 ms | 847.00 us | 934.00 us | 601.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 65.91% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 77 | 991.00 us | on_target | 263.00 us | 343.00 us | 384.00 us | 2.01 ms | 837.00 us | 1.01 ms | 616.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 76.04% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 157 | 1.02 ms | on_target | 253.00 us | 378.00 us | 384.00 us | 1.98 ms | 847.00 us | 972.00 us | 616.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 56.51% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 124 | 1.09 ms | on_target | 251.00 us | 457.00 us | 381.00 us | 1.91 ms | 849.00 us | 893.00 us | 619.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.63% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 163 | 1.01 ms | on_target | 251.00 us | 376.00 us | 379.00 us | 1.99 ms | 849.00 us | 974.00 us | 621.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 78.36% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 169 | 1.09 ms | on_target | 252.00 us | 459.00 us | 379.00 us | 1.91 ms | 848.00 us | 891.00 us | 621.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.56% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 116 | 1.05 ms | on_target | 256.00 us | 412.00 us | 377.00 us | 1.95 ms | 844.00 us | 938.00 us | 623.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 80.10% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 130 | 988.00 us | on_target | 251.00 us | 361.00 us | 375.00 us | 2.01 ms | 849.00 us | 989.00 us | 625.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.66% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.15 ms | on_target | 253.00 us | 443.00 us | 453.00 us | 1.85 ms | 847.00 us | 907.00 us | 547.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.43% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.28 ms | on_target | 252.00 us | 362.00 us | 667.00 us | 1.72 ms | 848.00 us | 988.00 us | 333.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.30% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.09 ms | on_target | 252.00 us | 407.00 us | 432.00 us | 1.91 ms | 848.00 us | 943.00 us | 568.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.91% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.09 ms | on_target | 251.00 us | 457.00 us | 381.00 us | 1.91 ms | 849.00 us | 893.00 us | 619.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.63% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 988.00 us | on_target | 251.00 us | 361.00 us | 375.00 us | 2.01 ms | 849.00 us | 989.00 us | 625.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.66% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 984.00 us | on_target | 253.00 us | 387.00 us | 343.00 us | 2.02 ms | 847.00 us | 963.00 us | 657.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 55.39% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.05 ms | on_target | 256.00 us | 412.00 us | 377.00 us | 1.95 ms | 844.00 us | 938.00 us | 623.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 80.10% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.14 ms | on_target | 252.00 us | 397.00 us | 486.00 us | 1.86 ms | 848.00 us | 953.00 us | 514.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.91% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 927.00 us | on_target | 252.00 us | 350.00 us | 325.00 us | 2.07 ms | 848.00 us | 1.00 ms | 675.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 60.30% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.11 ms | on_target | 259.00 us | 360.00 us | 490.00 us | 1.89 ms | 841.00 us | 990.00 us | 510.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 72.85% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.08 ms | on_target | 254.00 us | 400.00 us | 423.00 us | 1.92 ms | 846.00 us | 950.00 us | 577.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.73% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.05 ms | on_target | 252.00 us | 351.00 us | 443.00 us | 1.95 ms | 848.00 us | 999.00 us | 557.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.88% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.02 ms | on_target | 253.00 us | 378.00 us | 384.00 us | 1.98 ms | 847.00 us | 972.00 us | 616.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 56.51% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.12 ms | on_target | 252.00 us | 417.00 us | 451.00 us | 1.88 ms | 848.00 us | 933.00 us | 549.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.17% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.17 ms | on_target | 264.00 us | 461.00 us | 443.00 us | 1.83 ms | 836.00 us | 889.00 us | 557.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.36% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.32 ms | on_target | 258.00 us | 590.00 us | 477.00 us | 1.68 ms | 842.00 us | 760.00 us | 523.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.29% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 943.00 us | on_target | 251.00 us | 350.00 us | 340.00 us | 2.06 ms | 849.00 us | 1.00 ms | 660.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 82.05% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 1.03 ms | on_target | 261.00 us | 361.00 us | 407.00 us | 1.97 ms | 839.00 us | 989.00 us | 593.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.21% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 900.00 us | on_target | 257.00 us | 346.00 us | 296.00 us | 2.10 ms | 843.00 us | 1.00 ms | 704.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 50.67% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.09 ms | on_target | 252.00 us | 459.00 us | 379.00 us | 1.91 ms | 848.00 us | 891.00 us | 621.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.56% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 258.00 us | 590.00 us | 477.00 us | 1.68 ms | 842.00 us | 760.00 us | 523.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.29% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 938.00 us | on_target | 253.00 us | 519.00 us | 164.00 us | 2.06 ms | 847.00 us | 831.00 us | 836.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 64.02% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.06 ms | on_target | 251.00 us | 501.00 us | 303.00 us | 1.94 ms | 849.00 us | 849.00 us | 697.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 77.22% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 940.00 us | on_target | 251.00 us | 496.00 us | 192.00 us | 2.06 ms | 849.00 us | 854.00 us | 808.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.12% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.15 ms | on_target | 319.00 us | 584.00 us | 249.00 us | 1.85 ms | 781.00 us | 766.00 us | 751.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.69% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 960.00 us | on_target | 254.00 us | 489.00 us | 216.00 us | 2.04 ms | 846.00 us | 861.00 us | 784.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.31% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.09 ms | on_target | 252.00 us | 459.00 us | 379.00 us | 1.91 ms | 848.00 us | 891.00 us | 621.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.56% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.02 ms | on_target | 258.00 us | 481.00 us | 281.00 us | 1.98 ms | 842.00 us | 869.00 us | 719.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 85.40% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 988.00 us | on_target | 260.00 us | 492.00 us | 235.00 us | 2.01 ms | 840.00 us | 858.00 us | 765.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.08% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.09 ms | on_target | 251.00 us | 457.00 us | 381.00 us | 1.91 ms | 849.00 us | 893.00 us | 619.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.63% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.04 ms | on_target | 253.00 us | 446.00 us | 340.00 us | 1.96 ms | 847.00 us | 904.00 us | 660.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 62.35% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 860.00 us | on_target | 252.00 us | 479.00 us | 128.00 us | 2.14 ms | 848.00 us | 871.00 us | 872.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.37% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 941.00 us | on_target | 253.00 us | 452.00 us | 235.00 us | 2.06 ms | 847.00 us | 898.00 us | 765.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 57.87% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 942.00 us | on_target | 254.00 us | 438.00 us | 249.00 us | 2.06 ms | 846.00 us | 912.00 us | 751.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 53.81% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.15 ms | on_target | 251.00 us | 482.00 us | 412.00 us | 1.85 ms | 849.00 us | 868.00 us | 588.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.15% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.03 ms | on_target | 256.00 us | 469.00 us | 306.00 us | 1.97 ms | 844.00 us | 881.00 us | 694.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.08% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.02 ms | on_target | 254.00 us | 435.00 us | 334.00 us | 1.98 ms | 846.00 us | 915.00 us | 666.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 66.76% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 947.00 us | on_target | 254.00 us | 450.00 us | 242.00 us | 2.05 ms | 846.00 us | 900.00 us | 758.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.64% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 983.00 us | on_target | 254.00 us | 474.00 us | 253.00 us | 2.02 ms | 846.00 us | 876.00 us | 747.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.70% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 931.00 us | on_target | 255.00 us | 460.00 us | 215.00 us | 2.07 ms | 845.00 us | 890.00 us | 785.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.04% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 258.00 us | 590.00 us | 477.00 us | 1.68 ms | 842.00 us | 760.00 us | 523.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.29% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 938.00 us | on_target | 253.00 us | 519.00 us | 164.00 us | 2.06 ms | 847.00 us | 831.00 us | 836.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 64.02% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.06 ms | on_target | 251.00 us | 501.00 us | 303.00 us | 1.94 ms | 849.00 us | 849.00 us | 697.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 77.22% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.15 ms | on_target | 319.00 us | 584.00 us | 249.00 us | 1.85 ms | 781.00 us | 766.00 us | 751.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.69% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 940.00 us | on_target | 251.00 us | 496.00 us | 192.00 us | 2.06 ms | 849.00 us | 854.00 us | 808.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.12% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 960.00 us | on_target | 254.00 us | 489.00 us | 216.00 us | 2.04 ms | 846.00 us | 861.00 us | 784.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.31% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.02 ms | on_target | 258.00 us | 481.00 us | 281.00 us | 1.98 ms | 842.00 us | 869.00 us | 719.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 85.40% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.15 ms | on_target | 251.00 us | 482.00 us | 412.00 us | 1.85 ms | 849.00 us | 868.00 us | 588.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.15% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 983.00 us | on_target | 254.00 us | 474.00 us | 253.00 us | 2.02 ms | 846.00 us | 876.00 us | 747.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.70% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 860.00 us | on_target | 252.00 us | 479.00 us | 128.00 us | 2.14 ms | 848.00 us | 871.00 us | 872.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.37% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.03 ms | on_target | 256.00 us | 469.00 us | 306.00 us | 1.97 ms | 844.00 us | 881.00 us | 694.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.08% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.04 ms | on_target | 253.00 us | 463.00 us | 321.00 us | 1.96 ms | 847.00 us | 887.00 us | 679.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.17% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 931.00 us | on_target | 255.00 us | 460.00 us | 215.00 us | 2.07 ms | 845.00 us | 890.00 us | 785.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.04% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 988.00 us | on_target | 260.00 us | 492.00 us | 235.00 us | 2.01 ms | 840.00 us | 858.00 us | 765.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.08% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.09 ms | on_target | 251.00 us | 457.00 us | 381.00 us | 1.91 ms | 849.00 us | 893.00 us | 619.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.63% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.09 ms | on_target | 252.00 us | 459.00 us | 379.00 us | 1.91 ms | 848.00 us | 891.00 us | 621.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.56% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 941.00 us | on_target | 253.00 us | 452.00 us | 235.00 us | 2.06 ms | 847.00 us | 898.00 us | 765.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 57.87% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 944.00 us | on_target | 265.00 us | 471.00 us | 207.00 us | 2.06 ms | 835.00 us | 879.00 us | 793.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.98% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 947.00 us | on_target | 254.00 us | 450.00 us | 242.00 us | 2.05 ms | 846.00 us | 900.00 us | 758.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.64% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 928.00 us | on_target | 251.00 us | 439.00 us | 237.00 us | 2.07 ms | 849.00 us | 911.00 us | 763.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 67.93% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

