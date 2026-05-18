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
| estimated_total | 903.59 us | 893.99 us | 1.13 ms | 1.47 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 251.44 us | 247.74 us | 259.47 us | 626.58 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 404.56 us | 395.44 us | 500.38 us | 627.84 us |
| run_length_ccl_scan | 388.96 us | 380.51 us | 479.06 us | 601.77 us |
| run_length_ccl_finalize | 15.26 us | 15.07 us | 20.67 us | 25.70 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 15.26 us | 15.07 us | 20.67 us | 25.70 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 247.59 us | 239.21 us | 423.14 us | 666.16 us |
| roi_decode | 3.58 us | 3.23 us | 6.87 us | 10.07 us |
| roi_prefilter_candidate_decode_total | 251.29 us | 243.85 us | 426.45 us | 669.58 us |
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
| real max | 1.47 ms |
| diagnostic max without single slowest frame | 1.36 ms |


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
| total | 0 | 1.47 ms | 626.00 us | 508.00 us | 335.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 67.46% | 3389 |
| ccl | 38 | 1.36 ms | 254.00 us | 627.00 us | 481.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 81.08% | 7905 |
| roi | 3 | 1.32 ms | 256.00 us | 395.00 us | 666.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 81.53% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.47 ms | 508.00 us | 335.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.36 ms | 627.00 us | 481.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.32 ms | 395.00 us | 666.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.32 ms | 256.00 us | 395.00 us | 666.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 81.53% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 199 | 1.12 ms | 261.00 us | 377.00 us | 486.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 73.04% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 161 | 1.13 ms | 245.00 us | 405.00 us | 484.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 39.25% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 20 | 1.12 ms | 247.00 us | 428.00 us | 450.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 70.22% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 13 | 1.05 ms | 245.00 us | 363.00 us | 438.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 62.78% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 117 | 1.09 ms | 245.00 us | 418.00 us | 429.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 70.86% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 150 | 989.00 us | 246.00 us | 350.00 us | 392.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 72.95% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 77 | 951.00 us | 246.00 us | 344.00 us | 360.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 73.88% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 666.00 us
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
- roi_time: 666.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 162.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.32% | 31.60% |
| 2 | 132.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 19.81% | 25.59% |
| 3 | 45.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.75% | 7.12% |
| 4 | 35.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.25% | 5.47% |
| 5 | 33.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 4.95% | 5.21% |
| 6 | 25.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.75% | 4.01% |
| 7 | 24.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.60% | 4.05% |
| 8 | 23.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.45% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 27.22 ms | 82.06% | 367 | 5.95 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 33.16 ms | 24.00 us | 10 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.76 ms | 64.28% | 72 | 2.09 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 5.85 ms | 43.00 us | 7 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 854.00 us | 70.28% | 2 | 361.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.22 ms | 151.00 us | 5 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 181.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.56% | 0.56% |
| 2 | 162.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.50% | 1.07% |
| 3 | 155.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.48% | 1.56% |
| 4 | 151.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.47% | 2.03% |
| 5 | 134.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.46% |
| 6 | 132.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.41% | 2.87% |
| 7 | 130.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.28% |
| 8 | 117.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.36% | 3.65% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.32 ms | 666.00 us | 543.00 us | 81.53% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 1.36 ms | 481.00 us | 390.00 us | 81.08% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 1.12 ms | 486.00 us | 355.00 us | 73.04% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 1.15 ms | 423.00 us | 337.00 us | 79.66% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 20 | 1.12 ms | 450.00 us | 316.00 us | 70.22% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 6 | 27 | 1.13 ms | 400.00 us | 312.00 us | 78.00% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 117 | 1.09 ms | 429.00 us | 304.00 us | 70.86% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 8 | 121 | 1.15 ms | 446.00 us | 303.00 us | 67.93% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 116 | 1.05 ms | 370.00 us | 294.00 us | 79.45% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 163 | 1.00 ms | 370.00 us | 290.00 us | 78.37% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 11 | 150 | 989.00 us | 392.00 us | 286.00 us | 72.95% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |
| 12 | 70 | 1.00 ms | 350.00 us | 278.00 us | 79.42% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 543.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 390.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 355.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 337.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 20 | 316.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 6 | 27 | 312.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 117 | 304.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 8 | 121 | 303.00 us | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.63 ms | 80.00 us | 31.00 us | 185.00 us |
| 4-7 | 125 | 672 | 1751330 | 20.26 ms | 162.00 us | 30.00 us | 304.00 us |
| 8-11 | 29 | 259 | 639834 | 7.62 ms | 262.00 us | 29.00 us | 543.00 us |
| 12+ | 1 | 12 | 26041 | 312.00 us | 312.00 us | 26.00 us | 312.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 12.92 us | 12.00 us | 23.00 us | 77.00 us | 13.67 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 12.79 us | 11.00 us | 23.00 us | 76.00 us | 13.54 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.49 us | 12.00 us | 22.00 us | 93.00 us | 14.27 ms |
| quad_filter | 1.72 us | 2.00 us | 3.00 us | 10.00 us | 1.82 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.3067 |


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
| 0 | 1.47 ms | on_target | 626.00 us | 508.00 us | 335.00 us | 1.53 ms | 474.00 us | 842.00 us | 665.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 67.46% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 38 | 1.36 ms | on_target | 254.00 us | 627.00 us | 481.00 us | 1.64 ms | 846.00 us | 723.00 us | 519.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.08% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 1.32 ms | on_target | 256.00 us | 395.00 us | 666.00 us | 1.68 ms | 844.00 us | 955.00 us | 334.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.53% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 49 | 1.15 ms | on_target | 254.00 us | 475.00 us | 423.00 us | 1.85 ms | 846.00 us | 875.00 us | 577.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.66% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 121 | 1.15 ms | on_target | 245.00 us | 456.00 us | 446.00 us | 1.85 ms | 855.00 us | 894.00 us | 554.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 67.93% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 161 | 1.13 ms | on_target | 245.00 us | 405.00 us | 484.00 us | 1.87 ms | 855.00 us | 945.00 us | 516.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.25% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 5 | 1.13 ms | on_target | 258.00 us | 440.00 us | 432.00 us | 1.87 ms | 842.00 us | 910.00 us | 568.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 55.78% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 27 | 1.13 ms | on_target | 241.00 us | 490.00 us | 400.00 us | 1.87 ms | 859.00 us | 860.00 us | 600.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.00% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 20 | 1.12 ms | on_target | 247.00 us | 428.00 us | 450.00 us | 1.88 ms | 853.00 us | 922.00 us | 550.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.22% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 199 | 1.12 ms | on_target | 261.00 us | 377.00 us | 486.00 us | 1.88 ms | 839.00 us | 973.00 us | 514.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.04% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 21 | 1.10 ms | on_target | 266.00 us | 509.00 us | 328.00 us | 1.90 ms | 834.00 us | 841.00 us | 672.00 us | 3923 | 9 | 9 | 20225 | 8 | 92.24% | 76.52% | 1 | 0 | 18320 | 4481 | 13335 | 504 | 17511 | 14438 | 14438 | 0 | 0 | 599 | 558 |
| 124 | 1.10 ms | on_target | 245.00 us | 474.00 us | 376.00 us | 1.90 ms | 855.00 us | 876.00 us | 624.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.35% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.09 ms | on_target | 244.00 us | 468.00 us | 381.00 us | 1.91 ms | 856.00 us | 882.00 us | 619.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.06% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 117 | 1.09 ms | on_target | 245.00 us | 418.00 us | 429.00 us | 1.91 ms | 855.00 us | 932.00 us | 571.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 70.86% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 45 | 1.07 ms | on_target | 253.00 us | 457.00 us | 355.00 us | 1.93 ms | 847.00 us | 893.00 us | 645.00 us | 4728 | 11 | 11 | 24303 | 8 | 84.24% | 73.52% | 3 | 1 | 19890 | 5250 | 14131 | 509 | 19074 | 15215 | 15215 | 0 | 0 | 575 | 522 |
| 160 | 1.06 ms | on_target | 244.00 us | 413.00 us | 407.00 us | 1.94 ms | 856.00 us | 937.00 us | 593.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.69% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 34 | 1.06 ms | on_target | 256.00 us | 487.00 us | 318.00 us | 1.94 ms | 844.00 us | 863.00 us | 682.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.83% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 36 | 1.06 ms | on_target | 253.00 us | 499.00 us | 308.00 us | 1.94 ms | 847.00 us | 851.00 us | 692.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.24% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 153 | 1.05 ms | on_target | 247.00 us | 423.00 us | 385.00 us | 1.95 ms | 853.00 us | 927.00 us | 615.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 65.71% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 28 | 1.05 ms | on_target | 246.00 us | 512.00 us | 292.00 us | 1.95 ms | 854.00 us | 838.00 us | 708.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.02% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.47 ms | on_target | 626.00 us | 508.00 us | 335.00 us | 1.53 ms | 474.00 us | 842.00 us | 665.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 67.46% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 6 | 861.00 us | on_target | 308.00 us | 369.00 us | 184.00 us | 2.14 ms | 792.00 us | 981.00 us | 816.00 us | 2692 | 5 | 5 | 16160 | 4 | 55.81% | 58.15% | 1 | 0 | 16975 | 3163 | 13370 | 442 | 16154 | 14339 | 14339 | 0 | 0 | 527 | 471 |
| 21 | 1.10 ms | on_target | 266.00 us | 509.00 us | 328.00 us | 1.90 ms | 834.00 us | 841.00 us | 672.00 us | 3923 | 9 | 9 | 20225 | 8 | 92.24% | 76.52% | 1 | 0 | 18320 | 4481 | 13335 | 504 | 17511 | 14438 | 14438 | 0 | 0 | 599 | 558 |
| 47 | 990.00 us | on_target | 261.00 us | 455.00 us | 274.00 us | 2.01 ms | 839.00 us | 895.00 us | 726.00 us | 4780 | 8 | 8 | 20622 | 6 | 88.32% | 75.91% | 2 | 1 | 19770 | 5274 | 14038 | 458 | 18978 | 15042 | 15042 | 0 | 0 | 546 | 494 |
| 122 | 893.00 us | on_target | 261.00 us | 467.00 us | 165.00 us | 2.11 ms | 839.00 us | 883.00 us | 835.00 us | 5562 | 6 | 6 | 15110 | 2 | 29.66% | 34.54% | 4 | 1 | 19895 | 6059 | 13343 | 493 | 19077 | 14381 | 14381 | 0 | 0 | 545 | 497 |
| 199 | 1.12 ms | on_target | 261.00 us | 377.00 us | 486.00 us | 1.88 ms | 839.00 us | 973.00 us | 514.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.04% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 101 | 699.00 us | on_target | 260.00 us | 321.00 us | 117.00 us | 2.30 ms | 840.00 us | 1.03 ms | 883.00 us | 2858 | 4 | 4 | 11372 | 1 | 25.33% | 32.47% | 3 | 1 | 13334 | 3243 | 9727 | 364 | 12490 | 10511 | 10511 | 0 | 0 | 420 | 385 |
| 1 | 916.00 us | on_target | 259.00 us | 409.00 us | 247.00 us | 2.08 ms | 841.00 us | 941.00 us | 753.00 us | 3159 | 8 | 8 | 17073 | 5 | 72.22% | 67.20% | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |
| 58 | 856.00 us | on_target | 259.00 us | 422.00 us | 173.00 us | 2.14 ms | 841.00 us | 928.00 us | 827.00 us | 4394 | 6 | 6 | 11564 | 4 | 71.28% | 67.05% | 2 | 1 | 17710 | 4902 | 12327 | 481 | 16913 | 13370 | 13370 | 0 | 0 | 562 | 508 |
| 198 | 926.00 us | on_target | 259.00 us | 374.00 us | 292.00 us | 2.07 ms | 841.00 us | 976.00 us | 708.00 us | 3541 | 7 | 7 | 24811 | 5 | 58.78% | 64.38% | 2 | 2 | 16095 | 4085 | 11481 | 529 | 15259 | 12639 | 12639 | 0 | 0 | 629 | 544 |
| 5 | 1.13 ms | on_target | 258.00 us | 440.00 us | 432.00 us | 1.87 ms | 842.00 us | 910.00 us | 568.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 55.78% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 44 | 958.00 us | on_target | 258.00 us | 431.00 us | 268.00 us | 2.04 ms | 842.00 us | 919.00 us | 732.00 us | 4328 | 7 | 7 | 18036 | 7 | 100.00% | 85.07% | 0 | 0 | 18720 | 4818 | 13443 | 459 | 17903 | 14431 | 14431 | 0 | 0 | 529 | 490 |
| 55 | 985.00 us | on_target | 258.00 us | 470.00 us | 256.00 us | 2.02 ms | 842.00 us | 880.00 us | 744.00 us | 5482 | 9 | 9 | 18187 | 7 | 83.48% | 73.04% | 2 | 1 | 19908 | 6051 | 13352 | 505 | 19083 | 14469 | 14469 | 0 | 0 | 612 | 569 |
| 4 | 878.00 us | on_target | 257.00 us | 383.00 us | 238.00 us | 2.12 ms | 843.00 us | 967.00 us | 762.00 us | 2664 | 8 | 8 | 15958 | 6 | 88.60% | 76.89% | 2 | 0 | 17673 | 3174 | 14009 | 490 | 16826 | 15081 | 15081 | 0 | 0 | 582 | 510 |
| 52 | 871.00 us | on_target | 257.00 us | 463.00 us | 150.00 us | 2.13 ms | 843.00 us | 887.00 us | 850.00 us | 5111 | 6 | 6 | 10659 | 3 | 57.51% | 56.00% | 3 | 0 | 19970 | 5638 | 13860 | 472 | 19176 | 14902 | 14902 | 0 | 0 | 570 | 527 |
| 102 | 681.00 us | on_target | 257.00 us | 337.00 us | 86.00 us | 2.32 ms | 843.00 us | 1.01 ms | 914.00 us | 3167 | 3 | 3 | 8758 | 1 | 29.02% | 36.04% | 2 | 2 | 14286 | 3561 | 10354 | 371 | 13454 | 11150 | 11150 | 0 | 0 | 425 | 394 |
| 103 | 856.00 us | on_target | 257.00 us | 344.00 us | 254.00 us | 2.14 ms | 843.00 us | 1.01 ms | 746.00 us | 3525 | 8 | 8 | 21622 | 5 | 57.77% | 59.05% | 3 | 2 | 14604 | 3918 | 10300 | 386 | 13771 | 11119 | 11119 | 0 | 0 | 433 | 393 |
| 197 | 963.00 us | on_target | 257.00 us | 385.00 us | 319.00 us | 2.04 ms | 843.00 us | 965.00 us | 681.00 us | 3736 | 9 | 9 | 27510 | 7 | 62.81% | 65.20% | 2 | 1 | 16301 | 4261 | 11526 | 514 | 15470 | 12653 | 12653 | 0 | 0 | 613 | 525 |
| 3 | 1.32 ms | on_target | 256.00 us | 395.00 us | 666.00 us | 1.68 ms | 844.00 us | 955.00 us | 334.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.53% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 34 | 1.06 ms | on_target | 256.00 us | 487.00 us | 318.00 us | 1.94 ms | 844.00 us | 863.00 us | 682.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.83% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.36 ms | on_target | 254.00 us | 627.00 us | 481.00 us | 1.64 ms | 846.00 us | 723.00 us | 519.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.08% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 971.00 us | on_target | 254.00 us | 549.00 us | 166.00 us | 2.03 ms | 846.00 us | 801.00 us | 834.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.65% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 37 | 1.04 ms | on_target | 255.00 us | 528.00 us | 258.00 us | 1.96 ms | 845.00 us | 822.00 us | 742.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 73.25% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 28 | 1.05 ms | on_target | 246.00 us | 512.00 us | 292.00 us | 1.95 ms | 854.00 us | 838.00 us | 708.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.02% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 40 | 999.00 us | on_target | 254.00 us | 512.00 us | 232.00 us | 2.00 ms | 846.00 us | 838.00 us | 768.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.10% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 21 | 1.10 ms | on_target | 266.00 us | 509.00 us | 328.00 us | 1.90 ms | 834.00 us | 841.00 us | 672.00 us | 3923 | 9 | 9 | 20225 | 8 | 92.24% | 76.52% | 1 | 0 | 18320 | 4481 | 13335 | 504 | 17511 | 14438 | 14438 | 0 | 0 | 599 | 558 |
| 0 | 1.47 ms | on_target | 626.00 us | 508.00 us | 335.00 us | 1.53 ms | 474.00 us | 842.00 us | 665.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 67.46% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 31 | 959.00 us | on_target | 250.00 us | 502.00 us | 206.00 us | 2.04 ms | 850.00 us | 848.00 us | 794.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.69% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 35 | 1.01 ms | on_target | 252.00 us | 501.00 us | 257.00 us | 1.99 ms | 848.00 us | 849.00 us | 743.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.70% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 29 | 927.00 us | on_target | 242.00 us | 500.00 us | 184.00 us | 2.07 ms | 858.00 us | 850.00 us | 816.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.17% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 36 | 1.06 ms | on_target | 253.00 us | 499.00 us | 308.00 us | 1.94 ms | 847.00 us | 851.00 us | 692.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.24% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 30 | 1.01 ms | on_target | 243.00 us | 496.00 us | 275.00 us | 1.99 ms | 857.00 us | 854.00 us | 725.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.00% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 32 | 868.00 us | on_target | 243.00 us | 496.00 us | 128.00 us | 2.13 ms | 857.00 us | 854.00 us | 872.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.37% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 33 | 964.00 us | on_target | 253.00 us | 492.00 us | 218.00 us | 2.04 ms | 847.00 us | 858.00 us | 782.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.05% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 27 | 1.13 ms | on_target | 241.00 us | 490.00 us | 400.00 us | 1.87 ms | 859.00 us | 860.00 us | 600.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.00% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 34 | 1.06 ms | on_target | 256.00 us | 487.00 us | 318.00 us | 1.94 ms | 844.00 us | 863.00 us | 682.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.83% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 50 | 936.00 us | on_target | 252.00 us | 476.00 us | 207.00 us | 2.06 ms | 848.00 us | 874.00 us | 793.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.01% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 53 | 978.00 us | on_target | 252.00 us | 476.00 us | 249.00 us | 2.02 ms | 848.00 us | 874.00 us | 751.00 us | 5421 | 8 | 8 | 16169 | 7 | 90.36% | 77.51% | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 49 | 1.15 ms | on_target | 254.00 us | 475.00 us | 423.00 us | 1.85 ms | 846.00 us | 875.00 us | 577.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.66% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 41 | 862.00 us | on_target | 254.00 us | 474.00 us | 133.00 us | 2.14 ms | 846.00 us | 876.00 us | 867.00 us | 5428 | 5 | 5 | 8385 | 5 | 100.00% | 82.70% | 0 | 0 | 20105 | 5976 | 13624 | 505 | 19281 | 14713 | 14713 | 0 | 0 | 584 | 548 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.32 ms | on_target | 256.00 us | 395.00 us | 666.00 us | 1.68 ms | 844.00 us | 955.00 us | 334.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.53% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 199 | 1.12 ms | on_target | 261.00 us | 377.00 us | 486.00 us | 1.88 ms | 839.00 us | 973.00 us | 514.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.04% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 161 | 1.13 ms | on_target | 245.00 us | 405.00 us | 484.00 us | 1.87 ms | 855.00 us | 945.00 us | 516.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.25% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 1.36 ms | on_target | 254.00 us | 627.00 us | 481.00 us | 1.64 ms | 846.00 us | 723.00 us | 519.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.08% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 1.12 ms | on_target | 247.00 us | 428.00 us | 450.00 us | 1.88 ms | 853.00 us | 922.00 us | 550.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.22% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 1.15 ms | on_target | 245.00 us | 456.00 us | 446.00 us | 1.85 ms | 855.00 us | 894.00 us | 554.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 67.93% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 1.05 ms | on_target | 245.00 us | 363.00 us | 438.00 us | 1.95 ms | 855.00 us | 987.00 us | 562.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 62.78% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 5 | 1.13 ms | on_target | 258.00 us | 440.00 us | 432.00 us | 1.87 ms | 842.00 us | 910.00 us | 568.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 55.78% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 117 | 1.09 ms | on_target | 245.00 us | 418.00 us | 429.00 us | 1.91 ms | 855.00 us | 932.00 us | 571.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 70.86% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 1.15 ms | on_target | 254.00 us | 475.00 us | 423.00 us | 1.85 ms | 846.00 us | 875.00 us | 577.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.66% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 1.06 ms | on_target | 244.00 us | 413.00 us | 407.00 us | 1.94 ms | 856.00 us | 937.00 us | 593.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.69% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 1.13 ms | on_target | 241.00 us | 490.00 us | 400.00 us | 1.87 ms | 859.00 us | 860.00 us | 600.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.00% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 989.00 us | on_target | 246.00 us | 350.00 us | 392.00 us | 2.01 ms | 854.00 us | 1.00 ms | 608.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 72.95% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 1.05 ms | on_target | 247.00 us | 423.00 us | 385.00 us | 1.95 ms | 853.00 us | 927.00 us | 615.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 65.71% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 169 | 1.09 ms | on_target | 244.00 us | 468.00 us | 381.00 us | 1.91 ms | 856.00 us | 882.00 us | 619.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.06% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 124 | 1.10 ms | on_target | 245.00 us | 474.00 us | 376.00 us | 1.90 ms | 855.00 us | 876.00 us | 624.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.35% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 116 | 1.05 ms | on_target | 245.00 us | 430.00 us | 370.00 us | 1.95 ms | 855.00 us | 920.00 us | 630.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.45% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 163 | 1.00 ms | on_target | 251.00 us | 381.00 us | 370.00 us | 2.00 ms | 849.00 us | 969.00 us | 630.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 78.37% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 157 | 1.01 ms | on_target | 245.00 us | 393.00 us | 369.00 us | 1.99 ms | 855.00 us | 957.00 us | 631.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 55.82% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 130 | 986.00 us | on_target | 245.00 us | 373.00 us | 366.00 us | 2.01 ms | 855.00 us | 977.00 us | 634.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 60.65% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.15 ms | on_target | 245.00 us | 456.00 us | 446.00 us | 1.85 ms | 855.00 us | 894.00 us | 554.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 67.93% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.32 ms | on_target | 256.00 us | 395.00 us | 666.00 us | 1.68 ms | 844.00 us | 955.00 us | 334.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.53% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.09 ms | on_target | 245.00 us | 418.00 us | 429.00 us | 1.91 ms | 855.00 us | 932.00 us | 571.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 70.86% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.10 ms | on_target | 245.00 us | 474.00 us | 376.00 us | 1.90 ms | 855.00 us | 876.00 us | 624.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.35% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 986.00 us | on_target | 245.00 us | 373.00 us | 366.00 us | 2.01 ms | 855.00 us | 977.00 us | 634.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 60.65% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 984.00 us | on_target | 247.00 us | 401.00 us | 335.00 us | 2.02 ms | 853.00 us | 949.00 us | 665.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 54.92% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.05 ms | on_target | 245.00 us | 430.00 us | 370.00 us | 1.95 ms | 855.00 us | 920.00 us | 630.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.45% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.13 ms | on_target | 245.00 us | 405.00 us | 484.00 us | 1.87 ms | 855.00 us | 945.00 us | 516.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.25% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 916.00 us | on_target | 244.00 us | 360.00 us | 311.00 us | 2.08 ms | 856.00 us | 990.00 us | 689.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 59.48% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.12 ms | on_target | 261.00 us | 377.00 us | 486.00 us | 1.88 ms | 839.00 us | 973.00 us | 514.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.04% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.06 ms | on_target | 244.00 us | 413.00 us | 407.00 us | 1.94 ms | 856.00 us | 937.00 us | 593.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.69% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.05 ms | on_target | 245.00 us | 363.00 us | 438.00 us | 1.95 ms | 855.00 us | 987.00 us | 562.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 62.78% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.01 ms | on_target | 245.00 us | 393.00 us | 369.00 us | 1.99 ms | 855.00 us | 957.00 us | 631.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 55.82% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.12 ms | on_target | 247.00 us | 428.00 us | 450.00 us | 1.88 ms | 853.00 us | 922.00 us | 550.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.22% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.15 ms | on_target | 254.00 us | 475.00 us | 423.00 us | 1.85 ms | 846.00 us | 875.00 us | 577.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.66% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.36 ms | on_target | 254.00 us | 627.00 us | 481.00 us | 1.64 ms | 846.00 us | 723.00 us | 519.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.08% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 939.00 us | on_target | 241.00 us | 360.00 us | 337.00 us | 2.06 ms | 859.00 us | 990.00 us | 663.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 81.30% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 989.00 us | on_target | 246.00 us | 350.00 us | 392.00 us | 2.01 ms | 854.00 us | 1.00 ms | 608.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 72.95% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 897.00 us | on_target | 245.00 us | 357.00 us | 293.00 us | 2.10 ms | 855.00 us | 993.00 us | 707.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 49.82% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.09 ms | on_target | 244.00 us | 468.00 us | 381.00 us | 1.91 ms | 856.00 us | 882.00 us | 619.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.06% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.36 ms | on_target | 254.00 us | 627.00 us | 481.00 us | 1.64 ms | 846.00 us | 723.00 us | 519.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.08% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 971.00 us | on_target | 254.00 us | 549.00 us | 166.00 us | 2.03 ms | 846.00 us | 801.00 us | 834.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.65% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.05 ms | on_target | 246.00 us | 512.00 us | 292.00 us | 1.95 ms | 854.00 us | 838.00 us | 708.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.02% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 927.00 us | on_target | 242.00 us | 500.00 us | 184.00 us | 2.07 ms | 858.00 us | 850.00 us | 816.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.17% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.04 ms | on_target | 255.00 us | 528.00 us | 258.00 us | 1.96 ms | 845.00 us | 822.00 us | 742.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 73.25% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 959.00 us | on_target | 250.00 us | 502.00 us | 206.00 us | 2.04 ms | 850.00 us | 848.00 us | 794.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.69% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.09 ms | on_target | 244.00 us | 468.00 us | 381.00 us | 1.91 ms | 856.00 us | 882.00 us | 619.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.06% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.01 ms | on_target | 243.00 us | 496.00 us | 275.00 us | 1.99 ms | 857.00 us | 854.00 us | 725.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.00% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 999.00 us | on_target | 254.00 us | 512.00 us | 232.00 us | 2.00 ms | 846.00 us | 838.00 us | 768.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.10% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.10 ms | on_target | 245.00 us | 474.00 us | 376.00 us | 1.90 ms | 855.00 us | 876.00 us | 624.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.35% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.05 ms | on_target | 248.00 us | 464.00 us | 333.00 us | 1.95 ms | 852.00 us | 886.00 us | 667.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 62.16% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 868.00 us | on_target | 243.00 us | 496.00 us | 128.00 us | 2.13 ms | 857.00 us | 854.00 us | 872.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.37% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 946.00 us | on_target | 244.00 us | 468.00 us | 233.00 us | 2.05 ms | 856.00 us | 882.00 us | 767.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.65% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 949.00 us | on_target | 246.00 us | 459.00 us | 243.00 us | 2.05 ms | 854.00 us | 891.00 us | 757.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 53.49% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.13 ms | on_target | 241.00 us | 490.00 us | 400.00 us | 1.87 ms | 859.00 us | 860.00 us | 600.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.00% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.06 ms | on_target | 253.00 us | 499.00 us | 308.00 us | 1.94 ms | 847.00 us | 851.00 us | 692.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.24% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.02 ms | on_target | 251.00 us | 444.00 us | 326.00 us | 1.98 ms | 849.00 us | 906.00 us | 674.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 66.25% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 944.00 us | on_target | 245.00 us | 466.00 us | 233.00 us | 2.06 ms | 855.00 us | 884.00 us | 767.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 81.54% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 1.01 ms | on_target | 252.00 us | 501.00 us | 257.00 us | 1.99 ms | 848.00 us | 849.00 us | 743.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.70% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 964.00 us | on_target | 253.00 us | 492.00 us | 218.00 us | 2.04 ms | 847.00 us | 858.00 us | 782.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.05% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.36 ms | on_target | 254.00 us | 627.00 us | 481.00 us | 1.64 ms | 846.00 us | 723.00 us | 519.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.08% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 971.00 us | on_target | 254.00 us | 549.00 us | 166.00 us | 2.03 ms | 846.00 us | 801.00 us | 834.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.65% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.05 ms | on_target | 246.00 us | 512.00 us | 292.00 us | 1.95 ms | 854.00 us | 838.00 us | 708.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.02% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.04 ms | on_target | 255.00 us | 528.00 us | 258.00 us | 1.96 ms | 845.00 us | 822.00 us | 742.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 73.25% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 927.00 us | on_target | 242.00 us | 500.00 us | 184.00 us | 2.07 ms | 858.00 us | 850.00 us | 816.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.17% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 959.00 us | on_target | 250.00 us | 502.00 us | 206.00 us | 2.04 ms | 850.00 us | 848.00 us | 794.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.69% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.01 ms | on_target | 243.00 us | 496.00 us | 275.00 us | 1.99 ms | 857.00 us | 854.00 us | 725.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.00% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.13 ms | on_target | 241.00 us | 490.00 us | 400.00 us | 1.87 ms | 859.00 us | 860.00 us | 600.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.00% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 1.01 ms | on_target | 252.00 us | 501.00 us | 257.00 us | 1.99 ms | 848.00 us | 849.00 us | 743.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.70% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 868.00 us | on_target | 243.00 us | 496.00 us | 128.00 us | 2.13 ms | 857.00 us | 854.00 us | 872.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.37% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.06 ms | on_target | 253.00 us | 499.00 us | 308.00 us | 1.94 ms | 847.00 us | 851.00 us | 692.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.24% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.06 ms | on_target | 256.00 us | 487.00 us | 318.00 us | 1.94 ms | 844.00 us | 863.00 us | 682.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.83% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 964.00 us | on_target | 253.00 us | 492.00 us | 218.00 us | 2.04 ms | 847.00 us | 858.00 us | 782.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.05% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 999.00 us | on_target | 254.00 us | 512.00 us | 232.00 us | 2.00 ms | 846.00 us | 838.00 us | 768.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.10% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.10 ms | on_target | 245.00 us | 474.00 us | 376.00 us | 1.90 ms | 855.00 us | 876.00 us | 624.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.35% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.09 ms | on_target | 244.00 us | 468.00 us | 381.00 us | 1.91 ms | 856.00 us | 882.00 us | 619.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.06% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 946.00 us | on_target | 244.00 us | 468.00 us | 233.00 us | 2.05 ms | 856.00 us | 882.00 us | 767.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.65% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 936.00 us | on_target | 252.00 us | 476.00 us | 207.00 us | 2.06 ms | 848.00 us | 874.00 us | 793.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.01% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 944.00 us | on_target | 245.00 us | 466.00 us | 233.00 us | 2.06 ms | 855.00 us | 884.00 us | 767.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 81.54% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 957.00 us | on_target | 255.00 us | 462.00 us | 239.00 us | 2.04 ms | 845.00 us | 888.00 us | 761.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 67.36% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

