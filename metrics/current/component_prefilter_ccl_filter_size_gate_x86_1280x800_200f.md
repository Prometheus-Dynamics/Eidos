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
| estimated_total | 917.20 us | 909.68 us | 1.12 ms | 1.43 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 258.83 us | 257.33 us | 267.59 us | 622.20 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 403.57 us | 393.18 us | 497.47 us | 610.46 us |
| run_length_ccl_scan | 386.08 us | 376.38 us | 472.24 us | 582.76 us |
| run_length_ccl_finalize | 17.16 us | 16.83 us | 23.19 us | 27.83 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 17.16 us | 16.83 us | 23.19 us | 27.83 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 254.80 us | 246.61 us | 431.18 us | 717.75 us |
| roi_decode | 3.64 us | 3.33 us | 6.89 us | 13.71 us |
| roi_prefilter_candidate_decode_total | 258.56 us | 250.87 us | 438.01 us | 721.76 us |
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
| diagnostic max without single slowest frame | 1.43 ms |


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
| total | 3 | 1.43 ms | 257.00 us | 457.00 us | 717.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 82.42% | 2748 |
| ccl | 38 | 1.35 ms | 254.00 us | 610.00 us | 485.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 81.23% | 7905 |
| roi | 3 | 1.43 ms | 257.00 us | 457.00 us | 717.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 82.42% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.43 ms | 457.00 us | 717.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.35 ms | 610.00 us | 485.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.43 ms | 457.00 us | 717.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.43 ms | 257.00 us | 457.00 us | 717.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 82.42% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 199 | 1.12 ms | 259.00 us | 371.00 us | 494.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 73.07% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 161 | 1.17 ms | 267.00 us | 412.00 us | 492.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 40.04% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 13 | 1.13 ms | 259.00 us | 384.00 us | 491.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 62.72% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 121 | 1.16 ms | 254.00 us | 446.00 us | 460.00 us | 12 | 62970 | 8 | 57681 | 7210 | 38640 | 6 | 88.21% | 67.82% | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 20 | 1.12 ms | 255.00 us | 419.00 us | 450.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 70.88% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 160 | 1.11 ms | 258.00 us | 422.00 us | 431.00 us | 9 | 36760 | 8 | 35434 | 4429 | 19440 | 3 | 14.62% | 17.86% | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 117 | 1.10 ms | 250.00 us | 416.00 us | 430.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 72.79% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 77 | 1.01 ms | 259.00 us | 352.00 us | 400.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 76.75% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |
| 150 | 997.00 us | 251.00 us | 351.00 us | 394.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 73.09% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 130 | 1.02 ms | 263.00 us | 379.00 us | 381.00 us | 9 | 43921 | 9 | 43921 | 4880 | 26565 | 6 | 81.18% | 62.46% | 3 | 3807 | 15991 | 27.62% | 68.76% | 3.61% |
| 151 | 924.00 us | 250.00 us | 336.00 us | 337.00 us | 12 | 26367 | 12 | 26367 | 2197 | 3905 | 8 | 55.85% | 55.48% | 4 | 3166 | 14787 | 24.94% | 71.56% | 3.48% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 717.00 us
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
- roi_time: 717.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 173.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 24.12% | 25.59% |
| 2 | 160.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 22.31% | 31.60% |
| 3 | 45.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.27% | 7.12% |
| 4 | 40.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.57% | 5.21% |
| 5 | 35.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 4.88% | 5.47% |
| 6 | 25.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.48% | 4.01% |
| 7 | 24.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.34% | 4.05% |
| 8 | 24.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.34% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 28.17 ms | 82.05% | 367 | 6.16 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 34.33 ms | 25.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.92 ms | 64.02% | 72 | 2.20 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 6.12 ms | 45.00 us | 8 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 896.00 us | 70.60% | 2 | 373.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.27 ms | 158.00 us | 5 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 186.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.56% | 0.56% |
| 2 | 173.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.52% | 1.08% |
| 3 | 164.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.49% | 1.58% |
| 4 | 160.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.48% | 2.07% |
| 5 | 156.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.47% | 2.54% |
| 6 | 143.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.43% | 2.97% |
| 7 | 135.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.38% |
| 8 | 115.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.34% | 3.73% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.43 ms | 717.00 us | 591.00 us | 82.42% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 1.35 ms | 485.00 us | 394.00 us | 81.23% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 49 | 1.17 ms | 448.00 us | 364.00 us | 81.25% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 4 | 199 | 1.12 ms | 494.00 us | 361.00 us | 73.07% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 5 | 27 | 1.20 ms | 434.00 us | 340.00 us | 78.34% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 6 | 20 | 1.12 ms | 450.00 us | 319.00 us | 70.88% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 7 | 117 | 1.10 ms | 430.00 us | 313.00 us | 72.79% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 8 | 121 | 1.16 ms | 460.00 us | 312.00 us | 67.82% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 70 | 1.03 ms | 384.00 us | 310.00 us | 80.72% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |
| 10 | 13 | 1.13 ms | 491.00 us | 308.00 us | 62.72% | 27412 | 77.38% | 7 | 9 | 35425 | 2 |
| 11 | 77 | 1.01 ms | 400.00 us | 307.00 us | 76.75% | 22554 | 82.73% | 10 | 12 | 27260 | 2 |
| 12 | 116 | 1.05 ms | 381.00 us | 307.00 us | 80.57% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 591.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 394.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 49 | 364.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 4 | 199 | 361.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 5 | 27 | 340.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 6 | 20 | 319.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 7 | 117 | 313.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 8 | 121 | 312.00 us | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.74 ms | 83.00 us | 32.00 us | 196.00 us |
| 4-7 | 125 | 672 | 1751330 | 20.95 ms | 167.00 us | 31.00 us | 313.00 us |
| 8-11 | 29 | 259 | 639834 | 7.94 ms | 273.00 us | 30.00 us | 591.00 us |
| 12+ | 1 | 12 | 26041 | 340.00 us | 340.00 us | 28.00 us | 340.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 13.88 us | 12.00 us | 24.00 us | 82.00 us | 14.69 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 13.77 us | 12.00 us | 24.00 us | 81.00 us | 14.57 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.57 us | 12.00 us | 22.00 us | 92.00 us | 14.36 ms |
| quad_filter | 1.80 us | 2.00 us | 3.00 us | 12.00 us | 1.91 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.3012 |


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
| 3 | 1.43 ms | on_target | 257.00 us | 457.00 us | 717.00 us | 1.57 ms | 843.00 us | 893.00 us | 283.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.42% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 0 | 1.43 ms | on_target | 622.00 us | 462.00 us | 342.00 us | 1.57 ms | 478.00 us | 888.00 us | 658.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 65.20% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 38 | 1.35 ms | on_target | 254.00 us | 610.00 us | 485.00 us | 1.65 ms | 846.00 us | 740.00 us | 515.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.23% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 27 | 1.20 ms | on_target | 259.00 us | 506.00 us | 434.00 us | 1.80 ms | 841.00 us | 844.00 us | 566.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.34% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 161 | 1.17 ms | on_target | 267.00 us | 412.00 us | 492.00 us | 1.83 ms | 833.00 us | 938.00 us | 508.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 40.04% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 49 | 1.17 ms | on_target | 257.00 us | 464.00 us | 448.00 us | 1.83 ms | 843.00 us | 886.00 us | 552.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 81.25% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 121 | 1.16 ms | on_target | 254.00 us | 446.00 us | 460.00 us | 1.84 ms | 846.00 us | 904.00 us | 540.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 67.82% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 1.13 ms | on_target | 259.00 us | 384.00 us | 491.00 us | 1.87 ms | 841.00 us | 966.00 us | 509.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 62.72% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 20 | 1.12 ms | on_target | 255.00 us | 419.00 us | 450.00 us | 1.88 ms | 845.00 us | 931.00 us | 550.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.88% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 199 | 1.12 ms | on_target | 259.00 us | 371.00 us | 494.00 us | 1.88 ms | 841.00 us | 979.00 us | 506.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.07% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 124 | 1.12 ms | on_target | 253.00 us | 467.00 us | 402.00 us | 1.88 ms | 847.00 us | 883.00 us | 598.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.15% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.12 ms | on_target | 259.00 us | 475.00 us | 384.00 us | 1.88 ms | 841.00 us | 875.00 us | 616.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.90% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 160 | 1.11 ms | on_target | 258.00 us | 422.00 us | 431.00 us | 1.89 ms | 842.00 us | 928.00 us | 569.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.86% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 117 | 1.10 ms | on_target | 250.00 us | 416.00 us | 430.00 us | 1.90 ms | 850.00 us | 934.00 us | 570.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.79% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 153 | 1.09 ms | on_target | 260.00 us | 438.00 us | 390.00 us | 1.91 ms | 840.00 us | 912.00 us | 610.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 65.64% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 34 | 1.08 ms | on_target | 277.00 us | 488.00 us | 319.00 us | 1.92 ms | 823.00 us | 862.00 us | 681.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.63% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 168 | 1.07 ms | on_target | 254.00 us | 474.00 us | 346.00 us | 1.93 ms | 846.00 us | 876.00 us | 654.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 63.58% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 37 | 1.07 ms | on_target | 267.00 us | 517.00 us | 283.00 us | 1.93 ms | 833.00 us | 833.00 us | 717.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.03% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 45 | 1.07 ms | on_target | 250.00 us | 449.00 us | 369.00 us | 1.93 ms | 850.00 us | 901.00 us | 631.00 us | 4728 | 11 | 11 | 24303 | 8 | 84.24% | 74.79% | 3 | 1 | 19890 | 5250 | 14131 | 509 | 19074 | 15215 | 15215 | 0 | 0 | 575 | 522 |
| 28 | 1.07 ms | on_target | 251.00 us | 517.00 us | 299.00 us | 1.93 ms | 849.00 us | 833.00 us | 701.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.58% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.43 ms | on_target | 622.00 us | 462.00 us | 342.00 us | 1.57 ms | 478.00 us | 888.00 us | 658.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 65.20% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 12 | 1.03 ms | on_target | 279.00 us | 473.00 us | 277.00 us | 1.97 ms | 821.00 us | 877.00 us | 723.00 us | 2932 | 7 | 7 | 19821 | 5 | 62.36% | 62.81% | 2 | 1 | 17044 | 3429 | 13182 | 433 | 16206 | 14158 | 14158 | 0 | 0 | 543 | 497 |
| 76 | 842.00 us | on_target | 278.00 us | 344.00 us | 219.00 us | 2.16 ms | 822.00 us | 1.01 ms | 781.00 us | 3682 | 8 | 8 | 17426 | 6 | 74.09% | 68.03% | 2 | 2 | 14557 | 4146 | 9972 | 439 | 13754 | 10926 | 10926 | 0 | 0 | 515 | 464 |
| 34 | 1.08 ms | on_target | 277.00 us | 488.00 us | 319.00 us | 1.92 ms | 823.00 us | 862.00 us | 681.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.63% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 15 | 905.00 us | on_target | 271.00 us | 377.00 us | 256.00 us | 2.10 ms | 829.00 us | 973.00 us | 744.00 us | 3161 | 7 | 7 | 22012 | 5 | 59.04% | 58.20% | 2 | 0 | 16978 | 3638 | 12930 | 410 | 16158 | 13859 | 13859 | 0 | 0 | 519 | 477 |
| 47 | 1.02 ms | on_target | 270.00 us | 467.00 us | 284.00 us | 1.98 ms | 830.00 us | 883.00 us | 716.00 us | 4780 | 8 | 8 | 20622 | 6 | 88.32% | 74.64% | 2 | 1 | 19770 | 5274 | 14038 | 458 | 18978 | 15042 | 15042 | 0 | 0 | 546 | 494 |
| 51 | 991.00 us | on_target | 268.00 us | 460.00 us | 263.00 us | 2.01 ms | 832.00 us | 890.00 us | 737.00 us | 5086 | 8 | 8 | 18143 | 6 | 84.70% | 74.90% | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 133 | 806.00 us | on_target | 268.00 us | 333.00 us | 204.00 us | 2.19 ms | 832.00 us | 1.02 ms | 796.00 us | 2872 | 6 | 6 | 16734 | 4 | 59.42% | 62.25% | 2 | 2 | 13652 | 3371 | 9788 | 493 | 12862 | 10845 | 10845 | 0 | 0 | 564 | 499 |
| 23 | 872.00 us | on_target | 267.00 us | 391.00 us | 214.00 us | 2.13 ms | 833.00 us | 959.00 us | 786.00 us | 3466 | 8 | 8 | 14866 | 8 | 100.00% | 83.17% | 0 | 0 | 17400 | 4059 | 12826 | 515 | 16577 | 13980 | 13980 | 0 | 0 | 639 | 593 |
| 37 | 1.07 ms | on_target | 267.00 us | 517.00 us | 283.00 us | 1.93 ms | 833.00 us | 833.00 us | 717.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.03% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 75 | 834.00 us | on_target | 267.00 us | 368.00 us | 197.00 us | 2.17 ms | 833.00 us | 982.00 us | 803.00 us | 3722 | 6 | 6 | 13668 | 5 | 83.15% | 75.12% | 1 | 1 | 15065 | 4224 | 10374 | 467 | 14243 | 11393 | 11393 | 0 | 0 | 552 | 502 |
| 161 | 1.17 ms | on_target | 267.00 us | 412.00 us | 492.00 us | 1.83 ms | 833.00 us | 938.00 us | 508.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 40.04% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 71 | 918.00 us | on_target | 266.00 us | 381.00 us | 270.00 us | 2.08 ms | 834.00 us | 969.00 us | 730.00 us | 4170 | 8 | 8 | 18936 | 7 | 88.08% | 78.14% | 1 | 0 | 15944 | 4591 | 10960 | 393 | 15120 | 11809 | 11809 | 0 | 0 | 456 | 421 |
| 126 | 1.02 ms | on_target | 266.00 us | 409.00 us | 348.00 us | 1.98 ms | 834.00 us | 941.00 us | 652.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 55.17% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 138 | 895.00 us | on_target | 266.00 us | 425.00 us | 203.00 us | 2.10 ms | 834.00 us | 925.00 us | 797.00 us | 5040 | 5 | 5 | 16328 | 3 | 54.00% | 58.62% | 2 | 1 | 18109 | 5517 | 12121 | 471 | 17305 | 13124 | 13124 | 0 | 0 | 532 | 477 |
| 177 | 893.00 us | on_target | 266.00 us | 379.00 us | 247.00 us | 2.11 ms | 834.00 us | 971.00 us | 753.00 us | 3692 | 8 | 8 | 20333 | 4 | 45.58% | 51.01% | 4 | 1 | 16612 | 4234 | 11841 | 537 | 15792 | 13006 | 13006 | 0 | 0 | 628 | 542 |
| 26 | 863.00 us | on_target | 265.00 us | 437.00 us | 160.00 us | 2.14 ms | 835.00 us | 913.00 us | 840.00 us | 4563 | 5 | 5 | 11035 | 4 | 86.67% | 75.00% | 1 | 0 | 19289 | 5125 | 13663 | 501 | 18460 | 14776 | 14776 | 0 | 0 | 612 | 562 |
| 31 | 989.00 us | on_target | 265.00 us | 514.00 us | 210.00 us | 2.01 ms | 835.00 us | 836.00 us | 790.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.19% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 81 | 832.00 us | on_target | 265.00 us | 391.00 us | 175.00 us | 2.17 ms | 835.00 us | 959.00 us | 825.00 us | 4707 | 6 | 6 | 13233 | 4 | 62.95% | 63.42% | 2 | 2 | 16405 | 5176 | 10809 | 420 | 15591 | 11741 | 11741 | 0 | 0 | 512 | 469 |
| 181 | 811.00 us | on_target | 265.00 us | 401.00 us | 144.00 us | 2.19 ms | 835.00 us | 949.00 us | 856.00 us | 4253 | 5 | 5 | 13534 | 3 | 39.19% | 44.44% | 2 | 1 | 17880 | 4799 | 12527 | 554 | 17047 | 13712 | 13712 | 0 | 0 | 631 | 546 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.35 ms | on_target | 254.00 us | 610.00 us | 485.00 us | 1.65 ms | 846.00 us | 740.00 us | 515.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.23% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 947.00 us | on_target | 260.00 us | 523.00 us | 163.00 us | 2.05 ms | 840.00 us | 827.00 us | 837.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.80% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.07 ms | on_target | 251.00 us | 517.00 us | 299.00 us | 1.93 ms | 849.00 us | 833.00 us | 701.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.58% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.07 ms | on_target | 267.00 us | 517.00 us | 283.00 us | 1.93 ms | 833.00 us | 833.00 us | 717.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.03% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 989.00 us | on_target | 265.00 us | 514.00 us | 210.00 us | 2.01 ms | 835.00 us | 836.00 us | 790.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.19% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 963.00 us | on_target | 250.00 us | 512.00 us | 201.00 us | 2.04 ms | 850.00 us | 838.00 us | 799.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 79.60% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 27 | 1.20 ms | on_target | 259.00 us | 506.00 us | 434.00 us | 1.80 ms | 841.00 us | 844.00 us | 566.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.34% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 30 | 1.04 ms | on_target | 254.00 us | 504.00 us | 280.00 us | 1.96 ms | 846.00 us | 846.00 us | 720.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 85.00% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 33 | 987.00 us | on_target | 253.00 us | 500.00 us | 232.00 us | 2.01 ms | 847.00 us | 850.00 us | 768.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.51% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 35 | 1.01 ms | on_target | 250.00 us | 497.00 us | 262.00 us | 1.99 ms | 850.00 us | 853.00 us | 738.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.80% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 34 | 1.08 ms | on_target | 277.00 us | 488.00 us | 319.00 us | 1.92 ms | 823.00 us | 862.00 us | 681.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.63% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 40 | 964.00 us | on_target | 248.00 us | 486.00 us | 228.00 us | 2.04 ms | 852.00 us | 864.00 us | 772.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.42% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 32 | 861.00 us | on_target | 249.00 us | 480.00 us | 132.00 us | 2.14 ms | 851.00 us | 870.00 us | 868.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 81.81% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.04 ms | on_target | 251.00 us | 480.00 us | 305.00 us | 1.96 ms | 849.00 us | 870.00 us | 695.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.68% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 50 | 947.00 us | on_target | 261.00 us | 480.00 us | 205.00 us | 2.05 ms | 839.00 us | 870.00 us | 795.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.21% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 41 | 875.00 us | on_target | 252.00 us | 477.00 us | 144.00 us | 2.12 ms | 848.00 us | 873.00 us | 856.00 us | 5428 | 5 | 5 | 8385 | 5 | 100.00% | 84.72% | 0 | 0 | 20105 | 5976 | 13624 | 505 | 19281 | 14713 | 14713 | 0 | 0 | 584 | 548 |
| 53 | 984.00 us | on_target | 251.00 us | 475.00 us | 257.00 us | 2.02 ms | 849.00 us | 875.00 us | 743.00 us | 5421 | 8 | 8 | 16169 | 7 | 90.36% | 78.98% | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 169 | 1.12 ms | on_target | 259.00 us | 475.00 us | 384.00 us | 1.88 ms | 841.00 us | 875.00 us | 616.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.90% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 168 | 1.07 ms | on_target | 254.00 us | 474.00 us | 346.00 us | 1.93 ms | 846.00 us | 876.00 us | 654.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 63.58% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 12 | 1.03 ms | on_target | 279.00 us | 473.00 us | 277.00 us | 1.97 ms | 821.00 us | 877.00 us | 723.00 us | 2932 | 7 | 7 | 19821 | 5 | 62.36% | 62.81% | 2 | 1 | 17044 | 3429 | 13182 | 433 | 16206 | 14158 | 14158 | 0 | 0 | 543 | 497 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.43 ms | on_target | 257.00 us | 457.00 us | 717.00 us | 1.57 ms | 843.00 us | 893.00 us | 283.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.42% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 199 | 1.12 ms | on_target | 259.00 us | 371.00 us | 494.00 us | 1.88 ms | 841.00 us | 979.00 us | 506.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.07% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 161 | 1.17 ms | on_target | 267.00 us | 412.00 us | 492.00 us | 1.83 ms | 833.00 us | 938.00 us | 508.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 40.04% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 13 | 1.13 ms | on_target | 259.00 us | 384.00 us | 491.00 us | 1.87 ms | 841.00 us | 966.00 us | 509.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 62.72% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 38 | 1.35 ms | on_target | 254.00 us | 610.00 us | 485.00 us | 1.65 ms | 846.00 us | 740.00 us | 515.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.23% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 1.16 ms | on_target | 254.00 us | 446.00 us | 460.00 us | 1.84 ms | 846.00 us | 904.00 us | 540.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 67.82% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 1.12 ms | on_target | 255.00 us | 419.00 us | 450.00 us | 1.88 ms | 845.00 us | 931.00 us | 550.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.88% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.17 ms | on_target | 257.00 us | 464.00 us | 448.00 us | 1.83 ms | 843.00 us | 886.00 us | 552.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 81.25% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 1.20 ms | on_target | 259.00 us | 506.00 us | 434.00 us | 1.80 ms | 841.00 us | 844.00 us | 566.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.34% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 160 | 1.11 ms | on_target | 258.00 us | 422.00 us | 431.00 us | 1.89 ms | 842.00 us | 928.00 us | 569.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.86% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 117 | 1.10 ms | on_target | 250.00 us | 416.00 us | 430.00 us | 1.90 ms | 850.00 us | 934.00 us | 570.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.79% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.12 ms | on_target | 253.00 us | 467.00 us | 402.00 us | 1.88 ms | 847.00 us | 883.00 us | 598.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.15% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 77 | 1.01 ms | on_target | 259.00 us | 352.00 us | 400.00 us | 1.99 ms | 841.00 us | 998.00 us | 600.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 76.75% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 150 | 997.00 us | on_target | 251.00 us | 351.00 us | 394.00 us | 2.00 ms | 849.00 us | 999.00 us | 606.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.09% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 1.09 ms | on_target | 260.00 us | 438.00 us | 390.00 us | 1.91 ms | 840.00 us | 912.00 us | 610.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 65.64% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 70 | 1.03 ms | on_target | 249.00 us | 392.00 us | 384.00 us | 1.97 ms | 851.00 us | 958.00 us | 616.00 us | 4667 | 10 | 10 | 25338 | 9 | 91.28% | 80.72% | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 169 | 1.12 ms | on_target | 259.00 us | 475.00 us | 384.00 us | 1.88 ms | 841.00 us | 875.00 us | 616.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.90% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 116 | 1.05 ms | on_target | 252.00 us | 420.00 us | 381.00 us | 1.95 ms | 848.00 us | 930.00 us | 619.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 80.57% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 130 | 1.02 ms | on_target | 263.00 us | 379.00 us | 381.00 us | 1.98 ms | 837.00 us | 971.00 us | 619.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.46% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 164 | 1.02 ms | on_target | 258.00 us | 383.00 us | 381.00 us | 1.98 ms | 842.00 us | 967.00 us | 619.00 us | 4197 | 11 | 11 | 28866 | 9 | 81.06% | 72.44% | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.16 ms | on_target | 254.00 us | 446.00 us | 460.00 us | 1.84 ms | 846.00 us | 904.00 us | 540.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 67.82% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.43 ms | on_target | 257.00 us | 457.00 us | 717.00 us | 1.57 ms | 843.00 us | 893.00 us | 283.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.42% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.10 ms | on_target | 250.00 us | 416.00 us | 430.00 us | 1.90 ms | 850.00 us | 934.00 us | 570.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.79% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.12 ms | on_target | 253.00 us | 467.00 us | 402.00 us | 1.88 ms | 847.00 us | 883.00 us | 598.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.15% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 1.02 ms | on_target | 263.00 us | 379.00 us | 381.00 us | 1.98 ms | 837.00 us | 971.00 us | 619.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.46% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 1.02 ms | on_target | 266.00 us | 409.00 us | 348.00 us | 1.98 ms | 834.00 us | 941.00 us | 652.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 55.17% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.05 ms | on_target | 252.00 us | 420.00 us | 381.00 us | 1.95 ms | 848.00 us | 930.00 us | 619.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 80.57% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.17 ms | on_target | 267.00 us | 412.00 us | 492.00 us | 1.83 ms | 833.00 us | 938.00 us | 508.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 40.04% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 955.00 us | on_target | 260.00 us | 362.00 us | 331.00 us | 2.04 ms | 840.00 us | 988.00 us | 669.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 59.21% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.12 ms | on_target | 259.00 us | 371.00 us | 494.00 us | 1.88 ms | 841.00 us | 979.00 us | 506.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.07% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.11 ms | on_target | 258.00 us | 422.00 us | 431.00 us | 1.89 ms | 842.00 us | 928.00 us | 569.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.86% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.13 ms | on_target | 259.00 us | 384.00 us | 491.00 us | 1.87 ms | 841.00 us | 966.00 us | 509.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 62.72% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.03 ms | on_target | 262.00 us | 386.00 us | 379.00 us | 1.97 ms | 838.00 us | 964.00 us | 621.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 55.40% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.12 ms | on_target | 255.00 us | 419.00 us | 450.00 us | 1.88 ms | 845.00 us | 931.00 us | 550.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.88% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.17 ms | on_target | 257.00 us | 464.00 us | 448.00 us | 1.83 ms | 843.00 us | 886.00 us | 552.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 81.25% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.35 ms | on_target | 254.00 us | 610.00 us | 485.00 us | 1.65 ms | 846.00 us | 740.00 us | 515.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.23% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 959.00 us | on_target | 258.00 us | 354.00 us | 347.00 us | 2.04 ms | 842.00 us | 996.00 us | 653.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 81.84% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 997.00 us | on_target | 251.00 us | 351.00 us | 394.00 us | 2.00 ms | 849.00 us | 999.00 us | 606.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.09% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 933.00 us | on_target | 254.00 us | 373.00 us | 306.00 us | 2.07 ms | 846.00 us | 977.00 us | 694.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 50.65% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.12 ms | on_target | 259.00 us | 475.00 us | 384.00 us | 1.88 ms | 841.00 us | 875.00 us | 616.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.90% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.35 ms | on_target | 254.00 us | 610.00 us | 485.00 us | 1.65 ms | 846.00 us | 740.00 us | 515.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.23% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 947.00 us | on_target | 260.00 us | 523.00 us | 163.00 us | 2.05 ms | 840.00 us | 827.00 us | 837.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.80% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.07 ms | on_target | 251.00 us | 517.00 us | 299.00 us | 1.93 ms | 849.00 us | 833.00 us | 701.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.58% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 963.00 us | on_target | 250.00 us | 512.00 us | 201.00 us | 2.04 ms | 850.00 us | 838.00 us | 799.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 79.60% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.07 ms | on_target | 267.00 us | 517.00 us | 283.00 us | 1.93 ms | 833.00 us | 833.00 us | 717.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.03% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 989.00 us | on_target | 265.00 us | 514.00 us | 210.00 us | 2.01 ms | 835.00 us | 836.00 us | 790.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.19% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.12 ms | on_target | 259.00 us | 475.00 us | 384.00 us | 1.88 ms | 841.00 us | 875.00 us | 616.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.90% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.04 ms | on_target | 254.00 us | 504.00 us | 280.00 us | 1.96 ms | 846.00 us | 846.00 us | 720.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 85.00% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 964.00 us | on_target | 248.00 us | 486.00 us | 228.00 us | 2.04 ms | 852.00 us | 864.00 us | 772.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.42% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.12 ms | on_target | 253.00 us | 467.00 us | 402.00 us | 1.88 ms | 847.00 us | 883.00 us | 598.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.15% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.07 ms | on_target | 254.00 us | 474.00 us | 346.00 us | 1.93 ms | 846.00 us | 876.00 us | 654.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 63.58% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 861.00 us | on_target | 249.00 us | 480.00 us | 132.00 us | 2.14 ms | 851.00 us | 870.00 us | 868.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 81.81% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 947.00 us | on_target | 250.00 us | 466.00 us | 229.00 us | 2.05 ms | 850.00 us | 884.00 us | 771.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.76% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 952.00 us | on_target | 251.00 us | 452.00 us | 248.00 us | 2.05 ms | 849.00 us | 898.00 us | 752.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 54.03% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.20 ms | on_target | 259.00 us | 506.00 us | 434.00 us | 1.80 ms | 841.00 us | 844.00 us | 566.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.34% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.04 ms | on_target | 251.00 us | 480.00 us | 305.00 us | 1.96 ms | 849.00 us | 870.00 us | 695.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.68% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.03 ms | on_target | 256.00 us | 440.00 us | 337.00 us | 1.97 ms | 844.00 us | 910.00 us | 663.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 66.17% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 952.00 us | on_target | 250.00 us | 464.00 us | 237.00 us | 2.05 ms | 850.00 us | 886.00 us | 763.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.27% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 1.01 ms | on_target | 250.00 us | 497.00 us | 262.00 us | 1.99 ms | 850.00 us | 853.00 us | 738.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.80% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 987.00 us | on_target | 253.00 us | 500.00 us | 232.00 us | 2.01 ms | 847.00 us | 850.00 us | 768.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.51% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.35 ms | on_target | 254.00 us | 610.00 us | 485.00 us | 1.65 ms | 846.00 us | 740.00 us | 515.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.23% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 947.00 us | on_target | 260.00 us | 523.00 us | 163.00 us | 2.05 ms | 840.00 us | 827.00 us | 837.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.80% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.07 ms | on_target | 251.00 us | 517.00 us | 299.00 us | 1.93 ms | 849.00 us | 833.00 us | 701.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.58% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.07 ms | on_target | 267.00 us | 517.00 us | 283.00 us | 1.93 ms | 833.00 us | 833.00 us | 717.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.03% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 963.00 us | on_target | 250.00 us | 512.00 us | 201.00 us | 2.04 ms | 850.00 us | 838.00 us | 799.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 79.60% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 989.00 us | on_target | 265.00 us | 514.00 us | 210.00 us | 2.01 ms | 835.00 us | 836.00 us | 790.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.19% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.04 ms | on_target | 254.00 us | 504.00 us | 280.00 us | 1.96 ms | 846.00 us | 846.00 us | 720.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 85.00% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.20 ms | on_target | 259.00 us | 506.00 us | 434.00 us | 1.80 ms | 841.00 us | 844.00 us | 566.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.34% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 1.01 ms | on_target | 250.00 us | 497.00 us | 262.00 us | 1.99 ms | 850.00 us | 853.00 us | 738.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.80% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 861.00 us | on_target | 249.00 us | 480.00 us | 132.00 us | 2.14 ms | 851.00 us | 870.00 us | 868.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 81.81% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.04 ms | on_target | 251.00 us | 480.00 us | 305.00 us | 1.96 ms | 849.00 us | 870.00 us | 695.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.68% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.08 ms | on_target | 277.00 us | 488.00 us | 319.00 us | 1.92 ms | 823.00 us | 862.00 us | 681.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.63% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 987.00 us | on_target | 253.00 us | 500.00 us | 232.00 us | 2.01 ms | 847.00 us | 850.00 us | 768.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.51% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 964.00 us | on_target | 248.00 us | 486.00 us | 228.00 us | 2.04 ms | 852.00 us | 864.00 us | 772.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.42% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.12 ms | on_target | 253.00 us | 467.00 us | 402.00 us | 1.88 ms | 847.00 us | 883.00 us | 598.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.15% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.12 ms | on_target | 259.00 us | 475.00 us | 384.00 us | 1.88 ms | 841.00 us | 875.00 us | 616.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.90% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 947.00 us | on_target | 250.00 us | 466.00 us | 229.00 us | 2.05 ms | 850.00 us | 884.00 us | 771.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.76% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 947.00 us | on_target | 261.00 us | 480.00 us | 205.00 us | 2.05 ms | 839.00 us | 870.00 us | 795.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.21% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 952.00 us | on_target | 250.00 us | 464.00 us | 237.00 us | 2.05 ms | 850.00 us | 886.00 us | 763.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.27% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 932.00 us | on_target | 252.00 us | 445.00 us | 234.00 us | 2.07 ms | 848.00 us | 905.00 us | 766.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 67.52% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

