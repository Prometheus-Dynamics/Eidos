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
| estimated_total | 904.95 us | 899.31 us | 1.10 ms | 1.45 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 255.47 us | 248.95 us | 284.92 us | 619.91 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 399.05 us | 393.13 us | 489.44 us | 614.21 us |
| run_length_ccl_scan | 384.14 us | 378.06 us | 470.51 us | 593.42 us |
| run_length_ccl_finalize | 14.54 us | 14.35 us | 19.41 us | 23.19 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 14.54 us | 14.35 us | 19.41 us | 23.19 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 250.44 us | 241.98 us | 413.83 us | 669.58 us |
| roi_decode | 3.66 us | 3.32 us | 7.18 us | 10.89 us |
| roi_prefilter_candidate_decode_total | 254.25 us | 246.87 us | 422.09 us | 673.17 us |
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
| real max | 1.45 ms |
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
| total | 0 | 1.45 ms | 619.00 us | 483.00 us | 342.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 67.25% | 3389 |
| ccl | 26 | 1.09 ms | 264.00 us | 614.00 us | 208.00 us | 19289 | 26.56% | 70.83% | 2.59% | 5 | 11035 | 5 | 11035 | 3441 | 4 | 86.67% | 69.71% | 4563 |
| roi | 3 | 1.31 ms | 255.00 us | 388.00 us | 669.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 81.76% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.45 ms | 483.00 us | 342.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 26 | 1.09 ms | 614.00 us | 208.00 us | 19289 | 5125 | 13663 | 501 | 26.56% | 70.83% | 2.59% | 5 | 11035 | 5 | 11035 | 3441 | 1 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.31 ms | 388.00 us | 669.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.31 ms | 255.00 us | 388.00 us | 669.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 81.76% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 1.13 ms | 252.00 us | 396.00 us | 484.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 39.25% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 1.07 ms | 249.00 us | 350.00 us | 471.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 73.03% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 20 | 1.17 ms | 258.00 us | 442.00 us | 464.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 70.90% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 121 | 1.15 ms | 250.00 us | 444.00 us | 456.00 us | 12 | 62970 | 8 | 57681 | 7210 | 38640 | 6 | 88.21% | 68.20% | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 13 | 1.08 ms | 256.00 us | 369.00 us | 454.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 64.31% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 117 | 1.09 ms | 246.00 us | 415.00 us | 425.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 72.00% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 160 | 1.07 ms | 248.00 us | 408.00 us | 413.00 us | 9 | 36760 | 8 | 35434 | 4429 | 19440 | 3 | 14.62% | 18.15% | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 150 | 984.00 us | 252.00 us | 343.00 us | 388.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 72.93% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 77 | 946.00 us | 244.00 us | 334.00 us | 367.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 75.20% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |
| 130 | 986.00 us | 255.00 us | 364.00 us | 366.00 us | 9 | 43921 | 9 | 43921 | 4880 | 26565 | 6 | 81.18% | 61.47% | 3 | 3807 | 15991 | 27.62% | 68.76% | 3.61% |
| 151 | 919.00 us | 247.00 us | 335.00 us | 336.00 us | 12 | 26367 | 12 | 26367 | 2197 | 3905 | 8 | 55.85% | 55.65% | 4 | 3166 | 14787 | 24.94% | 71.56% | 3.48% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 669.00 us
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
- roi_time: 669.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 163.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.36% | 31.60% |
| 2 | 132.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 19.73% | 25.59% |
| 3 | 45.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.72% | 7.12% |
| 4 | 35.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.23% | 5.47% |
| 5 | 34.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.08% | 5.21% |
| 6 | 26.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.88% | 4.01% |
| 7 | 24.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.58% | 4.05% |
| 8 | 24.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.58% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 27.51 ms | 82.18% | 367 | 5.96 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 33.47 ms | 24.00 us | 10 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.83 ms | 64.53% | 72 | 2.11 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 5.94 ms | 44.00 us | 7 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 875.00 us | 70.85% | 2 | 360.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.24 ms | 154.00 us | 5 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 182.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.56% | 0.56% |
| 2 | 163.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.50% | 1.07% |
| 3 | 161.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.49% | 1.57% |
| 4 | 152.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.47% | 2.04% |
| 5 | 147.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.45% | 2.49% |
| 6 | 132.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 2.90% |
| 7 | 128.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.39% | 3.30% |
| 8 | 116.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.36% | 3.66% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.31 ms | 669.00 us | 547.00 us | 81.76% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 1.32 ms | 468.00 us | 377.00 us | 80.55% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 1.07 ms | 471.00 us | 344.00 us | 73.03% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 1.11 ms | 418.00 us | 334.00 us | 79.90% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 20 | 1.17 ms | 464.00 us | 329.00 us | 70.90% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 6 | 27 | 1.16 ms | 409.00 us | 319.00 us | 77.99% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 121 | 1.15 ms | 456.00 us | 311.00 us | 68.20% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 8 | 117 | 1.09 ms | 425.00 us | 306.00 us | 72.00% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 116 | 1.04 ms | 379.00 us | 301.00 us | 79.41% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 13 | 1.08 ms | 454.00 us | 292.00 us | 64.31% | 27412 | 77.38% | 7 | 9 | 35425 | 2 |
| 11 | 7 | 988.00 us | 358.00 us | 291.00 us | 81.28% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |
| 12 | 163 | 1.00 ms | 373.00 us | 289.00 us | 77.47% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 547.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 377.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 344.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 334.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 20 | 329.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 6 | 27 | 319.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 121 | 311.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 8 | 117 | 306.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.72 ms | 82.00 us | 32.00 us | 200.00 us |
| 4-7 | 125 | 672 | 1751330 | 20.49 ms | 163.00 us | 30.00 us | 311.00 us |
| 8-11 | 29 | 259 | 639834 | 7.69 ms | 265.00 us | 29.00 us | 547.00 us |
| 12+ | 1 | 12 | 26041 | 319.00 us | 319.00 us | 26.00 us | 319.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 13.46 us | 12.00 us | 23.00 us | 79.00 us | 14.24 ms |
| background_clear | 2 ns | 0 ns | 0 ns | 3.00 us | 3.00 us |
| background_scan | 13.35 us | 12.00 us | 23.00 us | 79.00 us | 14.12 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.34 us | 12.00 us | 22.00 us | 92.00 us | 14.12 ms |
| quad_filter | 1.75 us | 2.00 us | 3.00 us | 14.00 us | 1.85 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.3101 |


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
| 0 | 1.45 ms | on_target | 619.00 us | 483.00 us | 342.00 us | 1.55 ms | 481.00 us | 867.00 us | 658.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 67.25% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 38 | 1.32 ms | on_target | 247.00 us | 602.00 us | 468.00 us | 1.68 ms | 853.00 us | 748.00 us | 532.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.55% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 1.31 ms | on_target | 255.00 us | 388.00 us | 669.00 us | 1.69 ms | 845.00 us | 962.00 us | 331.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.76% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 20 | 1.17 ms | on_target | 258.00 us | 442.00 us | 464.00 us | 1.83 ms | 842.00 us | 908.00 us | 536.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.90% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 42 | 1.16 ms | on_target | 375.00 us | 537.00 us | 248.00 us | 1.84 ms | 725.00 us | 813.00 us | 752.00 us | 4747 | 7 | 7 | 14681 | 7 | 100.00% | 81.85% | 0 | 0 | 19010 | 5262 | 13279 | 469 | 18174 | 14301 | 14301 | 0 | 0 | 553 | 515 |
| 27 | 1.16 ms | on_target | 261.00 us | 489.00 us | 409.00 us | 1.84 ms | 839.00 us | 861.00 us | 591.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 77.99% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 1.15 ms | on_target | 250.00 us | 444.00 us | 456.00 us | 1.85 ms | 850.00 us | 906.00 us | 544.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.20% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 161 | 1.13 ms | on_target | 252.00 us | 396.00 us | 484.00 us | 1.87 ms | 848.00 us | 954.00 us | 516.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.25% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 49 | 1.11 ms | on_target | 246.00 us | 444.00 us | 418.00 us | 1.89 ms | 854.00 us | 906.00 us | 582.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.90% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 124 | 1.10 ms | on_target | 248.00 us | 465.00 us | 383.00 us | 1.90 ms | 852.00 us | 885.00 us | 617.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.27% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 117 | 1.09 ms | on_target | 246.00 us | 415.00 us | 425.00 us | 1.91 ms | 854.00 us | 935.00 us | 575.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.00% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 26 | 1.09 ms | on_target | 264.00 us | 614.00 us | 208.00 us | 1.91 ms | 836.00 us | 736.00 us | 792.00 us | 4563 | 5 | 5 | 11035 | 4 | 86.67% | 69.71% | 1 | 0 | 19289 | 5125 | 13663 | 501 | 18460 | 14776 | 14776 | 0 | 0 | 612 | 562 |
| 169 | 1.09 ms | on_target | 252.00 us | 460.00 us | 373.00 us | 1.91 ms | 848.00 us | 890.00 us | 627.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.35% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 13 | 1.08 ms | on_target | 256.00 us | 369.00 us | 454.00 us | 1.92 ms | 844.00 us | 981.00 us | 546.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 64.31% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 61 | 1.08 ms | on_target | 364.00 us | 465.00 us | 251.00 us | 1.92 ms | 736.00 us | 885.00 us | 749.00 us | 4614 | 7 | 7 | 17614 | 5 | 80.68% | 72.50% | 2 | 1 | 18053 | 5138 | 12427 | 488 | 17245 | 13484 | 13484 | 0 | 0 | 569 | 524 |
| 199 | 1.07 ms | on_target | 249.00 us | 350.00 us | 471.00 us | 1.93 ms | 851.00 us | 1.00 ms | 529.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.03% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.07 ms | on_target | 248.00 us | 408.00 us | 413.00 us | 1.93 ms | 852.00 us | 942.00 us | 587.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.15% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 43 | 1.06 ms | on_target | 284.00 us | 562.00 us | 213.00 us | 1.94 ms | 816.00 us | 788.00 us | 787.00 us | 4305 | 5 | 5 | 11738 | 4 | 91.05% | 76.99% | 1 | 0 | 18528 | 4837 | 13210 | 481 | 17697 | 14269 | 14269 | 0 | 0 | 578 | 532 |
| 153 | 1.05 ms | on_target | 251.00 us | 414.00 us | 380.00 us | 1.95 ms | 849.00 us | 936.00 us | 620.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 65.00% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 1.04 ms | on_target | 247.00 us | 417.00 us | 379.00 us | 1.96 ms | 853.00 us | 933.00 us | 621.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.41% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.45 ms | on_target | 619.00 us | 483.00 us | 342.00 us | 1.55 ms | 481.00 us | 867.00 us | 658.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 67.25% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 42 | 1.16 ms | on_target | 375.00 us | 537.00 us | 248.00 us | 1.84 ms | 725.00 us | 813.00 us | 752.00 us | 4747 | 7 | 7 | 14681 | 7 | 100.00% | 81.85% | 0 | 0 | 19010 | 5262 | 13279 | 469 | 18174 | 14301 | 14301 | 0 | 0 | 553 | 515 |
| 61 | 1.08 ms | on_target | 364.00 us | 465.00 us | 251.00 us | 1.92 ms | 736.00 us | 885.00 us | 749.00 us | 4614 | 7 | 7 | 17614 | 5 | 80.68% | 72.50% | 2 | 1 | 18053 | 5138 | 12427 | 488 | 17245 | 13484 | 13484 | 0 | 0 | 569 | 524 |
| 60 | 1.02 ms | on_target | 329.00 us | 465.00 us | 225.00 us | 1.98 ms | 771.00 us | 885.00 us | 775.00 us | 4761 | 6 | 6 | 15492 | 4 | 78.01% | 70.66% | 2 | 0 | 18562 | 5319 | 12719 | 524 | 17750 | 13844 | 13844 | 0 | 0 | 601 | 558 |
| 80 | 895.00 us | on_target | 328.00 us | 444.00 us | 123.00 us | 2.10 ms | 772.00 us | 906.00 us | 877.00 us | 4750 | 4 | 4 | 10333 | 2 | 53.02% | 53.65% | 2 | 1 | 16609 | 5184 | 11019 | 406 | 15796 | 11904 | 11904 | 0 | 0 | 479 | 434 |
| 59 | 936.00 us | on_target | 311.00 us | 429.00 us | 196.00 us | 2.06 ms | 789.00 us | 921.00 us | 804.00 us | 4254 | 5 | 5 | 9566 | 3 | 64.39% | 51.02% | 2 | 0 | 17434 | 4738 | 12237 | 459 | 16621 | 13230 | 13230 | 0 | 0 | 534 | 484 |
| 68 | 1.03 ms | on_target | 307.00 us | 452.00 us | 274.00 us | 1.97 ms | 793.00 us | 898.00 us | 726.00 us | 5284 | 9 | 9 | 19327 | 7 | 81.28% | 72.62% | 2 | 1 | 18358 | 5732 | 12184 | 442 | 17522 | 13124 | 13124 | 0 | 0 | 498 | 448 |
| 99 | 869.00 us | on_target | 306.00 us | 323.00 us | 239.00 us | 2.13 ms | 794.00 us | 1.03 ms | 761.00 us | 2946 | 8 | 8 | 17940 | 6 | 67.19% | 66.52% | 2 | 2 | 13195 | 3383 | 9398 | 414 | 12393 | 10290 | 10290 | 0 | 0 | 478 | 437 |
| 6 | 990.00 us | on_target | 291.00 us | 466.00 us | 232.00 us | 2.01 ms | 809.00 us | 884.00 us | 768.00 us | 2692 | 5 | 5 | 16160 | 4 | 55.81% | 53.87% | 1 | 0 | 16975 | 3163 | 13370 | 442 | 16154 | 14339 | 14339 | 0 | 0 | 527 | 471 |
| 43 | 1.06 ms | on_target | 284.00 us | 562.00 us | 213.00 us | 1.94 ms | 816.00 us | 788.00 us | 787.00 us | 4305 | 5 | 5 | 11738 | 4 | 91.05% | 76.99% | 1 | 0 | 18528 | 4837 | 13210 | 481 | 17697 | 14269 | 14269 | 0 | 0 | 578 | 532 |
| 79 | 874.00 us | on_target | 274.00 us | 387.00 us | 212.00 us | 2.13 ms | 826.00 us | 963.00 us | 788.00 us | 4592 | 5 | 5 | 11854 | 3 | 58.23% | 58.96% | 2 | 2 | 16154 | 4989 | 10788 | 377 | 15343 | 11606 | 11606 | 0 | 0 | 441 | 397 |
| 12 | 899.00 us | on_target | 266.00 us | 371.00 us | 261.00 us | 2.10 ms | 834.00 us | 979.00 us | 739.00 us | 2932 | 7 | 7 | 19821 | 5 | 62.36% | 64.36% | 2 | 1 | 17044 | 3429 | 13182 | 433 | 16206 | 14158 | 14158 | 0 | 0 | 543 | 497 |
| 26 | 1.09 ms | on_target | 264.00 us | 614.00 us | 208.00 us | 1.91 ms | 836.00 us | 736.00 us | 792.00 us | 4563 | 5 | 5 | 11035 | 4 | 86.67% | 69.71% | 1 | 0 | 19289 | 5125 | 13663 | 501 | 18460 | 14776 | 14776 | 0 | 0 | 612 | 562 |
| 58 | 831.00 us | on_target | 264.00 us | 398.00 us | 168.00 us | 2.17 ms | 836.00 us | 952.00 us | 832.00 us | 4394 | 6 | 6 | 11564 | 4 | 71.28% | 66.66% | 2 | 1 | 17710 | 4902 | 12327 | 481 | 16913 | 13370 | 13370 | 0 | 0 | 562 | 508 |
| 23 | 877.00 us | on_target | 263.00 us | 392.00 us | 221.00 us | 2.12 ms | 837.00 us | 958.00 us | 779.00 us | 3466 | 8 | 8 | 14866 | 8 | 100.00% | 83.25% | 0 | 0 | 17400 | 4059 | 12826 | 515 | 16577 | 13980 | 13980 | 0 | 0 | 639 | 593 |
| 1 | 916.00 us | on_target | 262.00 us | 405.00 us | 248.00 us | 2.08 ms | 838.00 us | 945.00 us | 752.00 us | 3159 | 8 | 8 | 17073 | 5 | 72.22% | 66.93% | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |
| 91 | 771.00 us | on_target | 262.00 us | 396.00 us | 112.00 us | 2.23 ms | 838.00 us | 954.00 us | 888.00 us | 4830 | 4 | 4 | 9908 | 2 | 55.65% | 50.00% | 2 | 1 | 17386 | 5258 | 11722 | 406 | 16554 | 12596 | 12596 | 0 | 0 | 468 | 428 |
| 115 | 961.00 us | on_target | 262.00 us | 433.00 us | 265.00 us | 2.04 ms | 838.00 us | 917.00 us | 735.00 us | 5110 | 6 | 6 | 24125 | 4 | 73.28% | 68.30% | 2 | 2 | 19216 | 5677 | 13005 | 534 | 18392 | 14145 | 14145 | 0 | 0 | 606 | 567 |
| 15 | 888.00 us | on_target | 261.00 us | 374.00 us | 253.00 us | 2.11 ms | 839.00 us | 976.00 us | 747.00 us | 3161 | 7 | 7 | 22012 | 5 | 59.04% | 58.10% | 2 | 0 | 16978 | 3638 | 12930 | 410 | 16158 | 13859 | 13859 | 0 | 0 | 519 | 477 |
| 18 | 1.01 ms | on_target | 261.00 us | 429.00 us | 323.00 us | 1.99 ms | 839.00 us | 921.00 us | 677.00 us | 3879 | 9 | 9 | 25843 | 7 | 75.66% | 68.42% | 2 | 0 | 18475 | 4370 | 13650 | 455 | 17651 | 14647 | 14647 | 0 | 0 | 542 | 491 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 26 | 1.09 ms | on_target | 264.00 us | 614.00 us | 208.00 us | 1.91 ms | 836.00 us | 736.00 us | 792.00 us | 4563 | 5 | 5 | 11035 | 4 | 86.67% | 69.71% | 1 | 0 | 19289 | 5125 | 13663 | 501 | 18460 | 14776 | 14776 | 0 | 0 | 612 | 562 |
| 38 | 1.32 ms | on_target | 247.00 us | 602.00 us | 468.00 us | 1.68 ms | 853.00 us | 748.00 us | 532.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.55% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 43 | 1.06 ms | on_target | 284.00 us | 562.00 us | 213.00 us | 1.94 ms | 816.00 us | 788.00 us | 787.00 us | 4305 | 5 | 5 | 11738 | 4 | 91.05% | 76.99% | 1 | 0 | 18528 | 4837 | 13210 | 481 | 17697 | 14269 | 14269 | 0 | 0 | 578 | 532 |
| 42 | 1.16 ms | on_target | 375.00 us | 537.00 us | 248.00 us | 1.84 ms | 725.00 us | 813.00 us | 752.00 us | 4747 | 7 | 7 | 14681 | 7 | 100.00% | 81.85% | 0 | 0 | 19010 | 5262 | 13279 | 469 | 18174 | 14301 | 14301 | 0 | 0 | 553 | 515 |
| 39 | 929.00 us | on_target | 245.00 us | 518.00 us | 165.00 us | 2.07 ms | 855.00 us | 832.00 us | 835.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.63% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.04 ms | on_target | 239.00 us | 501.00 us | 300.00 us | 1.96 ms | 861.00 us | 849.00 us | 700.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 75.33% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 995.00 us | on_target | 244.00 us | 499.00 us | 251.00 us | 2.00 ms | 856.00 us | 851.00 us | 749.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.50% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 926.00 us | on_target | 245.00 us | 495.00 us | 186.00 us | 2.07 ms | 855.00 us | 855.00 us | 814.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 76.88% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 948.00 us | on_target | 245.00 us | 491.00 us | 211.00 us | 2.05 ms | 855.00 us | 859.00 us | 789.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.25% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 27 | 1.16 ms | on_target | 261.00 us | 489.00 us | 409.00 us | 1.84 ms | 839.00 us | 861.00 us | 591.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 77.99% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 30 | 1.01 ms | on_target | 244.00 us | 485.00 us | 278.00 us | 1.99 ms | 856.00 us | 865.00 us | 722.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.17% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 0 | 1.45 ms | on_target | 619.00 us | 483.00 us | 342.00 us | 1.55 ms | 481.00 us | 867.00 us | 658.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 67.25% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 40 | 951.00 us | on_target | 245.00 us | 482.00 us | 223.00 us | 2.05 ms | 855.00 us | 868.00 us | 777.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 67.71% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 78 | 996.00 us | on_target | 247.00 us | 479.00 us | 268.00 us | 2.00 ms | 853.00 us | 871.00 us | 732.00 us | 3990 | 7 | 7 | 16200 | 5 | 70.03% | 65.29% | 2 | 1 | 15185 | 4407 | 10383 | 395 | 14372 | 11246 | 11246 | 0 | 0 | 468 | 417 |
| 32 | 845.00 us | on_target | 243.00 us | 476.00 us | 125.00 us | 2.15 ms | 857.00 us | 874.00 us | 875.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.00% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.02 ms | on_target | 245.00 us | 476.00 us | 302.00 us | 1.98 ms | 855.00 us | 874.00 us | 698.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 77.81% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 35 | 973.00 us | on_target | 245.00 us | 473.00 us | 254.00 us | 2.03 ms | 855.00 us | 877.00 us | 746.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.40% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 927.00 us | on_target | 245.00 us | 469.00 us | 212.00 us | 2.07 ms | 855.00 us | 881.00 us | 788.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.56% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 6 | 990.00 us | on_target | 291.00 us | 466.00 us | 232.00 us | 2.01 ms | 809.00 us | 884.00 us | 768.00 us | 2692 | 5 | 5 | 16160 | 4 | 55.81% | 53.87% | 1 | 0 | 16975 | 3163 | 13370 | 442 | 16154 | 14339 | 14339 | 0 | 0 | 527 | 471 |
| 60 | 1.02 ms | on_target | 329.00 us | 465.00 us | 225.00 us | 1.98 ms | 771.00 us | 885.00 us | 775.00 us | 4761 | 6 | 6 | 15492 | 4 | 78.01% | 70.66% | 2 | 0 | 18562 | 5319 | 12719 | 524 | 17750 | 13844 | 13844 | 0 | 0 | 601 | 558 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.31 ms | on_target | 255.00 us | 388.00 us | 669.00 us | 1.69 ms | 845.00 us | 962.00 us | 331.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.76% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 1.13 ms | on_target | 252.00 us | 396.00 us | 484.00 us | 1.87 ms | 848.00 us | 954.00 us | 516.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.25% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 1.07 ms | on_target | 249.00 us | 350.00 us | 471.00 us | 1.93 ms | 851.00 us | 1.00 ms | 529.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.03% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 1.32 ms | on_target | 247.00 us | 602.00 us | 468.00 us | 1.68 ms | 853.00 us | 748.00 us | 532.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.55% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 1.17 ms | on_target | 258.00 us | 442.00 us | 464.00 us | 1.83 ms | 842.00 us | 908.00 us | 536.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.90% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 1.15 ms | on_target | 250.00 us | 444.00 us | 456.00 us | 1.85 ms | 850.00 us | 906.00 us | 544.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.20% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 1.08 ms | on_target | 256.00 us | 369.00 us | 454.00 us | 1.92 ms | 844.00 us | 981.00 us | 546.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 64.31% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 1.09 ms | on_target | 246.00 us | 415.00 us | 425.00 us | 1.91 ms | 854.00 us | 935.00 us | 575.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.00% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 1.11 ms | on_target | 246.00 us | 444.00 us | 418.00 us | 1.89 ms | 854.00 us | 906.00 us | 582.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.90% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 1.07 ms | on_target | 248.00 us | 408.00 us | 413.00 us | 1.93 ms | 852.00 us | 942.00 us | 587.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.15% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 1.16 ms | on_target | 261.00 us | 489.00 us | 409.00 us | 1.84 ms | 839.00 us | 861.00 us | 591.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 77.99% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 984.00 us | on_target | 252.00 us | 343.00 us | 388.00 us | 2.02 ms | 848.00 us | 1.01 ms | 612.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 72.93% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 124 | 1.10 ms | on_target | 248.00 us | 465.00 us | 383.00 us | 1.90 ms | 852.00 us | 885.00 us | 617.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.27% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 153 | 1.05 ms | on_target | 251.00 us | 414.00 us | 380.00 us | 1.95 ms | 849.00 us | 936.00 us | 620.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 65.00% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 1.04 ms | on_target | 247.00 us | 417.00 us | 379.00 us | 1.96 ms | 853.00 us | 933.00 us | 621.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.41% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 157 | 1.00 ms | on_target | 246.00 us | 381.00 us | 376.00 us | 2.00 ms | 854.00 us | 969.00 us | 624.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 55.05% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 163 | 1.00 ms | on_target | 247.00 us | 382.00 us | 373.00 us | 2.00 ms | 853.00 us | 968.00 us | 627.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 77.47% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 169 | 1.09 ms | on_target | 252.00 us | 460.00 us | 373.00 us | 1.91 ms | 848.00 us | 890.00 us | 627.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.35% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 77 | 946.00 us | on_target | 244.00 us | 334.00 us | 367.00 us | 2.05 ms | 856.00 us | 1.02 ms | 633.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 75.20% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 130 | 986.00 us | on_target | 255.00 us | 364.00 us | 366.00 us | 2.01 ms | 845.00 us | 986.00 us | 634.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 61.47% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.15 ms | on_target | 250.00 us | 444.00 us | 456.00 us | 1.85 ms | 850.00 us | 906.00 us | 544.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.20% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.31 ms | on_target | 255.00 us | 388.00 us | 669.00 us | 1.69 ms | 845.00 us | 962.00 us | 331.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.76% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.09 ms | on_target | 246.00 us | 415.00 us | 425.00 us | 1.91 ms | 854.00 us | 935.00 us | 575.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.00% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.10 ms | on_target | 248.00 us | 465.00 us | 383.00 us | 1.90 ms | 852.00 us | 885.00 us | 617.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.27% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 986.00 us | on_target | 255.00 us | 364.00 us | 366.00 us | 2.01 ms | 845.00 us | 986.00 us | 634.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 61.47% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 980.00 us | on_target | 253.00 us | 391.00 us | 335.00 us | 2.02 ms | 847.00 us | 959.00 us | 665.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 54.62% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.04 ms | on_target | 247.00 us | 417.00 us | 379.00 us | 1.96 ms | 853.00 us | 933.00 us | 621.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.41% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.13 ms | on_target | 252.00 us | 396.00 us | 484.00 us | 1.87 ms | 848.00 us | 954.00 us | 516.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.25% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 949.00 us | on_target | 256.00 us | 360.00 us | 331.00 us | 2.05 ms | 844.00 us | 990.00 us | 669.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 60.42% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.07 ms | on_target | 249.00 us | 350.00 us | 471.00 us | 1.93 ms | 851.00 us | 1.00 ms | 529.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.03% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.07 ms | on_target | 248.00 us | 408.00 us | 413.00 us | 1.93 ms | 852.00 us | 942.00 us | 587.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.15% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.08 ms | on_target | 256.00 us | 369.00 us | 454.00 us | 1.92 ms | 844.00 us | 981.00 us | 546.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 64.31% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.00 ms | on_target | 246.00 us | 381.00 us | 376.00 us | 2.00 ms | 854.00 us | 969.00 us | 624.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 55.05% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.17 ms | on_target | 258.00 us | 442.00 us | 464.00 us | 1.83 ms | 842.00 us | 908.00 us | 536.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.90% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.11 ms | on_target | 246.00 us | 444.00 us | 418.00 us | 1.89 ms | 854.00 us | 906.00 us | 582.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.90% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.32 ms | on_target | 247.00 us | 602.00 us | 468.00 us | 1.68 ms | 853.00 us | 748.00 us | 532.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.55% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 988.00 us | on_target | 260.00 us | 368.00 us | 358.00 us | 2.01 ms | 840.00 us | 982.00 us | 642.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 81.28% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 984.00 us | on_target | 252.00 us | 343.00 us | 388.00 us | 2.02 ms | 848.00 us | 1.01 ms | 612.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 72.93% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 890.00 us | on_target | 248.00 us | 349.00 us | 292.00 us | 2.11 ms | 852.00 us | 1.00 ms | 708.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 50.34% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.09 ms | on_target | 252.00 us | 460.00 us | 373.00 us | 1.91 ms | 848.00 us | 890.00 us | 627.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.35% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 247.00 us | 602.00 us | 468.00 us | 1.68 ms | 853.00 us | 748.00 us | 532.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.55% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 929.00 us | on_target | 245.00 us | 518.00 us | 165.00 us | 2.07 ms | 855.00 us | 832.00 us | 835.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.63% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.04 ms | on_target | 239.00 us | 501.00 us | 300.00 us | 1.96 ms | 861.00 us | 849.00 us | 700.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 75.33% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 926.00 us | on_target | 245.00 us | 495.00 us | 186.00 us | 2.07 ms | 855.00 us | 855.00 us | 814.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 76.88% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 995.00 us | on_target | 244.00 us | 499.00 us | 251.00 us | 2.00 ms | 856.00 us | 851.00 us | 749.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.50% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 948.00 us | on_target | 245.00 us | 491.00 us | 211.00 us | 2.05 ms | 855.00 us | 859.00 us | 789.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.25% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.09 ms | on_target | 252.00 us | 460.00 us | 373.00 us | 1.91 ms | 848.00 us | 890.00 us | 627.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.35% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.01 ms | on_target | 244.00 us | 485.00 us | 278.00 us | 1.99 ms | 856.00 us | 865.00 us | 722.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.17% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 951.00 us | on_target | 245.00 us | 482.00 us | 223.00 us | 2.05 ms | 855.00 us | 868.00 us | 777.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 67.71% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.10 ms | on_target | 248.00 us | 465.00 us | 383.00 us | 1.90 ms | 852.00 us | 885.00 us | 617.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.27% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.04 ms | on_target | 248.00 us | 457.00 us | 330.00 us | 1.96 ms | 852.00 us | 893.00 us | 670.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 63.03% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 845.00 us | on_target | 243.00 us | 476.00 us | 125.00 us | 2.15 ms | 857.00 us | 874.00 us | 875.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.00% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 935.00 us | on_target | 246.00 us | 461.00 us | 227.00 us | 2.06 ms | 854.00 us | 889.00 us | 773.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 55.94% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 941.00 us | on_target | 249.00 us | 442.00 us | 250.00 us | 2.06 ms | 851.00 us | 908.00 us | 750.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 52.40% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.16 ms | on_target | 261.00 us | 489.00 us | 409.00 us | 1.84 ms | 839.00 us | 861.00 us | 591.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 77.99% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.02 ms | on_target | 245.00 us | 476.00 us | 302.00 us | 1.98 ms | 855.00 us | 874.00 us | 698.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 77.81% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.01 ms | on_target | 248.00 us | 440.00 us | 327.00 us | 1.99 ms | 852.00 us | 910.00 us | 673.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 66.05% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 946.00 us | on_target | 248.00 us | 462.00 us | 235.00 us | 2.05 ms | 852.00 us | 888.00 us | 765.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.12% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 973.00 us | on_target | 245.00 us | 473.00 us | 254.00 us | 2.03 ms | 855.00 us | 877.00 us | 746.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.40% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 927.00 us | on_target | 245.00 us | 469.00 us | 212.00 us | 2.07 ms | 855.00 us | 881.00 us | 788.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.56% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 247.00 us | 602.00 us | 468.00 us | 1.68 ms | 853.00 us | 748.00 us | 532.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.55% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 929.00 us | on_target | 245.00 us | 518.00 us | 165.00 us | 2.07 ms | 855.00 us | 832.00 us | 835.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.63% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.04 ms | on_target | 239.00 us | 501.00 us | 300.00 us | 1.96 ms | 861.00 us | 849.00 us | 700.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 75.33% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 995.00 us | on_target | 244.00 us | 499.00 us | 251.00 us | 2.00 ms | 856.00 us | 851.00 us | 749.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.50% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 926.00 us | on_target | 245.00 us | 495.00 us | 186.00 us | 2.07 ms | 855.00 us | 855.00 us | 814.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 76.88% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 948.00 us | on_target | 245.00 us | 491.00 us | 211.00 us | 2.05 ms | 855.00 us | 859.00 us | 789.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.25% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.01 ms | on_target | 244.00 us | 485.00 us | 278.00 us | 1.99 ms | 856.00 us | 865.00 us | 722.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.17% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.16 ms | on_target | 261.00 us | 489.00 us | 409.00 us | 1.84 ms | 839.00 us | 861.00 us | 591.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 77.99% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 973.00 us | on_target | 245.00 us | 473.00 us | 254.00 us | 2.03 ms | 855.00 us | 877.00 us | 746.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.40% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 845.00 us | on_target | 243.00 us | 476.00 us | 125.00 us | 2.15 ms | 857.00 us | 874.00 us | 875.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.00% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.02 ms | on_target | 245.00 us | 476.00 us | 302.00 us | 1.98 ms | 855.00 us | 874.00 us | 698.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 77.81% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.03 ms | on_target | 250.00 us | 463.00 us | 321.00 us | 1.97 ms | 850.00 us | 887.00 us | 679.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.17% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 927.00 us | on_target | 245.00 us | 469.00 us | 212.00 us | 2.07 ms | 855.00 us | 881.00 us | 788.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.56% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 951.00 us | on_target | 245.00 us | 482.00 us | 223.00 us | 2.05 ms | 855.00 us | 868.00 us | 777.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 67.71% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.10 ms | on_target | 248.00 us | 465.00 us | 383.00 us | 1.90 ms | 852.00 us | 885.00 us | 617.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.27% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.09 ms | on_target | 252.00 us | 460.00 us | 373.00 us | 1.91 ms | 848.00 us | 890.00 us | 627.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.35% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 935.00 us | on_target | 246.00 us | 461.00 us | 227.00 us | 2.06 ms | 854.00 us | 889.00 us | 773.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 55.94% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 896.00 us | on_target | 246.00 us | 452.00 us | 197.00 us | 2.10 ms | 854.00 us | 898.00 us | 803.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 70.55% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 946.00 us | on_target | 248.00 us | 462.00 us | 235.00 us | 2.05 ms | 852.00 us | 888.00 us | 765.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.12% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 921.00 us | on_target | 246.00 us | 442.00 us | 232.00 us | 2.08 ms | 854.00 us | 908.00 us | 768.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 67.67% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

