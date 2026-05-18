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
| estimated_total | 917.75 us | 905.03 us | 1.13 ms | 1.49 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 258.61 us | 255.33 us | 269.02 us | 622.17 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 404.78 us | 395.15 us | 497.97 us | 624.24 us |
| run_length_ccl_scan | 389.57 us | 379.75 us | 478.45 us | 599.61 us |
| run_length_ccl_finalize | 14.81 us | 14.28 us | 20.66 us | 28.00 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 14.81 us | 14.28 us | 20.66 us | 28.00 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 254.36 us | 244.32 us | 431.00 us | 670.86 us |
| roi_decode | 3.71 us | 3.37 us | 7.18 us | 10.28 us |
| roi_prefilter_candidate_decode_total | 258.20 us | 249.45 us | 433.88 us | 674.44 us |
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
| real max | 1.49 ms |
| diagnostic max without single slowest frame | 1.47 ms |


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
| total | 117 | 1.49 ms | 378.00 us | 568.00 us | 543.00 us | 18552 | 29.27% | 67.93% | 2.78% | 9 | 46587 | 8 | 45267 | 29041 | 6 | 86.12% | 71.27% | 4876 |
| ccl | 38 | 1.37 ms | 263.00 us | 624.00 us | 484.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 81.19% | 7905 |
| roi | 3 | 1.32 ms | 261.00 us | 383.00 us | 670.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 82.68% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 117 | 1.49 ms | 568.00 us | 543.00 us | 18552 | 5431 | 12604 | 517 | 29.27% | 67.93% | 2.78% | 9 | 46587 | 8 | 45267 | 29041 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.37 ms | 624.00 us | 484.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.32 ms | 383.00 us | 670.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.32 ms | 261.00 us | 383.00 us | 670.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 82.68% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 1.13 ms | 251.00 us | 393.00 us | 489.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 38.85% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 1.08 ms | 249.00 us | 350.00 us | 478.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 74.05% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 121 | 1.19 ms | 259.00 us | 461.00 us | 464.00 us | 12 | 62970 | 8 | 57681 | 7210 | 38640 | 6 | 88.21% | 68.10% | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 20 | 1.12 ms | 253.00 us | 420.00 us | 448.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 71.87% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 13 | 1.04 ms | 252.00 us | 355.00 us | 430.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 64.41% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 160 | 1.06 ms | 245.00 us | 399.00 us | 416.00 us | 9 | 36760 | 8 | 35434 | 4429 | 19440 | 3 | 14.62% | 18.75% | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 177 | 1.01 ms | 246.00 us | 366.00 us | 395.00 us | 8 | 20333 | 8 | 20333 | 2541 | 4900 | 4 | 45.58% | 70.88% | 4 | 3692 | 16612 | 25.48% | 71.27% | 3.23% |
| 150 | 959.00 us | 241.00 us | 336.00 us | 381.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 73.22% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 77 | 994.00 us | 261.00 us | 357.00 us | 374.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 75.40% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 670.00 us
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
- roi_time: 670.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 165.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.62% | 31.60% |
| 2 | 133.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 19.85% | 25.59% |
| 3 | 45.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.71% | 7.12% |
| 4 | 35.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.22% | 5.47% |
| 5 | 34.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.07% | 5.21% |
| 6 | 26.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.88% | 4.01% |
| 7 | 24.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.58% | 4.05% |
| 8 | 24.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.58% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 28.13 ms | 82.01% | 367 | 6.17 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 34.29 ms | 25.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.84 ms | 64.28% | 72 | 2.13 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 5.98 ms | 44.00 us | 7 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 999.00 us | 72.86% | 2 | 372.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.37 ms | 171.00 us | 6 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 235.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.71% | 0.71% |
| 2 | 225.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.68% | 1.39% |
| 3 | 199.00 us | 3034 | 658 | 21.68% | 138 | 782 | 0 | 37 | 0.60% | 1.99% |
| 4 | 165.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.50% | 2.49% |
| 5 | 158.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.47% | 2.97% |
| 6 | 139.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 3.40% |
| 7 | 133.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 3.80% |
| 8 | 132.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 4.20% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.32 ms | 670.00 us | 554.00 us | 82.68% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 116 | 1.47 ms | 530.00 us | 416.00 us | 78.49% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 3 | 38 | 1.37 ms | 484.00 us | 393.00 us | 81.19% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 117 | 1.49 ms | 543.00 us | 387.00 us | 71.27% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 5 | 7 | 1.16 ms | 438.00 us | 361.00 us | 82.42% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |
| 6 | 199 | 1.08 ms | 478.00 us | 354.00 us | 74.05% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 7 | 49 | 1.11 ms | 415.00 us | 335.00 us | 80.72% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 8 | 20 | 1.12 ms | 448.00 us | 322.00 us | 71.87% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 9 | 27 | 1.14 ms | 412.00 us | 322.00 us | 78.15% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 10 | 121 | 1.19 ms | 464.00 us | 316.00 us | 68.10% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 11 | 70 | 1.04 ms | 368.00 us | 295.00 us | 80.16% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |
| 12 | 163 | 997.00 us | 372.00 us | 293.00 us | 78.76% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 554.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 116 | 416.00 us | 6 | 40701 | 5 | 0 | 1 | small |
| 3 | 38 | 393.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 117 | 387.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 5 | 7 | 361.00 us | 10 | 30125 | 9 | 1 | 0 | small |
| 6 | 199 | 354.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 7 | 49 | 335.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 8 | 20 | 322.00 us | 10 | 26715 | 9 | 1 | 0 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.71 ms | 82.00 us | 32.00 us | 192.00 us |
| 4-7 | 125 | 672 | 1751330 | 21.16 ms | 169.00 us | 31.00 us | 416.00 us |
| 8-11 | 29 | 259 | 639834 | 7.77 ms | 268.00 us | 30.00 us | 554.00 us |
| 12+ | 1 | 12 | 26041 | 322.00 us | 322.00 us | 26.00 us | 322.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 13.64 us | 12.00 us | 24.00 us | 102.00 us | 14.43 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 13.52 us | 12.00 us | 24.00 us | 101.00 us | 14.31 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.66 us | 12.00 us | 23.00 us | 119.00 us | 14.45 ms |
| quad_filter | 1.94 us | 2.00 us | 3.00 us | 164.00 us | 2.05 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2855 |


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
| 117 | 1.49 ms | on_target | 378.00 us | 568.00 us | 543.00 us | 1.51 ms | 722.00 us | 782.00 us | 457.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 71.27% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 116 | 1.47 ms | on_target | 339.00 us | 600.00 us | 530.00 us | 1.53 ms | 761.00 us | 750.00 us | 470.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 78.49% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 0 | 1.42 ms | on_target | 622.00 us | 456.00 us | 341.00 us | 1.58 ms | 478.00 us | 894.00 us | 659.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 66.86% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 38 | 1.37 ms | on_target | 263.00 us | 624.00 us | 484.00 us | 1.63 ms | 837.00 us | 726.00 us | 516.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.19% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 1.32 ms | on_target | 261.00 us | 383.00 us | 670.00 us | 1.68 ms | 839.00 us | 967.00 us | 330.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.68% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 5 | 1.24 ms | on_target | 320.00 us | 509.00 us | 405.00 us | 1.76 ms | 780.00 us | 841.00 us | 595.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 61.72% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 121 | 1.19 ms | on_target | 259.00 us | 461.00 us | 464.00 us | 1.81 ms | 841.00 us | 889.00 us | 536.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.10% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 7 | 1.16 ms | on_target | 285.00 us | 439.00 us | 438.00 us | 1.84 ms | 815.00 us | 911.00 us | 562.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 82.42% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 27 | 1.14 ms | on_target | 247.00 us | 484.00 us | 412.00 us | 1.86 ms | 853.00 us | 866.00 us | 588.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.15% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 161 | 1.13 ms | on_target | 251.00 us | 393.00 us | 489.00 us | 1.87 ms | 849.00 us | 957.00 us | 511.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 38.85% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 124 | 1.13 ms | on_target | 255.00 us | 481.00 us | 392.00 us | 1.87 ms | 845.00 us | 869.00 us | 608.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.62% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 20 | 1.12 ms | on_target | 253.00 us | 420.00 us | 448.00 us | 1.88 ms | 847.00 us | 930.00 us | 552.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.87% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.11 ms | on_target | 248.00 us | 445.00 us | 415.00 us | 1.89 ms | 852.00 us | 905.00 us | 585.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.72% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 146 | 1.11 ms | on_target | 319.00 us | 468.00 us | 319.00 us | 1.89 ms | 781.00 us | 882.00 us | 681.00 us | 4112 | 8 | 8 | 23667 | 5 | 61.92% | 52.97% | 3 | 2 | 15917 | 4678 | 10679 | 560 | 15100 | 11887 | 11887 | 0 | 0 | 648 | 566 |
| 78 | 1.09 ms | on_target | 341.00 us | 468.00 us | 281.00 us | 1.91 ms | 759.00 us | 882.00 us | 719.00 us | 3990 | 7 | 7 | 16200 | 5 | 70.03% | 64.76% | 2 | 1 | 15185 | 4407 | 10383 | 395 | 14372 | 11246 | 11246 | 0 | 0 | 468 | 417 |
| 169 | 1.09 ms | on_target | 246.00 us | 472.00 us | 368.00 us | 1.91 ms | 854.00 us | 878.00 us | 632.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.80% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 199 | 1.08 ms | on_target | 249.00 us | 350.00 us | 478.00 us | 1.92 ms | 851.00 us | 1.00 ms | 522.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 74.05% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 28 | 1.08 ms | on_target | 254.00 us | 527.00 us | 295.00 us | 1.92 ms | 846.00 us | 823.00 us | 705.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.94% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 133 | 1.08 ms | on_target | 348.00 us | 451.00 us | 275.00 us | 1.92 ms | 752.00 us | 899.00 us | 725.00 us | 2872 | 6 | 6 | 16734 | 4 | 59.42% | 64.00% | 2 | 2 | 13652 | 3371 | 9788 | 493 | 12862 | 10845 | 10845 | 0 | 0 | 564 | 499 |
| 36 | 1.06 ms | on_target | 256.00 us | 497.00 us | 311.00 us | 1.94 ms | 844.00 us | 853.00 us | 689.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.77% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.42 ms | on_target | 622.00 us | 456.00 us | 341.00 us | 1.58 ms | 478.00 us | 894.00 us | 659.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 66.86% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 117 | 1.49 ms | on_target | 378.00 us | 568.00 us | 543.00 us | 1.51 ms | 722.00 us | 782.00 us | 457.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 71.27% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 133 | 1.08 ms | on_target | 348.00 us | 451.00 us | 275.00 us | 1.92 ms | 752.00 us | 899.00 us | 725.00 us | 2872 | 6 | 6 | 16734 | 4 | 59.42% | 64.00% | 2 | 2 | 13652 | 3371 | 9788 | 493 | 12862 | 10845 | 10845 | 0 | 0 | 564 | 499 |
| 78 | 1.09 ms | on_target | 341.00 us | 468.00 us | 281.00 us | 1.91 ms | 759.00 us | 882.00 us | 719.00 us | 3990 | 7 | 7 | 16200 | 5 | 70.03% | 64.76% | 2 | 1 | 15185 | 4407 | 10383 | 395 | 14372 | 11246 | 11246 | 0 | 0 | 468 | 417 |
| 116 | 1.47 ms | on_target | 339.00 us | 600.00 us | 530.00 us | 1.53 ms | 761.00 us | 750.00 us | 470.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 78.49% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 5 | 1.24 ms | on_target | 320.00 us | 509.00 us | 405.00 us | 1.76 ms | 780.00 us | 841.00 us | 595.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 61.72% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 146 | 1.11 ms | on_target | 319.00 us | 468.00 us | 319.00 us | 1.89 ms | 781.00 us | 882.00 us | 681.00 us | 4112 | 8 | 8 | 23667 | 5 | 61.92% | 52.97% | 3 | 2 | 15917 | 4678 | 10679 | 560 | 15100 | 11887 | 11887 | 0 | 0 | 648 | 566 |
| 61 | 983.00 us | on_target | 306.00 us | 427.00 us | 249.00 us | 2.02 ms | 794.00 us | 923.00 us | 751.00 us | 4614 | 7 | 7 | 17614 | 5 | 80.68% | 73.09% | 2 | 1 | 18053 | 5138 | 12427 | 488 | 17245 | 13484 | 13484 | 0 | 0 | 569 | 524 |
| 7 | 1.16 ms | on_target | 285.00 us | 439.00 us | 438.00 us | 1.84 ms | 815.00 us | 911.00 us | 562.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 82.42% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 164 | 1.00 ms | on_target | 269.00 us | 372.00 us | 363.00 us | 2.00 ms | 831.00 us | 978.00 us | 637.00 us | 4197 | 11 | 11 | 28866 | 9 | 81.06% | 71.90% | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |
| 74 | 940.00 us | on_target | 265.00 us | 358.00 us | 316.00 us | 2.06 ms | 835.00 us | 992.00 us | 684.00 us | 3538 | 10 | 9 | 22669 | 7 | 81.31% | 73.73% | 2 | 0 | 14928 | 4004 | 10487 | 437 | 14112 | 11432 | 11432 | 0 | 0 | 508 | 466 |
| 87 | 730.00 us | on_target | 265.00 us | 317.00 us | 146.00 us | 2.27 ms | 835.00 us | 1.03 ms | 854.00 us | 3023 | 5 | 5 | 11522 | 4 | 77.43% | 73.28% | 1 | 1 | 13505 | 3449 | 9670 | 386 | 12692 | 10526 | 10526 | 0 | 0 | 470 | 426 |
| 92 | 986.00 us | on_target | 265.00 us | 408.00 us | 312.00 us | 2.01 ms | 835.00 us | 942.00 us | 688.00 us | 5019 | 8 | 8 | 23545 | 6 | 76.14% | 71.47% | 2 | 2 | 17707 | 5469 | 11817 | 421 | 16897 | 12728 | 12728 | 0 | 0 | 490 | 450 |
| 70 | 1.04 ms | on_target | 264.00 us | 409.00 us | 368.00 us | 1.96 ms | 836.00 us | 941.00 us | 632.00 us | 4667 | 10 | 10 | 25338 | 9 | 91.28% | 80.16% | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 38 | 1.37 ms | on_target | 263.00 us | 624.00 us | 484.00 us | 1.63 ms | 837.00 us | 726.00 us | 516.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.19% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 66 | 862.00 us | on_target | 263.00 us | 440.00 us | 158.00 us | 2.14 ms | 837.00 us | 910.00 us | 842.00 us | 5093 | 6 | 6 | 11299 | 4 | 69.86% | 63.29% | 2 | 0 | 18283 | 5530 | 12323 | 430 | 17466 | 13238 | 13238 | 0 | 0 | 485 | 437 |
| 73 | 767.00 us | on_target | 263.00 us | 362.00 us | 140.00 us | 2.23 ms | 837.00 us | 988.00 us | 860.00 us | 3700 | 5 | 5 | 10203 | 4 | 77.88% | 70.00% | 1 | 0 | 15085 | 4136 | 10537 | 412 | 14298 | 11424 | 11424 | 0 | 0 | 475 | 436 |
| 94 | 916.00 us | on_target | 263.00 us | 417.00 us | 235.00 us | 2.08 ms | 837.00 us | 933.00 us | 765.00 us | 5112 | 7 | 7 | 17698 | 5 | 67.66% | 66.80% | 2 | 2 | 17680 | 5571 | 11674 | 435 | 16868 | 12616 | 12616 | 0 | 0 | 507 | 459 |
| 100 | 865.00 us | on_target | 263.00 us | 319.00 us | 282.00 us | 2.13 ms | 837.00 us | 1.03 ms | 718.00 us | 2943 | 9 | 9 | 21929 | 7 | 72.91% | 70.92% | 2 | 2 | 13495 | 3361 | 9750 | 384 | 12675 | 10599 | 10599 | 0 | 0 | 465 | 418 |
| 110 | 917.00 us | on_target | 263.00 us | 445.00 us | 208.00 us | 2.08 ms | 837.00 us | 905.00 us | 792.00 us | 5125 | 6 | 6 | 16649 | 4 | 59.91% | 62.01% | 2 | 1 | 19721 | 5619 | 13645 | 457 | 18884 | 14634 | 14634 | 0 | 0 | 532 | 494 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.37 ms | on_target | 263.00 us | 624.00 us | 484.00 us | 1.63 ms | 837.00 us | 726.00 us | 516.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.19% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 116 | 1.47 ms | on_target | 339.00 us | 600.00 us | 530.00 us | 1.53 ms | 761.00 us | 750.00 us | 470.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 78.49% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 117 | 1.49 ms | on_target | 378.00 us | 568.00 us | 543.00 us | 1.51 ms | 722.00 us | 782.00 us | 457.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 71.27% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 39 | 976.00 us | on_target | 257.00 us | 551.00 us | 167.00 us | 2.02 ms | 843.00 us | 799.00 us | 833.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.87% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.08 ms | on_target | 254.00 us | 527.00 us | 295.00 us | 1.92 ms | 846.00 us | 823.00 us | 705.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.94% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.04 ms | on_target | 257.00 us | 521.00 us | 261.00 us | 1.96 ms | 843.00 us | 829.00 us | 739.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 73.94% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 40 | 1.01 ms | on_target | 256.00 us | 520.00 us | 234.00 us | 1.99 ms | 844.00 us | 830.00 us | 766.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 67.94% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 5 | 1.24 ms | on_target | 320.00 us | 509.00 us | 405.00 us | 1.76 ms | 780.00 us | 841.00 us | 595.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 61.72% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 29 | 955.00 us | on_target | 248.00 us | 507.00 us | 198.00 us | 2.04 ms | 852.00 us | 843.00 us | 802.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 75.75% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 971.00 us | on_target | 258.00 us | 497.00 us | 214.00 us | 2.03 ms | 842.00 us | 853.00 us | 786.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.63% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 36 | 1.06 ms | on_target | 256.00 us | 497.00 us | 311.00 us | 1.94 ms | 844.00 us | 853.00 us | 689.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.77% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 30 | 1.02 ms | on_target | 247.00 us | 496.00 us | 276.00 us | 1.98 ms | 853.00 us | 854.00 us | 724.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.78% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 60 | 1.05 ms | on_target | 248.00 us | 496.00 us | 309.00 us | 1.95 ms | 852.00 us | 854.00 us | 691.00 us | 4761 | 6 | 6 | 15492 | 4 | 78.01% | 66.99% | 2 | 0 | 18562 | 5319 | 12719 | 524 | 17750 | 13844 | 13844 | 0 | 0 | 601 | 558 |
| 35 | 1.01 ms | on_target | 257.00 us | 494.00 us | 257.00 us | 1.99 ms | 843.00 us | 856.00 us | 743.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.31% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 884.00 us | on_target | 256.00 us | 493.00 us | 134.00 us | 2.12 ms | 844.00 us | 857.00 us | 866.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.07% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 33 | 961.00 us | on_target | 255.00 us | 487.00 us | 218.00 us | 2.04 ms | 845.00 us | 863.00 us | 782.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.59% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 27 | 1.14 ms | on_target | 247.00 us | 484.00 us | 412.00 us | 1.86 ms | 853.00 us | 866.00 us | 588.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.15% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 34 | 1.06 ms | on_target | 260.00 us | 482.00 us | 320.00 us | 1.94 ms | 840.00 us | 868.00 us | 680.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.37% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 124 | 1.13 ms | on_target | 255.00 us | 481.00 us | 392.00 us | 1.87 ms | 845.00 us | 869.00 us | 608.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.62% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 123 | 975.00 us | on_target | 261.00 us | 478.00 us | 236.00 us | 2.02 ms | 839.00 us | 872.00 us | 764.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 55.93% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.32 ms | on_target | 261.00 us | 383.00 us | 670.00 us | 1.68 ms | 839.00 us | 967.00 us | 330.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.68% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.49 ms | on_target | 378.00 us | 568.00 us | 543.00 us | 1.51 ms | 722.00 us | 782.00 us | 457.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 71.27% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 116 | 1.47 ms | on_target | 339.00 us | 600.00 us | 530.00 us | 1.53 ms | 761.00 us | 750.00 us | 470.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 78.49% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.13 ms | on_target | 251.00 us | 393.00 us | 489.00 us | 1.87 ms | 849.00 us | 957.00 us | 511.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 38.85% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 1.37 ms | on_target | 263.00 us | 624.00 us | 484.00 us | 1.63 ms | 837.00 us | 726.00 us | 516.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.19% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 199 | 1.08 ms | on_target | 249.00 us | 350.00 us | 478.00 us | 1.92 ms | 851.00 us | 1.00 ms | 522.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 74.05% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 121 | 1.19 ms | on_target | 259.00 us | 461.00 us | 464.00 us | 1.81 ms | 841.00 us | 889.00 us | 536.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.10% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 1.12 ms | on_target | 253.00 us | 420.00 us | 448.00 us | 1.88 ms | 847.00 us | 930.00 us | 552.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.87% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 7 | 1.16 ms | on_target | 285.00 us | 439.00 us | 438.00 us | 1.84 ms | 815.00 us | 911.00 us | 562.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 82.42% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 13 | 1.04 ms | on_target | 252.00 us | 355.00 us | 430.00 us | 1.96 ms | 848.00 us | 995.00 us | 570.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 64.41% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 160 | 1.06 ms | on_target | 245.00 us | 399.00 us | 416.00 us | 1.94 ms | 855.00 us | 951.00 us | 584.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.75% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 49 | 1.11 ms | on_target | 248.00 us | 445.00 us | 415.00 us | 1.89 ms | 852.00 us | 905.00 us | 585.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.72% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 1.14 ms | on_target | 247.00 us | 484.00 us | 412.00 us | 1.86 ms | 853.00 us | 866.00 us | 588.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.15% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 5 | 1.24 ms | on_target | 320.00 us | 509.00 us | 405.00 us | 1.76 ms | 780.00 us | 841.00 us | 595.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 61.72% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 177 | 1.01 ms | on_target | 246.00 us | 366.00 us | 395.00 us | 1.99 ms | 854.00 us | 984.00 us | 605.00 us | 3692 | 8 | 8 | 20333 | 4 | 45.58% | 70.88% | 4 | 1 | 16612 | 4234 | 11841 | 537 | 15792 | 13006 | 13006 | 0 | 0 | 628 | 542 |
| 124 | 1.13 ms | on_target | 255.00 us | 481.00 us | 392.00 us | 1.87 ms | 845.00 us | 869.00 us | 608.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.62% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 1.03 ms | on_target | 261.00 us | 385.00 us | 382.00 us | 1.97 ms | 839.00 us | 965.00 us | 618.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.56% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 150 | 959.00 us | on_target | 241.00 us | 336.00 us | 381.00 us | 2.04 ms | 859.00 us | 1.01 ms | 619.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.22% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 77 | 994.00 us | on_target | 261.00 us | 357.00 us | 374.00 us | 2.01 ms | 839.00 us | 993.00 us | 626.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 75.40% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 153 | 1.04 ms | on_target | 247.00 us | 414.00 us | 374.00 us | 1.96 ms | 853.00 us | 936.00 us | 626.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 66.04% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.19 ms | on_target | 259.00 us | 461.00 us | 464.00 us | 1.81 ms | 841.00 us | 889.00 us | 536.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.10% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.32 ms | on_target | 261.00 us | 383.00 us | 670.00 us | 1.68 ms | 839.00 us | 967.00 us | 330.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.68% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.49 ms | on_target | 378.00 us | 568.00 us | 543.00 us | 1.51 ms | 722.00 us | 782.00 us | 457.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 71.27% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.13 ms | on_target | 255.00 us | 481.00 us | 392.00 us | 1.87 ms | 845.00 us | 869.00 us | 608.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.62% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 1.03 ms | on_target | 261.00 us | 385.00 us | 382.00 us | 1.97 ms | 839.00 us | 965.00 us | 618.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.56% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 1.01 ms | on_target | 263.00 us | 407.00 us | 343.00 us | 1.99 ms | 837.00 us | 943.00 us | 657.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 55.10% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.47 ms | on_target | 339.00 us | 600.00 us | 530.00 us | 1.53 ms | 761.00 us | 750.00 us | 470.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 78.49% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.13 ms | on_target | 251.00 us | 393.00 us | 489.00 us | 1.87 ms | 849.00 us | 957.00 us | 511.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 38.85% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 945.00 us | on_target | 257.00 us | 366.00 us | 320.00 us | 2.06 ms | 843.00 us | 984.00 us | 680.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 60.00% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.08 ms | on_target | 249.00 us | 350.00 us | 478.00 us | 1.92 ms | 851.00 us | 1.00 ms | 522.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 74.05% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.06 ms | on_target | 245.00 us | 399.00 us | 416.00 us | 1.94 ms | 855.00 us | 951.00 us | 584.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.75% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.04 ms | on_target | 252.00 us | 355.00 us | 430.00 us | 1.96 ms | 848.00 us | 995.00 us | 570.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 64.41% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 996.00 us | on_target | 244.00 us | 379.00 us | 372.00 us | 2.00 ms | 856.00 us | 971.00 us | 628.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 55.37% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.12 ms | on_target | 253.00 us | 420.00 us | 448.00 us | 1.88 ms | 847.00 us | 930.00 us | 552.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.87% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.11 ms | on_target | 248.00 us | 445.00 us | 415.00 us | 1.89 ms | 852.00 us | 905.00 us | 585.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.72% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.37 ms | on_target | 263.00 us | 624.00 us | 484.00 us | 1.63 ms | 837.00 us | 726.00 us | 516.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.19% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 1.16 ms | on_target | 285.00 us | 439.00 us | 438.00 us | 1.84 ms | 815.00 us | 911.00 us | 562.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 82.42% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 959.00 us | on_target | 241.00 us | 336.00 us | 381.00 us | 2.04 ms | 859.00 us | 1.01 ms | 619.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.22% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 892.00 us | on_target | 250.00 us | 352.00 us | 289.00 us | 2.11 ms | 850.00 us | 998.00 us | 711.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 50.86% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.09 ms | on_target | 246.00 us | 472.00 us | 368.00 us | 1.91 ms | 854.00 us | 878.00 us | 632.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.80% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.37 ms | on_target | 263.00 us | 624.00 us | 484.00 us | 1.63 ms | 837.00 us | 726.00 us | 516.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.19% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 976.00 us | on_target | 257.00 us | 551.00 us | 167.00 us | 2.02 ms | 843.00 us | 799.00 us | 833.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.87% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.08 ms | on_target | 254.00 us | 527.00 us | 295.00 us | 1.92 ms | 846.00 us | 823.00 us | 705.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.94% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 955.00 us | on_target | 248.00 us | 507.00 us | 198.00 us | 2.04 ms | 852.00 us | 843.00 us | 802.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 75.75% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.04 ms | on_target | 257.00 us | 521.00 us | 261.00 us | 1.96 ms | 843.00 us | 829.00 us | 739.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 73.94% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 971.00 us | on_target | 258.00 us | 497.00 us | 214.00 us | 2.03 ms | 842.00 us | 853.00 us | 786.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.63% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.09 ms | on_target | 246.00 us | 472.00 us | 368.00 us | 1.91 ms | 854.00 us | 878.00 us | 632.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.80% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.02 ms | on_target | 247.00 us | 496.00 us | 276.00 us | 1.98 ms | 853.00 us | 854.00 us | 724.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.78% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 1.01 ms | on_target | 256.00 us | 520.00 us | 234.00 us | 1.99 ms | 844.00 us | 830.00 us | 766.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 67.94% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.13 ms | on_target | 255.00 us | 481.00 us | 392.00 us | 1.87 ms | 845.00 us | 869.00 us | 608.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.62% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.02 ms | on_target | 244.00 us | 448.00 us | 331.00 us | 1.98 ms | 856.00 us | 902.00 us | 669.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 62.53% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 884.00 us | on_target | 256.00 us | 493.00 us | 134.00 us | 2.12 ms | 844.00 us | 857.00 us | 866.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.07% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 975.00 us | on_target | 261.00 us | 478.00 us | 236.00 us | 2.02 ms | 839.00 us | 872.00 us | 764.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 55.93% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 937.00 us | on_target | 246.00 us | 442.00 us | 247.00 us | 2.06 ms | 854.00 us | 908.00 us | 753.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 55.06% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.14 ms | on_target | 247.00 us | 484.00 us | 412.00 us | 1.86 ms | 853.00 us | 866.00 us | 588.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.15% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.06 ms | on_target | 256.00 us | 497.00 us | 311.00 us | 1.94 ms | 844.00 us | 853.00 us | 689.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.77% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.01 ms | on_target | 247.00 us | 439.00 us | 324.00 us | 1.99 ms | 853.00 us | 911.00 us | 676.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 66.97% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 975.00 us | on_target | 255.00 us | 476.00 us | 242.00 us | 2.02 ms | 845.00 us | 874.00 us | 758.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 83.05% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 1.01 ms | on_target | 257.00 us | 494.00 us | 257.00 us | 1.99 ms | 843.00 us | 856.00 us | 743.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.31% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 961.00 us | on_target | 255.00 us | 487.00 us | 218.00 us | 2.04 ms | 845.00 us | 863.00 us | 782.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.59% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.37 ms | on_target | 263.00 us | 624.00 us | 484.00 us | 1.63 ms | 837.00 us | 726.00 us | 516.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.19% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 976.00 us | on_target | 257.00 us | 551.00 us | 167.00 us | 2.02 ms | 843.00 us | 799.00 us | 833.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.87% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.08 ms | on_target | 254.00 us | 527.00 us | 295.00 us | 1.92 ms | 846.00 us | 823.00 us | 705.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.94% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.04 ms | on_target | 257.00 us | 521.00 us | 261.00 us | 1.96 ms | 843.00 us | 829.00 us | 739.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 73.94% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 955.00 us | on_target | 248.00 us | 507.00 us | 198.00 us | 2.04 ms | 852.00 us | 843.00 us | 802.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 75.75% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 971.00 us | on_target | 258.00 us | 497.00 us | 214.00 us | 2.03 ms | 842.00 us | 853.00 us | 786.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.63% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.02 ms | on_target | 247.00 us | 496.00 us | 276.00 us | 1.98 ms | 853.00 us | 854.00 us | 724.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.78% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.14 ms | on_target | 247.00 us | 484.00 us | 412.00 us | 1.86 ms | 853.00 us | 866.00 us | 588.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.15% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 1.01 ms | on_target | 257.00 us | 494.00 us | 257.00 us | 1.99 ms | 843.00 us | 856.00 us | 743.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.31% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 884.00 us | on_target | 256.00 us | 493.00 us | 134.00 us | 2.12 ms | 844.00 us | 857.00 us | 866.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.07% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.06 ms | on_target | 256.00 us | 497.00 us | 311.00 us | 1.94 ms | 844.00 us | 853.00 us | 689.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.77% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.06 ms | on_target | 260.00 us | 482.00 us | 320.00 us | 1.94 ms | 840.00 us | 868.00 us | 680.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.37% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 961.00 us | on_target | 255.00 us | 487.00 us | 218.00 us | 2.04 ms | 845.00 us | 863.00 us | 782.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.59% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 1.01 ms | on_target | 256.00 us | 520.00 us | 234.00 us | 1.99 ms | 844.00 us | 830.00 us | 766.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 67.94% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.13 ms | on_target | 255.00 us | 481.00 us | 392.00 us | 1.87 ms | 845.00 us | 869.00 us | 608.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.62% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.09 ms | on_target | 246.00 us | 472.00 us | 368.00 us | 1.91 ms | 854.00 us | 878.00 us | 632.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.80% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 975.00 us | on_target | 261.00 us | 478.00 us | 236.00 us | 2.02 ms | 839.00 us | 872.00 us | 764.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 55.93% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 894.00 us | on_target | 250.00 us | 449.00 us | 194.00 us | 2.11 ms | 850.00 us | 901.00 us | 806.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.13% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 975.00 us | on_target | 255.00 us | 476.00 us | 242.00 us | 2.02 ms | 845.00 us | 874.00 us | 758.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 83.05% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 964.00 us | on_target | 258.00 us | 461.00 us | 244.00 us | 2.04 ms | 842.00 us | 889.00 us | 756.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 66.80% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

