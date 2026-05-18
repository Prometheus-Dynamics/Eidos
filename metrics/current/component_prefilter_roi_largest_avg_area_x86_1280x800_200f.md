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
| estimated_total | 906.82 us | 907.59 us | 1.11 ms | 1.44 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 261.21 us | 258.02 us | 269.11 us | 643.38 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 394.17 us | 391.57 us | 481.60 us | 596.78 us |
| run_length_ccl_scan | 379.32 us | 376.56 us | 462.73 us | 573.34 us |
| run_length_ccl_finalize | 14.53 us | 14.42 us | 19.23 us | 23.14 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 14.53 us | 14.42 us | 19.23 us | 23.14 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 251.44 us | 247.30 us | 420.00 us | 681.28 us |
| roi_decode | 3.65 us | 3.36 us | 6.89 us | 10.26 us |
| roi_prefilter_candidate_decode_total | 255.22 us | 251.77 us | 429.19 us | 685.02 us |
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
| real max | 1.44 ms |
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

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 0 | 1.44 ms | 643.00 us | 447.00 us | 348.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 3389 |
| ccl | 38 | 1.32 ms | 254.00 us | 596.00 us | 468.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| roi | 3 | 1.38 ms | 294.00 us | 408.00 us | 681.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.44 ms | 447.00 us | 348.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | 596.00 us | 468.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.38 ms | 408.00 us | 681.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.38 ms | 294.00 us | 408.00 us | 681.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 1.14 ms | 255.00 us | 396.00 us | 484.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 1.11 ms | 259.00 us | 362.00 us | 484.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 20 | 1.13 ms | 252.00 us | 418.00 us | 455.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 13 | 1.08 ms | 258.00 us | 364.00 us | 453.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 121 | 1.15 ms | 254.00 us | 444.00 us | 450.00 us | 12 | 62970 | 8 | 57681 | 7210 | 38640 | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 14 | 1.13 ms | 262.00 us | 420.00 us | 443.00 us | 9 | 26186 | 9 | 26186 | 2909 | 5986 | 1 | 2919 | 16538 | 20.53% | 76.82% | 2.63% |
| 117 | 1.09 ms | 255.00 us | 411.00 us | 426.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 160 | 1.09 ms | 264.00 us | 404.00 us | 419.00 us | 9 | 36760 | 8 | 35434 | 4429 | 19440 | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 150 | 988.00 us | 254.00 us | 343.00 us | 390.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 163 | 1.00 ms | 253.00 us | 372.00 us | 378.00 us | 10 | 28709 | 10 | 28709 | 2870 | 7242 | 1 | 4382 | 16354 | 30.24% | 66.46% | 3.28% |
| 77 | 956.00 us | 254.00 us | 335.00 us | 366.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 681.00 us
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
- roi_time: 681.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 163.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 23.93% | 31.60% |
| 2 | 143.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 20.99% | 25.59% |
| 3 | 45.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.60% | 7.12% |
| 4 | 35.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.13% | 5.47% |
| 5 | 34.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 4.99% | 5.21% |
| 6 | 26.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.81% | 4.01% |
| 7 | 25.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.67% | 4.05% |
| 8 | 24.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.52% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 27.81 ms | 82.06% | 367 | 6.08 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 33.88 ms | 24.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.84 ms | 64.39% | 72 | 2.12 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 5.96 ms | 44.00 us | 7 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 865.00 us | 70.43% | 2 | 363.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.23 ms | 153.00 us | 5 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 184.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.56% | 0.56% |
| 2 | 163.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.50% | 1.06% |
| 3 | 157.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.48% | 1.55% |
| 4 | 154.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.47% | 2.02% |
| 5 | 143.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.43% | 2.46% |
| 6 | 136.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.41% | 2.88% |
| 7 | 128.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.39% | 3.27% |
| 8 | 114.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.35% | 3.62% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.38 ms | 681.00 us | 562.00 us | 82.52% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 1.32 ms | 468.00 us | 381.00 us | 81.41% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 1.11 ms | 484.00 us | 354.00 us | 73.14% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 1.11 ms | 413.00 us | 331.00 us | 80.14% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 27 | 1.21 ms | 418.00 us | 327.00 us | 78.22% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 6 | 20 | 1.13 ms | 455.00 us | 326.00 us | 71.64% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 7 | 117 | 1.09 ms | 426.00 us | 310.00 us | 72.76% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 8 | 121 | 1.15 ms | 450.00 us | 309.00 us | 68.66% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 116 | 1.05 ms | 378.00 us | 303.00 us | 80.15% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 14 | 1.13 ms | 443.00 us | 297.00 us | 67.04% | 20200 | 77.14% | 8 | 9 | 26186 | 1 |
| 11 | 163 | 1.00 ms | 378.00 us | 292.00 us | 77.24% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 9 | 1.00 ms | 356.00 us | 291.00 us | 81.74% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 562.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 381.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 354.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 331.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 27 | 327.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 6 | 20 | 326.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 7 | 117 | 310.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 8 | 121 | 309.00 us | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.67 ms | 81.00 us | 31.00 us | 187.00 us |
| 4-7 | 125 | 672 | 1751330 | 20.72 ms | 165.00 us | 30.00 us | 310.00 us |
| 8-11 | 29 | 259 | 639834 | 7.79 ms | 268.00 us | 30.00 us | 562.00 us |
| 12+ | 1 | 12 | 26041 | 327.00 us | 327.00 us | 27.00 us | 327.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 13.74 us | 12.00 us | 25.00 us | 82.00 us | 14.54 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 13.62 us | 12.00 us | 24.00 us | 81.00 us | 14.41 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.33 us | 12.00 us | 22.00 us | 91.00 us | 14.11 ms |
| quad_filter | 1.72 us | 2.00 us | 3.00 us | 11.00 us | 1.82 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.3091 |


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
| 0 | 1.44 ms | on_target | 643.00 us | 447.00 us | 348.00 us | 1.56 ms | 457.00 us | 903.00 us | 652.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 3 | 1.38 ms | on_target | 294.00 us | 408.00 us | 681.00 us | 1.62 ms | 806.00 us | 942.00 us | 319.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 38 | 1.32 ms | on_target | 254.00 us | 596.00 us | 468.00 us | 1.68 ms | 846.00 us | 754.00 us | 532.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 27 | 1.21 ms | on_target | 298.00 us | 492.00 us | 418.00 us | 1.79 ms | 802.00 us | 858.00 us | 582.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 1.15 ms | on_target | 254.00 us | 444.00 us | 450.00 us | 1.85 ms | 846.00 us | 906.00 us | 550.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 161 | 1.14 ms | on_target | 255.00 us | 396.00 us | 484.00 us | 1.86 ms | 845.00 us | 954.00 us | 516.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 14 | 1.13 ms | on_target | 262.00 us | 420.00 us | 443.00 us | 1.87 ms | 838.00 us | 930.00 us | 557.00 us | 2919 | 9 | 9 | 26186 | 1 | 0 | 16538 | 3396 | 12706 | 436 | 15723 | 13676 | 13676 | 0 | 0 | 534 | 477 |
| 20 | 1.13 ms | on_target | 252.00 us | 418.00 us | 455.00 us | 1.87 ms | 848.00 us | 932.00 us | 545.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.11 ms | on_target | 253.00 us | 447.00 us | 413.00 us | 1.89 ms | 847.00 us | 903.00 us | 587.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 199 | 1.11 ms | on_target | 259.00 us | 362.00 us | 484.00 us | 1.89 ms | 841.00 us | 988.00 us | 516.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 117 | 1.09 ms | on_target | 255.00 us | 411.00 us | 426.00 us | 1.91 ms | 845.00 us | 939.00 us | 574.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.09 ms | on_target | 258.00 us | 455.00 us | 377.00 us | 1.91 ms | 842.00 us | 895.00 us | 623.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.09 ms | on_target | 254.00 us | 460.00 us | 377.00 us | 1.91 ms | 846.00 us | 890.00 us | 623.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 160 | 1.09 ms | on_target | 264.00 us | 404.00 us | 419.00 us | 1.91 ms | 836.00 us | 946.00 us | 581.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.08 ms | on_target | 258.00 us | 364.00 us | 453.00 us | 1.92 ms | 842.00 us | 986.00 us | 547.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 34 | 1.06 ms | on_target | 260.00 us | 474.00 us | 327.00 us | 1.94 ms | 840.00 us | 876.00 us | 673.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 28 | 1.06 ms | on_target | 254.00 us | 494.00 us | 308.00 us | 1.94 ms | 846.00 us | 856.00 us | 692.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 153 | 1.05 ms | on_target | 254.00 us | 417.00 us | 383.00 us | 1.95 ms | 846.00 us | 933.00 us | 617.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 1.05 ms | on_target | 254.00 us | 416.00 us | 378.00 us | 1.95 ms | 846.00 us | 934.00 us | 622.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 36 | 1.05 ms | on_target | 268.00 us | 477.00 us | 300.00 us | 1.95 ms | 832.00 us | 873.00 us | 700.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.44 ms | on_target | 643.00 us | 447.00 us | 348.00 us | 1.56 ms | 457.00 us | 903.00 us | 652.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 15 | 914.00 us | on_target | 304.00 us | 357.00 us | 252.00 us | 2.09 ms | 796.00 us | 993.00 us | 748.00 us | 3161 | 7 | 7 | 22012 | 2 | 0 | 16978 | 3638 | 12930 | 410 | 16158 | 13859 | 13859 | 0 | 0 | 519 | 477 |
| 27 | 1.21 ms | on_target | 298.00 us | 492.00 us | 418.00 us | 1.79 ms | 802.00 us | 858.00 us | 582.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 3 | 1.38 ms | on_target | 294.00 us | 408.00 us | 681.00 us | 1.62 ms | 806.00 us | 942.00 us | 319.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 26 | 872.00 us | on_target | 294.00 us | 419.00 us | 158.00 us | 2.13 ms | 806.00 us | 931.00 us | 842.00 us | 4563 | 5 | 5 | 11035 | 1 | 0 | 19289 | 5125 | 13663 | 501 | 18460 | 14776 | 14776 | 0 | 0 | 612 | 562 |
| 10 | 1.00 ms | on_target | 271.00 us | 393.00 us | 335.00 us | 2.00 ms | 829.00 us | 957.00 us | 665.00 us | 3236 | 9 | 9 | 24033 | 2 | 0 | 17833 | 3834 | 13444 | 555 | 17012 | 14665 | 14665 | 0 | 0 | 666 | 598 |
| 6 | 827.00 us | on_target | 270.00 us | 368.00 us | 189.00 us | 2.17 ms | 830.00 us | 982.00 us | 811.00 us | 2692 | 5 | 5 | 16160 | 1 | 0 | 16975 | 3163 | 13370 | 442 | 16154 | 14339 | 14339 | 0 | 0 | 527 | 471 |
| 7 | 988.00 us | on_target | 270.00 us | 364.00 us | 353.00 us | 2.01 ms | 830.00 us | 986.00 us | 647.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 71 | 907.00 us | on_target | 269.00 us | 377.00 us | 261.00 us | 2.09 ms | 831.00 us | 973.00 us | 739.00 us | 4170 | 8 | 8 | 18936 | 1 | 0 | 15944 | 4591 | 10960 | 393 | 15120 | 11809 | 11809 | 0 | 0 | 456 | 421 |
| 100 | 869.00 us | on_target | 269.00 us | 317.00 us | 283.00 us | 2.13 ms | 831.00 us | 1.03 ms | 717.00 us | 2943 | 9 | 9 | 21929 | 2 | 2 | 13495 | 3361 | 9750 | 384 | 12675 | 10599 | 10599 | 0 | 0 | 465 | 418 |
| 105 | 939.00 us | on_target | 269.00 us | 371.00 us | 297.00 us | 2.06 ms | 831.00 us | 979.00 us | 703.00 us | 4147 | 9 | 9 | 23315 | 3 | 1 | 15906 | 4658 | 10790 | 458 | 15081 | 11793 | 11793 | 0 | 0 | 545 | 511 |
| 36 | 1.05 ms | on_target | 268.00 us | 477.00 us | 300.00 us | 1.95 ms | 832.00 us | 873.00 us | 700.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 80 | 777.00 us | on_target | 268.00 us | 392.00 us | 116.00 us | 2.22 ms | 832.00 us | 958.00 us | 884.00 us | 4750 | 4 | 4 | 10333 | 2 | 1 | 16609 | 5184 | 11019 | 406 | 15796 | 11904 | 11904 | 0 | 0 | 479 | 434 |
| 91 | 775.00 us | on_target | 268.00 us | 392.00 us | 113.00 us | 2.23 ms | 832.00 us | 958.00 us | 887.00 us | 4830 | 4 | 4 | 9908 | 2 | 1 | 17386 | 5258 | 11722 | 406 | 16554 | 12596 | 12596 | 0 | 0 | 468 | 428 |
| 99 | 813.00 us | on_target | 268.00 us | 312.00 us | 232.00 us | 2.19 ms | 832.00 us | 1.04 ms | 768.00 us | 2946 | 8 | 8 | 17940 | 2 | 2 | 13195 | 3383 | 9398 | 414 | 12393 | 10290 | 10290 | 0 | 0 | 478 | 437 |
| 1 | 921.00 us | on_target | 267.00 us | 402.00 us | 250.00 us | 2.08 ms | 833.00 us | 948.00 us | 750.00 us | 3159 | 8 | 8 | 17073 | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |
| 16 | 892.00 us | on_target | 267.00 us | 377.00 us | 247.00 us | 2.11 ms | 833.00 us | 973.00 us | 753.00 us | 3090 | 8 | 8 | 17698 | 0 | 0 | 16747 | 3600 | 12711 | 436 | 15931 | 13683 | 13683 | 0 | 0 | 536 | 510 |
| 75 | 807.00 us | on_target | 267.00 us | 354.00 us | 185.00 us | 2.19 ms | 833.00 us | 996.00 us | 815.00 us | 3722 | 6 | 6 | 13668 | 1 | 1 | 15065 | 4224 | 10374 | 467 | 14243 | 11393 | 11393 | 0 | 0 | 552 | 502 |
| 127 | 801.00 us | on_target | 267.00 us | 379.00 us | 154.00 us | 2.20 ms | 833.00 us | 971.00 us | 846.00 us | 4076 | 5 | 5 | 13080 | 2 | 1 | 16233 | 4591 | 11156 | 486 | 15398 | 12215 | 12215 | 0 | 0 | 573 | 515 |
| 2 | 865.00 us | on_target | 266.00 us | 407.00 us | 190.00 us | 2.13 ms | 834.00 us | 943.00 us | 810.00 us | 2968 | 6 | 6 | 12247 | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 254.00 us | 596.00 us | 468.00 us | 1.68 ms | 846.00 us | 754.00 us | 532.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 928.00 us | on_target | 253.00 us | 514.00 us | 161.00 us | 2.07 ms | 847.00 us | 836.00 us | 839.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 31 | 985.00 us | on_target | 266.00 us | 503.00 us | 215.00 us | 2.02 ms | 834.00 us | 847.00 us | 785.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 37 | 998.00 us | on_target | 252.00 us | 499.00 us | 246.00 us | 2.00 ms | 848.00 us | 851.00 us | 754.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 32 | 889.00 us | on_target | 261.00 us | 498.00 us | 130.00 us | 2.11 ms | 839.00 us | 852.00 us | 870.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 28 | 1.06 ms | on_target | 254.00 us | 494.00 us | 308.00 us | 1.94 ms | 846.00 us | 856.00 us | 692.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 27 | 1.21 ms | on_target | 298.00 us | 492.00 us | 418.00 us | 1.79 ms | 802.00 us | 858.00 us | 582.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 1.01 ms | on_target | 263.00 us | 491.00 us | 258.00 us | 1.99 ms | 837.00 us | 859.00 us | 742.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 29 | 932.00 us | on_target | 257.00 us | 487.00 us | 187.00 us | 2.07 ms | 843.00 us | 863.00 us | 813.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 33 | 962.00 us | on_target | 260.00 us | 481.00 us | 219.00 us | 2.04 ms | 840.00 us | 869.00 us | 781.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 30 | 1.01 ms | on_target | 250.00 us | 479.00 us | 277.00 us | 1.99 ms | 850.00 us | 871.00 us | 723.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 36 | 1.05 ms | on_target | 268.00 us | 477.00 us | 300.00 us | 1.95 ms | 832.00 us | 873.00 us | 700.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 40 | 956.00 us | on_target | 253.00 us | 477.00 us | 225.00 us | 2.04 ms | 847.00 us | 873.00 us | 775.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 34 | 1.06 ms | on_target | 260.00 us | 474.00 us | 327.00 us | 1.94 ms | 840.00 us | 876.00 us | 673.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 169 | 1.09 ms | on_target | 254.00 us | 460.00 us | 377.00 us | 1.91 ms | 846.00 us | 890.00 us | 623.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 941.00 us | on_target | 255.00 us | 458.00 us | 227.00 us | 2.06 ms | 845.00 us | 892.00 us | 773.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 55 | 973.00 us | on_target | 261.00 us | 457.00 us | 254.00 us | 2.03 ms | 839.00 us | 893.00 us | 746.00 us | 5482 | 9 | 9 | 18187 | 2 | 1 | 19908 | 6051 | 13352 | 505 | 19083 | 14469 | 14469 | 0 | 0 | 612 | 569 |
| 124 | 1.09 ms | on_target | 258.00 us | 455.00 us | 377.00 us | 1.91 ms | 842.00 us | 895.00 us | 623.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 111 | 958.00 us | on_target | 262.00 us | 454.00 us | 241.00 us | 2.04 ms | 838.00 us | 896.00 us | 759.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |
| 112 | 978.00 us | on_target | 265.00 us | 453.00 us | 260.00 us | 2.02 ms | 835.00 us | 897.00 us | 740.00 us | 5611 | 5 | 5 | 22176 | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.38 ms | on_target | 294.00 us | 408.00 us | 681.00 us | 1.62 ms | 806.00 us | 942.00 us | 319.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 1.14 ms | on_target | 255.00 us | 396.00 us | 484.00 us | 1.86 ms | 845.00 us | 954.00 us | 516.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 1.11 ms | on_target | 259.00 us | 362.00 us | 484.00 us | 1.89 ms | 841.00 us | 988.00 us | 516.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 1.32 ms | on_target | 254.00 us | 596.00 us | 468.00 us | 1.68 ms | 846.00 us | 754.00 us | 532.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 1.13 ms | on_target | 252.00 us | 418.00 us | 455.00 us | 1.87 ms | 848.00 us | 932.00 us | 545.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 1.08 ms | on_target | 258.00 us | 364.00 us | 453.00 us | 1.92 ms | 842.00 us | 986.00 us | 547.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 121 | 1.15 ms | on_target | 254.00 us | 444.00 us | 450.00 us | 1.85 ms | 846.00 us | 906.00 us | 550.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 14 | 1.13 ms | on_target | 262.00 us | 420.00 us | 443.00 us | 1.87 ms | 838.00 us | 930.00 us | 557.00 us | 2919 | 9 | 9 | 26186 | 1 | 0 | 16538 | 3396 | 12706 | 436 | 15723 | 13676 | 13676 | 0 | 0 | 534 | 477 |
| 117 | 1.09 ms | on_target | 255.00 us | 411.00 us | 426.00 us | 1.91 ms | 845.00 us | 939.00 us | 574.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 1.09 ms | on_target | 264.00 us | 404.00 us | 419.00 us | 1.91 ms | 836.00 us | 946.00 us | 581.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 1.21 ms | on_target | 298.00 us | 492.00 us | 418.00 us | 1.79 ms | 802.00 us | 858.00 us | 582.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 49 | 1.11 ms | on_target | 253.00 us | 447.00 us | 413.00 us | 1.89 ms | 847.00 us | 903.00 us | 587.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 150 | 988.00 us | on_target | 254.00 us | 343.00 us | 390.00 us | 2.01 ms | 846.00 us | 1.01 ms | 610.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 1.05 ms | on_target | 254.00 us | 417.00 us | 383.00 us | 1.95 ms | 846.00 us | 933.00 us | 617.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 1.05 ms | on_target | 254.00 us | 416.00 us | 378.00 us | 1.95 ms | 846.00 us | 934.00 us | 622.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 163 | 1.00 ms | on_target | 253.00 us | 372.00 us | 378.00 us | 2.00 ms | 847.00 us | 978.00 us | 622.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 124 | 1.09 ms | on_target | 258.00 us | 455.00 us | 377.00 us | 1.91 ms | 842.00 us | 895.00 us | 623.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.09 ms | on_target | 254.00 us | 460.00 us | 377.00 us | 1.91 ms | 846.00 us | 890.00 us | 623.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 11 | 1.03 ms | on_target | 266.00 us | 386.00 us | 375.00 us | 1.97 ms | 834.00 us | 964.00 us | 625.00 us | 3123 | 9 | 9 | 25207 | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 157 | 1.01 ms | on_target | 259.00 us | 382.00 us | 370.00 us | 1.99 ms | 841.00 us | 968.00 us | 630.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.15 ms | on_target | 254.00 us | 444.00 us | 450.00 us | 1.85 ms | 846.00 us | 906.00 us | 550.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.38 ms | on_target | 294.00 us | 408.00 us | 681.00 us | 1.62 ms | 806.00 us | 942.00 us | 319.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.09 ms | on_target | 255.00 us | 411.00 us | 426.00 us | 1.91 ms | 845.00 us | 939.00 us | 574.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.09 ms | on_target | 258.00 us | 455.00 us | 377.00 us | 1.91 ms | 842.00 us | 895.00 us | 623.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 989.00 us | on_target | 254.00 us | 369.00 us | 366.00 us | 2.01 ms | 846.00 us | 981.00 us | 634.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 984.00 us | on_target | 254.00 us | 395.00 us | 334.00 us | 2.02 ms | 846.00 us | 955.00 us | 666.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.05 ms | on_target | 254.00 us | 416.00 us | 378.00 us | 1.95 ms | 846.00 us | 934.00 us | 622.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.14 ms | on_target | 255.00 us | 396.00 us | 484.00 us | 1.86 ms | 845.00 us | 954.00 us | 516.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 915.00 us | on_target | 258.00 us | 343.00 us | 313.00 us | 2.08 ms | 842.00 us | 1.01 ms | 687.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.11 ms | on_target | 259.00 us | 362.00 us | 484.00 us | 1.89 ms | 841.00 us | 988.00 us | 516.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.09 ms | on_target | 264.00 us | 404.00 us | 419.00 us | 1.91 ms | 836.00 us | 946.00 us | 581.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.08 ms | on_target | 258.00 us | 364.00 us | 453.00 us | 1.92 ms | 842.00 us | 986.00 us | 547.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.01 ms | on_target | 259.00 us | 382.00 us | 370.00 us | 1.99 ms | 841.00 us | 968.00 us | 630.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.13 ms | on_target | 252.00 us | 418.00 us | 455.00 us | 1.87 ms | 848.00 us | 932.00 us | 545.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.11 ms | on_target | 253.00 us | 447.00 us | 413.00 us | 1.89 ms | 847.00 us | 903.00 us | 587.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.32 ms | on_target | 254.00 us | 596.00 us | 468.00 us | 1.68 ms | 846.00 us | 754.00 us | 532.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 988.00 us | on_target | 270.00 us | 364.00 us | 353.00 us | 2.01 ms | 830.00 us | 986.00 us | 647.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 988.00 us | on_target | 254.00 us | 343.00 us | 390.00 us | 2.01 ms | 846.00 us | 1.01 ms | 610.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 900.00 us | on_target | 252.00 us | 352.00 us | 295.00 us | 2.10 ms | 848.00 us | 998.00 us | 705.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.09 ms | on_target | 254.00 us | 460.00 us | 377.00 us | 1.91 ms | 846.00 us | 890.00 us | 623.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 254.00 us | 596.00 us | 468.00 us | 1.68 ms | 846.00 us | 754.00 us | 532.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 928.00 us | on_target | 253.00 us | 514.00 us | 161.00 us | 2.07 ms | 847.00 us | 836.00 us | 839.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.06 ms | on_target | 254.00 us | 494.00 us | 308.00 us | 1.94 ms | 846.00 us | 856.00 us | 692.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 932.00 us | on_target | 257.00 us | 487.00 us | 187.00 us | 2.07 ms | 843.00 us | 863.00 us | 813.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 998.00 us | on_target | 252.00 us | 499.00 us | 246.00 us | 2.00 ms | 848.00 us | 851.00 us | 754.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 985.00 us | on_target | 266.00 us | 503.00 us | 215.00 us | 2.02 ms | 834.00 us | 847.00 us | 785.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.09 ms | on_target | 254.00 us | 460.00 us | 377.00 us | 1.91 ms | 846.00 us | 890.00 us | 623.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.01 ms | on_target | 250.00 us | 479.00 us | 277.00 us | 1.99 ms | 850.00 us | 871.00 us | 723.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 956.00 us | on_target | 253.00 us | 477.00 us | 225.00 us | 2.04 ms | 847.00 us | 873.00 us | 775.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.09 ms | on_target | 258.00 us | 455.00 us | 377.00 us | 1.91 ms | 842.00 us | 895.00 us | 623.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.04 ms | on_target | 257.00 us | 443.00 us | 339.00 us | 1.96 ms | 843.00 us | 907.00 us | 661.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 889.00 us | on_target | 261.00 us | 498.00 us | 130.00 us | 2.11 ms | 839.00 us | 852.00 us | 870.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 941.00 us | on_target | 255.00 us | 458.00 us | 227.00 us | 2.06 ms | 845.00 us | 892.00 us | 773.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 945.00 us | on_target | 259.00 us | 438.00 us | 247.00 us | 2.06 ms | 841.00 us | 912.00 us | 753.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.21 ms | on_target | 298.00 us | 492.00 us | 418.00 us | 1.79 ms | 802.00 us | 858.00 us | 582.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.05 ms | on_target | 268.00 us | 477.00 us | 300.00 us | 1.95 ms | 832.00 us | 873.00 us | 700.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.02 ms | on_target | 253.00 us | 430.00 us | 334.00 us | 1.98 ms | 847.00 us | 920.00 us | 666.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 946.00 us | on_target | 256.00 us | 453.00 us | 236.00 us | 2.05 ms | 844.00 us | 897.00 us | 764.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 1.01 ms | on_target | 263.00 us | 491.00 us | 258.00 us | 1.99 ms | 837.00 us | 859.00 us | 742.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 962.00 us | on_target | 260.00 us | 481.00 us | 219.00 us | 2.04 ms | 840.00 us | 869.00 us | 781.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 254.00 us | 596.00 us | 468.00 us | 1.68 ms | 846.00 us | 754.00 us | 532.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 928.00 us | on_target | 253.00 us | 514.00 us | 161.00 us | 2.07 ms | 847.00 us | 836.00 us | 839.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.06 ms | on_target | 254.00 us | 494.00 us | 308.00 us | 1.94 ms | 846.00 us | 856.00 us | 692.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 998.00 us | on_target | 252.00 us | 499.00 us | 246.00 us | 2.00 ms | 848.00 us | 851.00 us | 754.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 932.00 us | on_target | 257.00 us | 487.00 us | 187.00 us | 2.07 ms | 843.00 us | 863.00 us | 813.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 985.00 us | on_target | 266.00 us | 503.00 us | 215.00 us | 2.02 ms | 834.00 us | 847.00 us | 785.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.01 ms | on_target | 250.00 us | 479.00 us | 277.00 us | 1.99 ms | 850.00 us | 871.00 us | 723.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.21 ms | on_target | 298.00 us | 492.00 us | 418.00 us | 1.79 ms | 802.00 us | 858.00 us | 582.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 1.01 ms | on_target | 263.00 us | 491.00 us | 258.00 us | 1.99 ms | 837.00 us | 859.00 us | 742.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 889.00 us | on_target | 261.00 us | 498.00 us | 130.00 us | 2.11 ms | 839.00 us | 852.00 us | 870.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.05 ms | on_target | 268.00 us | 477.00 us | 300.00 us | 1.95 ms | 832.00 us | 873.00 us | 700.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.06 ms | on_target | 260.00 us | 474.00 us | 327.00 us | 1.94 ms | 840.00 us | 876.00 us | 673.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 962.00 us | on_target | 260.00 us | 481.00 us | 219.00 us | 2.04 ms | 840.00 us | 869.00 us | 781.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 956.00 us | on_target | 253.00 us | 477.00 us | 225.00 us | 2.04 ms | 847.00 us | 873.00 us | 775.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.09 ms | on_target | 258.00 us | 455.00 us | 377.00 us | 1.91 ms | 842.00 us | 895.00 us | 623.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.09 ms | on_target | 254.00 us | 460.00 us | 377.00 us | 1.91 ms | 846.00 us | 890.00 us | 623.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 941.00 us | on_target | 255.00 us | 458.00 us | 227.00 us | 2.06 ms | 845.00 us | 892.00 us | 773.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 908.00 us | on_target | 260.00 us | 444.00 us | 203.00 us | 2.09 ms | 840.00 us | 906.00 us | 797.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 946.00 us | on_target | 256.00 us | 453.00 us | 236.00 us | 2.05 ms | 844.00 us | 897.00 us | 764.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 958.00 us | on_target | 262.00 us | 454.00 us | 241.00 us | 2.04 ms | 838.00 us | 896.00 us | 759.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

