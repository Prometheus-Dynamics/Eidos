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
| estimated_total | 905.53 us | 895.46 us | 1.10 ms | 1.41 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 251.56 us | 247.77 us | 257.96 us | 608.34 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 402.49 us | 397.88 us | 498.38 us | 620.44 us |
| run_length_ccl_scan | 386.97 us | 381.54 us | 477.61 us | 594.45 us |
| run_length_ccl_finalize | 15.19 us | 14.81 us | 20.53 us | 25.70 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 15.19 us | 14.81 us | 20.53 us | 25.70 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 251.48 us | 247.47 us | 421.33 us | 653.80 us |
| roi_decode | 3.52 us | 3.25 us | 6.82 us | 10.28 us |
| roi_prefilter_candidate_decode_total | 255.12 us | 249.61 us | 424.82 us | 657.37 us |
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
| diagnostic max without single slowest frame | 1.37 ms |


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
| total | 0 | 1.41 ms | 608.00 us | 459.00 us | 342.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 66.95% | 3389 |
| ccl | 38 | 1.37 ms | 257.00 us | 620.00 us | 496.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 81.65% | 7905 |
| roi | 3 | 1.28 ms | 253.00 us | 369.00 us | 653.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 82.69% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.41 ms | 459.00 us | 342.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.37 ms | 620.00 us | 496.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.28 ms | 369.00 us | 653.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.28 ms | 253.00 us | 369.00 us | 653.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 82.69% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 1.15 ms | 251.00 us | 401.00 us | 493.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 39.55% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 1.09 ms | 247.00 us | 356.00 us | 485.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 72.37% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 121 | 1.16 ms | 243.00 us | 451.00 us | 461.00 us | 12 | 62970 | 8 | 57681 | 7210 | 38640 | 6 | 88.21% | 68.32% | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 20 | 1.14 ms | 247.00 us | 441.00 us | 455.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 71.42% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 13 | 1.05 ms | 246.00 us | 361.00 us | 446.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 63.22% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 117 | 1.10 ms | 250.00 us | 415.00 us | 433.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 73.44% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 160 | 1.09 ms | 250.00 us | 420.00 us | 422.00 us | 9 | 36760 | 8 | 35434 | 4429 | 19440 | 3 | 14.62% | 17.77% | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 150 | 990.00 us | 246.00 us | 347.00 us | 396.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 73.48% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 77 | 994.00 us | 254.00 us | 359.00 us | 380.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 75.26% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |
| 130 | 987.00 us | 244.00 us | 369.00 us | 373.00 us | 9 | 43921 | 9 | 43921 | 4880 | 26565 | 6 | 81.18% | 62.73% | 3 | 3807 | 15991 | 27.62% | 68.76% | 3.61% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 653.00 us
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
- roi_time: 653.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 157.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.04% | 31.60% |
| 2 | 138.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.13% | 25.59% |
| 3 | 44.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.73% | 7.12% |
| 4 | 34.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.20% | 5.47% |
| 5 | 33.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.05% | 5.21% |
| 6 | 24.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.67% | 4.01% |
| 7 | 23.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.52% | 4.05% |
| 8 | 23.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.52% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 27.82 ms | 82.04% | 367 | 6.09 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 33.91 ms | 24.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.84 ms | 64.05% | 72 | 2.15 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 5.99 ms | 44.00 us | 7 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 887.00 us | 70.34% | 2 | 374.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.26 ms | 157.00 us | 5 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 186.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 162.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.49% | 1.06% |
| 3 | 158.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.48% | 1.55% |
| 4 | 157.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.48% | 2.03% |
| 5 | 138.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.42% | 2.46% |
| 6 | 138.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.88% |
| 7 | 135.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.41% | 3.29% |
| 8 | 115.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.35% | 3.65% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.28 ms | 653.00 us | 540.00 us | 82.69% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 1.37 ms | 496.00 us | 405.00 us | 81.65% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 1.09 ms | 485.00 us | 351.00 us | 72.37% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 1.13 ms | 421.00 us | 337.00 us | 80.04% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 20 | 1.14 ms | 455.00 us | 325.00 us | 71.42% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 6 | 27 | 1.17 ms | 415.00 us | 324.00 us | 78.07% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 117 | 1.10 ms | 433.00 us | 318.00 us | 73.44% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 8 | 121 | 1.16 ms | 461.00 us | 315.00 us | 68.32% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 116 | 1.06 ms | 380.00 us | 307.00 us | 80.78% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 163 | 1.01 ms | 377.00 us | 296.00 us | 78.51% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 11 | 150 | 990.00 us | 396.00 us | 291.00 us | 73.48% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |
| 12 | 70 | 1.02 ms | 361.00 us | 288.00 us | 79.77% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 540.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 405.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 351.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 337.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 20 | 325.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 6 | 27 | 324.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 117 | 318.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 8 | 121 | 315.00 us | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.72 ms | 82.00 us | 32.00 us | 198.00 us |
| 4-7 | 125 | 672 | 1751330 | 20.68 ms | 165.00 us | 30.00 us | 318.00 us |
| 8-11 | 29 | 259 | 639834 | 7.82 ms | 269.00 us | 30.00 us | 540.00 us |
| 12+ | 1 | 12 | 26041 | 324.00 us | 324.00 us | 27.00 us | 324.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 13.29 us | 12.00 us | 23.00 us | 80.00 us | 14.06 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 13.18 us | 12.00 us | 23.00 us | 79.00 us | 13.94 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.59 us | 12.00 us | 23.00 us | 95.00 us | 14.38 ms |
| quad_filter | 1.97 us | 2.00 us | 3.00 us | 11.00 us | 2.08 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.3044 |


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
| 0 | 1.41 ms | on_target | 608.00 us | 459.00 us | 342.00 us | 1.59 ms | 492.00 us | 891.00 us | 658.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 66.95% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 38 | 1.37 ms | on_target | 257.00 us | 620.00 us | 496.00 us | 1.63 ms | 843.00 us | 730.00 us | 504.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.65% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 1.28 ms | on_target | 253.00 us | 369.00 us | 653.00 us | 1.72 ms | 847.00 us | 981.00 us | 347.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.69% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 27 | 1.17 ms | on_target | 246.00 us | 504.00 us | 415.00 us | 1.83 ms | 854.00 us | 846.00 us | 585.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.07% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 1.16 ms | on_target | 243.00 us | 451.00 us | 461.00 us | 1.84 ms | 857.00 us | 899.00 us | 539.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.32% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 161 | 1.15 ms | on_target | 251.00 us | 401.00 us | 493.00 us | 1.85 ms | 849.00 us | 949.00 us | 507.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.55% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 1.14 ms | on_target | 247.00 us | 441.00 us | 455.00 us | 1.86 ms | 853.00 us | 909.00 us | 545.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.42% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.13 ms | on_target | 252.00 us | 453.00 us | 421.00 us | 1.87 ms | 848.00 us | 897.00 us | 579.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.04% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 169 | 1.10 ms | on_target | 248.00 us | 467.00 us | 384.00 us | 1.90 ms | 852.00 us | 883.00 us | 616.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 52.86% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 117 | 1.10 ms | on_target | 250.00 us | 415.00 us | 433.00 us | 1.90 ms | 850.00 us | 935.00 us | 567.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 73.44% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.10 ms | on_target | 244.00 us | 471.00 us | 380.00 us | 1.90 ms | 856.00 us | 879.00 us | 620.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.94% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 160 | 1.09 ms | on_target | 250.00 us | 420.00 us | 422.00 us | 1.91 ms | 850.00 us | 930.00 us | 578.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.77% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 199 | 1.09 ms | on_target | 247.00 us | 356.00 us | 485.00 us | 1.91 ms | 853.00 us | 994.00 us | 515.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 72.37% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 28 | 1.08 ms | on_target | 244.00 us | 521.00 us | 310.00 us | 1.92 ms | 856.00 us | 829.00 us | 690.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 77.74% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 36 | 1.07 ms | on_target | 255.00 us | 495.00 us | 321.00 us | 1.93 ms | 845.00 us | 855.00 us | 679.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.75% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.07 ms | on_target | 252.00 us | 493.00 us | 325.00 us | 1.93 ms | 848.00 us | 857.00 us | 675.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.61% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 153 | 1.06 ms | on_target | 249.00 us | 423.00 us | 392.00 us | 1.94 ms | 851.00 us | 927.00 us | 608.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 66.32% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 1.06 ms | on_target | 244.00 us | 436.00 us | 380.00 us | 1.94 ms | 856.00 us | 914.00 us | 620.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 80.78% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 13 | 1.05 ms | on_target | 246.00 us | 361.00 us | 446.00 us | 1.95 ms | 854.00 us | 989.00 us | 554.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.22% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 95 | 1.05 ms | on_target | 256.00 us | 507.00 us | 289.00 us | 1.95 ms | 844.00 us | 843.00 us | 711.00 us | 4777 | 9 | 9 | 20419 | 6 | 58.74% | 56.05% | 3 | 2 | 16662 | 5227 | 11007 | 428 | 15841 | 11924 | 11924 | 0 | 0 | 489 | 450 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.41 ms | on_target | 608.00 us | 459.00 us | 342.00 us | 1.59 ms | 492.00 us | 891.00 us | 658.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 66.95% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 115 | 1.05 ms | on_target | 321.00 us | 452.00 us | 279.00 us | 1.95 ms | 779.00 us | 898.00 us | 721.00 us | 5110 | 6 | 6 | 24125 | 4 | 73.28% | 65.23% | 2 | 2 | 19216 | 5677 | 13005 | 534 | 18392 | 14145 | 14145 | 0 | 0 | 606 | 567 |
| 62 | 1.01 ms | on_target | 281.00 us | 418.00 us | 312.00 us | 1.99 ms | 819.00 us | 932.00 us | 688.00 us | 4471 | 10 | 10 | 21487 | 8 | 83.77% | 75.00% | 2 | 2 | 17764 | 4928 | 12400 | 436 | 16959 | 13341 | 13341 | 0 | 0 | 505 | 457 |
| 114 | 895.00 us | on_target | 268.00 us | 443.00 us | 183.00 us | 2.10 ms | 832.00 us | 907.00 us | 817.00 us | 5362 | 6 | 6 | 15559 | 4 | 58.94% | 62.84% | 2 | 0 | 19517 | 5919 | 13072 | 526 | 18687 | 14197 | 14197 | 0 | 0 | 599 | 557 |
| 87 | 738.00 us | on_target | 262.00 us | 325.00 us | 149.00 us | 2.26 ms | 838.00 us | 1.02 ms | 851.00 us | 3023 | 5 | 5 | 11522 | 4 | 77.43% | 73.15% | 1 | 1 | 13505 | 3449 | 9670 | 386 | 12692 | 10526 | 10526 | 0 | 0 | 470 | 426 |
| 39 | 966.00 us | on_target | 261.00 us | 540.00 us | 164.00 us | 2.03 ms | 839.00 us | 810.00 us | 836.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.80% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 35 | 1.02 ms | on_target | 260.00 us | 495.00 us | 262.00 us | 1.98 ms | 840.00 us | 855.00 us | 738.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.19% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 82 | 769.00 us | on_target | 260.00 us | 375.00 us | 133.00 us | 2.23 ms | 840.00 us | 975.00 us | 867.00 us | 4197 | 4 | 4 | 9370 | 3 | 73.85% | 65.41% | 1 | 1 | 15321 | 4623 | 10308 | 390 | 14543 | 11166 | 11166 | 0 | 0 | 468 | 426 |
| 88 | 847.00 us | on_target | 260.00 us | 338.00 us | 247.00 us | 2.15 ms | 840.00 us | 1.01 ms | 753.00 us | 3313 | 7 | 7 | 18019 | 5 | 71.14% | 69.23% | 2 | 1 | 14476 | 3749 | 10331 | 396 | 13683 | 11207 | 11207 | 0 | 0 | 480 | 436 |
| 33 | 969.00 us | on_target | 257.00 us | 488.00 us | 222.00 us | 2.03 ms | 843.00 us | 862.00 us | 778.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.21% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 38 | 1.37 ms | on_target | 257.00 us | 620.00 us | 496.00 us | 1.63 ms | 843.00 us | 730.00 us | 504.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.65% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 83 | 821.00 us | on_target | 257.00 us | 345.00 us | 217.00 us | 2.18 ms | 843.00 us | 1.00 ms | 783.00 us | 3556 | 8 | 8 | 17041 | 5 | 63.02% | 62.67% | 3 | 2 | 13901 | 3977 | 9527 | 397 | 13100 | 10408 | 10408 | 0 | 0 | 484 | 421 |
| 78 | 835.00 us | on_target | 256.00 us | 370.00 us | 209.00 us | 2.17 ms | 844.00 us | 980.00 us | 791.00 us | 3990 | 7 | 7 | 16200 | 5 | 70.03% | 66.02% | 2 | 1 | 15185 | 4407 | 10383 | 395 | 14372 | 11246 | 11246 | 0 | 0 | 468 | 417 |
| 79 | 800.00 us | on_target | 256.00 us | 395.00 us | 148.00 us | 2.20 ms | 844.00 us | 955.00 us | 852.00 us | 4592 | 5 | 5 | 11854 | 3 | 58.23% | 59.45% | 2 | 2 | 16154 | 4989 | 10788 | 377 | 15343 | 11606 | 11606 | 0 | 0 | 441 | 397 |
| 81 | 841.00 us | on_target | 256.00 us | 408.00 us | 177.00 us | 2.16 ms | 844.00 us | 942.00 us | 823.00 us | 4707 | 6 | 6 | 13233 | 4 | 62.95% | 63.27% | 2 | 2 | 16405 | 5176 | 10809 | 420 | 15591 | 11741 | 11741 | 0 | 0 | 512 | 469 |
| 95 | 1.05 ms | on_target | 256.00 us | 507.00 us | 289.00 us | 1.95 ms | 844.00 us | 843.00 us | 711.00 us | 4777 | 9 | 9 | 20419 | 6 | 58.74% | 56.05% | 3 | 2 | 16662 | 5227 | 11007 | 428 | 15841 | 11924 | 11924 | 0 | 0 | 489 | 450 |
| 127 | 814.00 us | on_target | 256.00 us | 400.00 us | 157.00 us | 2.19 ms | 844.00 us | 950.00 us | 843.00 us | 4076 | 5 | 5 | 13080 | 3 | 51.80% | 52.22% | 2 | 1 | 16233 | 4591 | 11156 | 486 | 15398 | 12215 | 12215 | 0 | 0 | 573 | 515 |
| 1 | 918.00 us | on_target | 255.00 us | 414.00 us | 248.00 us | 2.08 ms | 845.00 us | 936.00 us | 752.00 us | 3159 | 8 | 8 | 17073 | 5 | 72.22% | 66.93% | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |
| 36 | 1.07 ms | on_target | 255.00 us | 495.00 us | 321.00 us | 1.93 ms | 845.00 us | 855.00 us | 679.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.75% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 37 | 1.05 ms | on_target | 255.00 us | 536.00 us | 260.00 us | 1.95 ms | 845.00 us | 814.00 us | 740.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.38% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.37 ms | on_target | 257.00 us | 620.00 us | 496.00 us | 1.63 ms | 843.00 us | 730.00 us | 504.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.65% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 966.00 us | on_target | 261.00 us | 540.00 us | 164.00 us | 2.03 ms | 839.00 us | 810.00 us | 836.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.80% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 37 | 1.05 ms | on_target | 255.00 us | 536.00 us | 260.00 us | 1.95 ms | 845.00 us | 814.00 us | 740.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.38% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 28 | 1.08 ms | on_target | 244.00 us | 521.00 us | 310.00 us | 1.92 ms | 856.00 us | 829.00 us | 690.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 77.74% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 31 | 972.00 us | on_target | 247.00 us | 512.00 us | 212.00 us | 2.03 ms | 853.00 us | 838.00 us | 788.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.88% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 946.00 us | on_target | 247.00 us | 508.00 us | 190.00 us | 2.05 ms | 853.00 us | 842.00 us | 810.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.89% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 95 | 1.05 ms | on_target | 256.00 us | 507.00 us | 289.00 us | 1.95 ms | 844.00 us | 843.00 us | 711.00 us | 4777 | 9 | 9 | 20419 | 6 | 58.74% | 56.05% | 3 | 2 | 16662 | 5227 | 11007 | 428 | 15841 | 11924 | 11924 | 0 | 0 | 489 | 450 |
| 32 | 890.00 us | on_target | 253.00 us | 505.00 us | 130.00 us | 2.11 ms | 847.00 us | 845.00 us | 870.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.61% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 27 | 1.17 ms | on_target | 246.00 us | 504.00 us | 415.00 us | 1.83 ms | 854.00 us | 846.00 us | 585.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.07% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 30 | 1.03 ms | on_target | 254.00 us | 498.00 us | 282.00 us | 1.97 ms | 846.00 us | 852.00 us | 718.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 85.10% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 35 | 1.02 ms | on_target | 260.00 us | 495.00 us | 262.00 us | 1.98 ms | 840.00 us | 855.00 us | 738.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.19% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 36 | 1.07 ms | on_target | 255.00 us | 495.00 us | 321.00 us | 1.93 ms | 845.00 us | 855.00 us | 679.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.75% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.07 ms | on_target | 252.00 us | 493.00 us | 325.00 us | 1.93 ms | 848.00 us | 857.00 us | 675.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.61% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 40 | 970.00 us | on_target | 248.00 us | 490.00 us | 232.00 us | 2.03 ms | 852.00 us | 860.00 us | 768.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.96% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 33 | 969.00 us | on_target | 257.00 us | 488.00 us | 222.00 us | 2.03 ms | 843.00 us | 862.00 us | 778.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.21% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 54 | 976.00 us | on_target | 254.00 us | 473.00 us | 248.00 us | 2.02 ms | 846.00 us | 877.00 us | 752.00 us | 5330 | 7 | 7 | 17320 | 7 | 100.00% | 85.08% | 0 | 0 | 19816 | 5862 | 13480 | 474 | 19009 | 14525 | 14525 | 0 | 0 | 571 | 532 |
| 124 | 1.10 ms | on_target | 244.00 us | 471.00 us | 380.00 us | 1.90 ms | 856.00 us | 879.00 us | 620.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.94% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 50 | 915.00 us | on_target | 247.00 us | 468.00 us | 199.00 us | 2.08 ms | 853.00 us | 882.00 us | 801.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 70.35% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 169 | 1.10 ms | on_target | 248.00 us | 467.00 us | 384.00 us | 1.90 ms | 852.00 us | 883.00 us | 616.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 52.86% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 947.00 us | on_target | 250.00 us | 466.00 us | 230.00 us | 2.05 ms | 850.00 us | 884.00 us | 770.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.95% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.28 ms | on_target | 253.00 us | 369.00 us | 653.00 us | 1.72 ms | 847.00 us | 981.00 us | 347.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.69% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 38 | 1.37 ms | on_target | 257.00 us | 620.00 us | 496.00 us | 1.63 ms | 843.00 us | 730.00 us | 504.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.65% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 161 | 1.15 ms | on_target | 251.00 us | 401.00 us | 493.00 us | 1.85 ms | 849.00 us | 949.00 us | 507.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.55% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 1.09 ms | on_target | 247.00 us | 356.00 us | 485.00 us | 1.91 ms | 853.00 us | 994.00 us | 515.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 72.37% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 121 | 1.16 ms | on_target | 243.00 us | 451.00 us | 461.00 us | 1.84 ms | 857.00 us | 899.00 us | 539.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.32% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 1.14 ms | on_target | 247.00 us | 441.00 us | 455.00 us | 1.86 ms | 853.00 us | 909.00 us | 545.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.42% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 1.05 ms | on_target | 246.00 us | 361.00 us | 446.00 us | 1.95 ms | 854.00 us | 989.00 us | 554.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.22% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 1.10 ms | on_target | 250.00 us | 415.00 us | 433.00 us | 1.90 ms | 850.00 us | 935.00 us | 567.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 73.44% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 1.09 ms | on_target | 250.00 us | 420.00 us | 422.00 us | 1.91 ms | 850.00 us | 930.00 us | 578.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.77% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 49 | 1.13 ms | on_target | 252.00 us | 453.00 us | 421.00 us | 1.87 ms | 848.00 us | 897.00 us | 579.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.04% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 1.17 ms | on_target | 246.00 us | 504.00 us | 415.00 us | 1.83 ms | 854.00 us | 846.00 us | 585.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.07% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 990.00 us | on_target | 246.00 us | 347.00 us | 396.00 us | 2.01 ms | 854.00 us | 1.00 ms | 604.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.48% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 1.06 ms | on_target | 249.00 us | 423.00 us | 392.00 us | 1.94 ms | 851.00 us | 927.00 us | 608.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 66.32% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 169 | 1.10 ms | on_target | 248.00 us | 467.00 us | 384.00 us | 1.90 ms | 852.00 us | 883.00 us | 616.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 52.86% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 77 | 994.00 us | on_target | 254.00 us | 359.00 us | 380.00 us | 2.01 ms | 846.00 us | 991.00 us | 620.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 75.26% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 116 | 1.06 ms | on_target | 244.00 us | 436.00 us | 380.00 us | 1.94 ms | 856.00 us | 914.00 us | 620.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 80.78% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 124 | 1.10 ms | on_target | 244.00 us | 471.00 us | 380.00 us | 1.90 ms | 856.00 us | 879.00 us | 620.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.94% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 157 | 1.02 ms | on_target | 246.00 us | 391.00 us | 379.00 us | 1.98 ms | 854.00 us | 959.00 us | 621.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 55.67% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 163 | 1.01 ms | on_target | 251.00 us | 383.00 us | 377.00 us | 1.99 ms | 849.00 us | 967.00 us | 623.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 78.51% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 164 | 996.00 us | on_target | 246.00 us | 375.00 us | 374.00 us | 2.00 ms | 854.00 us | 975.00 us | 626.00 us | 4197 | 11 | 11 | 28866 | 9 | 81.06% | 72.45% | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.16 ms | on_target | 243.00 us | 451.00 us | 461.00 us | 1.84 ms | 857.00 us | 899.00 us | 539.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.32% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.28 ms | on_target | 253.00 us | 369.00 us | 653.00 us | 1.72 ms | 847.00 us | 981.00 us | 347.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.69% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.10 ms | on_target | 250.00 us | 415.00 us | 433.00 us | 1.90 ms | 850.00 us | 935.00 us | 567.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 73.44% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.10 ms | on_target | 244.00 us | 471.00 us | 380.00 us | 1.90 ms | 856.00 us | 879.00 us | 620.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.94% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 987.00 us | on_target | 244.00 us | 369.00 us | 373.00 us | 2.01 ms | 856.00 us | 981.00 us | 627.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.73% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 1.02 ms | on_target | 253.00 us | 416.00 us | 355.00 us | 1.98 ms | 847.00 us | 934.00 us | 645.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 55.77% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.06 ms | on_target | 244.00 us | 436.00 us | 380.00 us | 1.94 ms | 856.00 us | 914.00 us | 620.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 80.78% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.15 ms | on_target | 251.00 us | 401.00 us | 493.00 us | 1.85 ms | 849.00 us | 949.00 us | 507.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.55% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 917.00 us | on_target | 246.00 us | 357.00 us | 314.00 us | 2.08 ms | 854.00 us | 993.00 us | 686.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 60.19% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.09 ms | on_target | 247.00 us | 356.00 us | 485.00 us | 1.91 ms | 853.00 us | 994.00 us | 515.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 72.37% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.09 ms | on_target | 250.00 us | 420.00 us | 422.00 us | 1.91 ms | 850.00 us | 930.00 us | 578.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.77% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.05 ms | on_target | 246.00 us | 361.00 us | 446.00 us | 1.95 ms | 854.00 us | 989.00 us | 554.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.22% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.02 ms | on_target | 246.00 us | 391.00 us | 379.00 us | 1.98 ms | 854.00 us | 959.00 us | 621.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 55.67% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.14 ms | on_target | 247.00 us | 441.00 us | 455.00 us | 1.86 ms | 853.00 us | 909.00 us | 545.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.42% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.13 ms | on_target | 252.00 us | 453.00 us | 421.00 us | 1.87 ms | 848.00 us | 897.00 us | 579.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.04% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.37 ms | on_target | 257.00 us | 620.00 us | 496.00 us | 1.63 ms | 843.00 us | 730.00 us | 504.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.65% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 952.00 us | on_target | 246.00 us | 359.00 us | 346.00 us | 2.05 ms | 854.00 us | 991.00 us | 654.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 82.08% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 990.00 us | on_target | 246.00 us | 347.00 us | 396.00 us | 2.01 ms | 854.00 us | 1.00 ms | 604.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.48% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 904.00 us | on_target | 246.00 us | 356.00 us | 301.00 us | 2.10 ms | 854.00 us | 994.00 us | 699.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 49.83% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.10 ms | on_target | 248.00 us | 467.00 us | 384.00 us | 1.90 ms | 852.00 us | 883.00 us | 616.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 52.86% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.37 ms | on_target | 257.00 us | 620.00 us | 496.00 us | 1.63 ms | 843.00 us | 730.00 us | 504.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.65% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 966.00 us | on_target | 261.00 us | 540.00 us | 164.00 us | 2.03 ms | 839.00 us | 810.00 us | 836.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.80% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.08 ms | on_target | 244.00 us | 521.00 us | 310.00 us | 1.92 ms | 856.00 us | 829.00 us | 690.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 77.74% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 946.00 us | on_target | 247.00 us | 508.00 us | 190.00 us | 2.05 ms | 853.00 us | 842.00 us | 810.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.89% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.05 ms | on_target | 255.00 us | 536.00 us | 260.00 us | 1.95 ms | 845.00 us | 814.00 us | 740.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.38% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 972.00 us | on_target | 247.00 us | 512.00 us | 212.00 us | 2.03 ms | 853.00 us | 838.00 us | 788.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.88% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.10 ms | on_target | 248.00 us | 467.00 us | 384.00 us | 1.90 ms | 852.00 us | 883.00 us | 616.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 52.86% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.03 ms | on_target | 254.00 us | 498.00 us | 282.00 us | 1.97 ms | 846.00 us | 852.00 us | 718.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 85.10% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 970.00 us | on_target | 248.00 us | 490.00 us | 232.00 us | 2.03 ms | 852.00 us | 860.00 us | 768.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.96% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.10 ms | on_target | 244.00 us | 471.00 us | 380.00 us | 1.90 ms | 856.00 us | 879.00 us | 620.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.94% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.04 ms | on_target | 246.00 us | 461.00 us | 335.00 us | 1.96 ms | 854.00 us | 889.00 us | 665.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 63.28% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 890.00 us | on_target | 253.00 us | 505.00 us | 130.00 us | 2.11 ms | 847.00 us | 845.00 us | 870.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.61% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 947.00 us | on_target | 250.00 us | 466.00 us | 230.00 us | 2.05 ms | 850.00 us | 884.00 us | 770.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.95% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 949.00 us | on_target | 246.00 us | 454.00 us | 248.00 us | 2.05 ms | 854.00 us | 896.00 us | 752.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 54.03% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.17 ms | on_target | 246.00 us | 504.00 us | 415.00 us | 1.83 ms | 854.00 us | 846.00 us | 585.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.07% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.07 ms | on_target | 255.00 us | 495.00 us | 321.00 us | 1.93 ms | 845.00 us | 855.00 us | 679.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.75% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.03 ms | on_target | 251.00 us | 446.00 us | 332.00 us | 1.97 ms | 849.00 us | 904.00 us | 668.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 66.86% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 946.00 us | on_target | 249.00 us | 460.00 us | 237.00 us | 2.05 ms | 851.00 us | 890.00 us | 763.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.27% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 1.02 ms | on_target | 260.00 us | 495.00 us | 262.00 us | 1.98 ms | 840.00 us | 855.00 us | 738.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.19% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 969.00 us | on_target | 257.00 us | 488.00 us | 222.00 us | 2.03 ms | 843.00 us | 862.00 us | 778.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.21% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.37 ms | on_target | 257.00 us | 620.00 us | 496.00 us | 1.63 ms | 843.00 us | 730.00 us | 504.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.65% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 966.00 us | on_target | 261.00 us | 540.00 us | 164.00 us | 2.03 ms | 839.00 us | 810.00 us | 836.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.80% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.08 ms | on_target | 244.00 us | 521.00 us | 310.00 us | 1.92 ms | 856.00 us | 829.00 us | 690.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 77.74% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.05 ms | on_target | 255.00 us | 536.00 us | 260.00 us | 1.95 ms | 845.00 us | 814.00 us | 740.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.38% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 946.00 us | on_target | 247.00 us | 508.00 us | 190.00 us | 2.05 ms | 853.00 us | 842.00 us | 810.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.89% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 972.00 us | on_target | 247.00 us | 512.00 us | 212.00 us | 2.03 ms | 853.00 us | 838.00 us | 788.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.88% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.03 ms | on_target | 254.00 us | 498.00 us | 282.00 us | 1.97 ms | 846.00 us | 852.00 us | 718.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 85.10% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.17 ms | on_target | 246.00 us | 504.00 us | 415.00 us | 1.83 ms | 854.00 us | 846.00 us | 585.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.07% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 1.02 ms | on_target | 260.00 us | 495.00 us | 262.00 us | 1.98 ms | 840.00 us | 855.00 us | 738.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.19% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 890.00 us | on_target | 253.00 us | 505.00 us | 130.00 us | 2.11 ms | 847.00 us | 845.00 us | 870.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.61% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.07 ms | on_target | 255.00 us | 495.00 us | 321.00 us | 1.93 ms | 845.00 us | 855.00 us | 679.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.75% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.07 ms | on_target | 252.00 us | 493.00 us | 325.00 us | 1.93 ms | 848.00 us | 857.00 us | 675.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.61% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 969.00 us | on_target | 257.00 us | 488.00 us | 222.00 us | 2.03 ms | 843.00 us | 862.00 us | 778.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.21% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 970.00 us | on_target | 248.00 us | 490.00 us | 232.00 us | 2.03 ms | 852.00 us | 860.00 us | 768.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.96% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.10 ms | on_target | 244.00 us | 471.00 us | 380.00 us | 1.90 ms | 856.00 us | 879.00 us | 620.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.94% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.10 ms | on_target | 248.00 us | 467.00 us | 384.00 us | 1.90 ms | 852.00 us | 883.00 us | 616.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 52.86% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 947.00 us | on_target | 250.00 us | 466.00 us | 230.00 us | 2.05 ms | 850.00 us | 884.00 us | 770.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.95% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 915.00 us | on_target | 247.00 us | 468.00 us | 199.00 us | 2.08 ms | 853.00 us | 882.00 us | 801.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 70.35% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 946.00 us | on_target | 249.00 us | 460.00 us | 237.00 us | 2.05 ms | 851.00 us | 890.00 us | 763.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.27% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 929.00 us | on_target | 250.00 us | 446.00 us | 232.00 us | 2.07 ms | 850.00 us | 904.00 us | 768.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 68.10% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

