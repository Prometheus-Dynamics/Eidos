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
| estimated_total | 914.50 us | 910.94 us | 1.12 ms | 1.43 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 262.69 us | 259.29 us | 273.53 us | 623.70 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 398.58 us | 387.64 us | 502.45 us | 970.97 us |
| run_length_ccl_scan | 383.04 us | 372.01 us | 481.54 us | 960.56 us |
| run_length_ccl_finalize | 15.22 us | 14.96 us | 20.70 us | 25.75 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 15.22 us | 14.96 us | 20.70 us | 25.75 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 253.23 us | 246.08 us | 423.31 us | 688.91 us |
| roi_decode | 3.69 us | 3.40 us | 7.17 us | 12.87 us |
| roi_prefilter_candidate_decode_total | 257.04 us | 249.54 us | 426.90 us | 692.65 us |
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
| diagnostic max without single slowest frame | 1.41 ms |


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
| total | 0 | 1.43 ms | 623.00 us | 455.00 us | 346.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 68.49% | 3389 |
| ccl | 6 | 1.41 ms | 247.00 us | 970.00 us | 189.00 us | 16975 | 18.63% | 78.76% | 2.60% | 5 | 16160 | 5 | 16160 | 7140 | 4 | 55.81% | 55.55% | 2692 |
| roi | 3 | 1.34 ms | 267.00 us | 381.00 us | 688.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 81.68% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.43 ms | 455.00 us | 346.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 6 | 1.41 ms | 970.00 us | 189.00 us | 16975 | 3163 | 13370 | 442 | 18.63% | 78.76% | 2.60% | 5 | 16160 | 5 | 16160 | 7140 | 1 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.34 ms | 381.00 us | 688.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.34 ms | 267.00 us | 381.00 us | 688.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 81.68% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 1.14 ms | 254.00 us | 393.00 us | 493.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 39.14% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 1.09 ms | 260.00 us | 351.00 us | 482.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 73.23% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 20 | 1.20 ms | 282.00 us | 438.00 us | 474.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 71.09% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 13 | 1.09 ms | 259.00 us | 364.00 us | 464.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 64.22% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 117 | 1.15 ms | 265.00 us | 421.00 us | 460.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 72.82% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 121 | 1.16 ms | 253.00 us | 446.00 us | 455.00 us | 12 | 62970 | 8 | 57681 | 7210 | 38640 | 6 | 88.21% | 68.35% | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 150 | 1.02 ms | 254.00 us | 342.00 us | 422.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 72.98% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 160 | 1.07 ms | 259.00 us | 399.00 us | 416.00 us | 9 | 36760 | 8 | 35434 | 4429 | 19440 | 3 | 14.62% | 18.02% | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 163 | 1.01 ms | 254.00 us | 372.00 us | 381.00 us | 10 | 28709 | 10 | 28709 | 2870 | 7242 | 9 | 92.00% | 78.47% | 1 | 4382 | 16354 | 30.24% | 66.46% | 3.28% |
| 130 | 996.00 us | 253.00 us | 364.00 us | 378.00 us | 9 | 43921 | 9 | 43921 | 4880 | 26565 | 6 | 81.18% | 62.69% | 3 | 3807 | 15991 | 27.62% | 68.76% | 3.61% |
| 77 | 957.00 us | 261.00 us | 334.00 us | 361.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 74.79% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 688.00 us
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
- roi_time: 688.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 165.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 23.98% | 31.60% |
| 2 | 136.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 19.76% | 25.59% |
| 3 | 46.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.68% | 7.12% |
| 4 | 36.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.23% | 5.47% |
| 5 | 34.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 4.94% | 5.21% |
| 6 | 29.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.21% | 4.01% |
| 7 | 25.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.63% | 4.05% |
| 8 | 24.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.48% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 27.92 ms | 82.05% | 367 | 6.11 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 34.03 ms | 25.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.89 ms | 64.68% | 72 | 2.12 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 6.02 ms | 44.00 us | 7 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 902.00 us | 71.30% | 2 | 363.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.26 ms | 158.00 us | 5 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 191.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.58% | 0.58% |
| 2 | 168.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.51% | 1.09% |
| 3 | 165.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.50% | 1.60% |
| 4 | 155.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.47% | 2.07% |
| 5 | 137.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.41% | 2.49% |
| 6 | 136.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.41% | 2.90% |
| 7 | 135.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.41% | 3.32% |
| 8 | 124.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.37% | 3.70% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.34 ms | 688.00 us | 562.00 us | 81.68% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 1.31 ms | 469.00 us | 382.00 us | 81.44% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 1.09 ms | 482.00 us | 353.00 us | 73.23% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 27 | 1.17 ms | 430.00 us | 338.00 us | 78.60% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 5 | 49 | 1.12 ms | 423.00 us | 338.00 us | 79.90% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 6 | 20 | 1.20 ms | 474.00 us | 337.00 us | 71.09% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 7 | 117 | 1.15 ms | 460.00 us | 335.00 us | 72.82% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 8 | 116 | 1.12 ms | 398.00 us | 318.00 us | 79.89% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 9 | 121 | 1.16 ms | 455.00 us | 311.00 us | 68.35% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 10 | 150 | 1.02 ms | 422.00 us | 308.00 us | 72.98% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |
| 11 | 163 | 1.01 ms | 381.00 us | 299.00 us | 78.47% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 13 | 1.09 ms | 464.00 us | 298.00 us | 64.22% | 27412 | 77.38% | 7 | 9 | 35425 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 562.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 382.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 353.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 27 | 338.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 5 | 49 | 338.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 6 | 20 | 337.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 7 | 117 | 335.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 8 | 116 | 318.00 us | 6 | 40701 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.70 ms | 82.00 us | 32.00 us | 190.00 us |
| 4-7 | 125 | 672 | 1751330 | 20.83 ms | 166.00 us | 30.00 us | 335.00 us |
| 8-11 | 29 | 259 | 639834 | 7.85 ms | 270.00 us | 30.00 us | 562.00 us |
| 12+ | 1 | 12 | 26041 | 338.00 us | 338.00 us | 28.00 us | 338.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 13.74 us | 12.00 us | 24.00 us | 85.00 us | 14.54 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 13.64 us | 12.00 us | 24.00 us | 84.00 us | 14.43 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.47 us | 12.00 us | 22.00 us | 95.00 us | 14.25 ms |
| quad_filter | 1.79 us | 2.00 us | 3.00 us | 11.00 us | 1.90 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.3079 |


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
| 0 | 1.43 ms | on_target | 623.00 us | 455.00 us | 346.00 us | 1.57 ms | 477.00 us | 895.00 us | 654.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 68.49% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 6 | 1.41 ms | on_target | 247.00 us | 970.00 us | 189.00 us | 1.59 ms | 853.00 us | 380.00 us | 811.00 us | 2692 | 5 | 5 | 16160 | 4 | 55.81% | 55.55% | 1 | 0 | 16975 | 3163 | 13370 | 442 | 16154 | 14339 | 14339 | 0 | 0 | 527 | 471 |
| 3 | 1.34 ms | on_target | 267.00 us | 381.00 us | 688.00 us | 1.66 ms | 833.00 us | 969.00 us | 312.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.68% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 38 | 1.31 ms | on_target | 251.00 us | 593.00 us | 469.00 us | 1.69 ms | 849.00 us | 757.00 us | 531.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.44% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 1.20 ms | on_target | 282.00 us | 438.00 us | 474.00 us | 1.80 ms | 818.00 us | 912.00 us | 526.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.09% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 27 | 1.17 ms | on_target | 253.00 us | 487.00 us | 430.00 us | 1.83 ms | 847.00 us | 863.00 us | 570.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.60% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 1.16 ms | on_target | 253.00 us | 446.00 us | 455.00 us | 1.84 ms | 847.00 us | 904.00 us | 545.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.35% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 117 | 1.15 ms | on_target | 265.00 us | 421.00 us | 460.00 us | 1.85 ms | 835.00 us | 929.00 us | 540.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.82% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 161 | 1.14 ms | on_target | 254.00 us | 393.00 us | 493.00 us | 1.86 ms | 846.00 us | 957.00 us | 507.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.14% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 49 | 1.12 ms | on_target | 255.00 us | 445.00 us | 423.00 us | 1.88 ms | 845.00 us | 905.00 us | 577.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.90% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 116 | 1.12 ms | on_target | 267.00 us | 452.00 us | 398.00 us | 1.88 ms | 833.00 us | 898.00 us | 602.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.89% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 28 | 1.12 ms | on_target | 261.00 us | 541.00 us | 313.00 us | 1.88 ms | 839.00 us | 809.00 us | 687.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.35% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 124 | 1.09 ms | on_target | 253.00 us | 461.00 us | 380.00 us | 1.91 ms | 847.00 us | 889.00 us | 620.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.42% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.09 ms | on_target | 252.00 us | 455.00 us | 384.00 us | 1.91 ms | 848.00 us | 895.00 us | 616.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.12% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 199 | 1.09 ms | on_target | 260.00 us | 351.00 us | 482.00 us | 1.91 ms | 840.00 us | 999.00 us | 518.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.23% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 13 | 1.09 ms | on_target | 259.00 us | 364.00 us | 464.00 us | 1.91 ms | 841.00 us | 986.00 us | 536.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 64.22% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 5 | 1.08 ms | on_target | 327.00 us | 414.00 us | 333.00 us | 1.92 ms | 773.00 us | 936.00 us | 667.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 59.15% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 160 | 1.07 ms | on_target | 259.00 us | 399.00 us | 416.00 us | 1.93 ms | 841.00 us | 951.00 us | 584.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.02% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 45 | 1.07 ms | on_target | 263.00 us | 443.00 us | 361.00 us | 1.93 ms | 837.00 us | 907.00 us | 639.00 us | 4728 | 11 | 11 | 24303 | 8 | 84.24% | 73.13% | 3 | 1 | 19890 | 5250 | 14131 | 509 | 19074 | 15215 | 15215 | 0 | 0 | 575 | 522 |
| 34 | 1.06 ms | on_target | 264.00 us | 471.00 us | 322.00 us | 1.94 ms | 836.00 us | 879.00 us | 678.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.28% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.43 ms | on_target | 623.00 us | 455.00 us | 346.00 us | 1.57 ms | 477.00 us | 895.00 us | 654.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 68.49% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 5 | 1.08 ms | on_target | 327.00 us | 414.00 us | 333.00 us | 1.92 ms | 773.00 us | 936.00 us | 667.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 59.15% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 93 | 788.00 us | on_target | 283.00 us | 404.00 us | 99.00 us | 2.21 ms | 817.00 us | 946.00 us | 901.00 us | 5188 | 4 | 4 | 10258 | 1 | 18.16% | 20.20% | 3 | 2 | 18169 | 5662 | 12065 | 442 | 17343 | 13012 | 13012 | 0 | 0 | 505 | 474 |
| 20 | 1.20 ms | on_target | 282.00 us | 438.00 us | 474.00 us | 1.80 ms | 818.00 us | 912.00 us | 526.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.09% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 31 | 1.00 ms | on_target | 278.00 us | 505.00 us | 218.00 us | 2.00 ms | 822.00 us | 845.00 us | 782.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.52% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 61 | 948.00 us | on_target | 277.00 us | 424.00 us | 246.00 us | 2.05 ms | 823.00 us | 926.00 us | 754.00 us | 4614 | 7 | 7 | 17614 | 5 | 80.68% | 71.95% | 2 | 1 | 18053 | 5138 | 12427 | 488 | 17245 | 13484 | 13484 | 0 | 0 | 569 | 524 |
| 69 | 957.00 us | on_target | 275.00 us | 412.00 us | 270.00 us | 2.04 ms | 825.00 us | 938.00 us | 730.00 us | 4947 | 8 | 8 | 18015 | 6 | 80.54% | 72.59% | 2 | 0 | 17774 | 5382 | 11951 | 441 | 16963 | 12884 | 12884 | 0 | 0 | 492 | 435 |
| 65 | 838.00 us | on_target | 274.00 us | 413.00 us | 150.00 us | 2.16 ms | 826.00 us | 937.00 us | 850.00 us | 4632 | 6 | 6 | 10841 | 3 | 48.12% | 50.00% | 3 | 0 | 17702 | 5091 | 12146 | 465 | 16891 | 13121 | 13121 | 0 | 0 | 510 | 459 |
| 54 | 987.00 us | on_target | 273.00 us | 464.00 us | 249.00 us | 2.01 ms | 827.00 us | 886.00 us | 751.00 us | 5330 | 7 | 7 | 17320 | 7 | 100.00% | 85.14% | 0 | 0 | 19816 | 5862 | 13480 | 474 | 19009 | 14525 | 14525 | 0 | 0 | 571 | 532 |
| 103 | 873.00 us | on_target | 273.00 us | 340.00 us | 260.00 us | 2.13 ms | 827.00 us | 1.01 ms | 740.00 us | 3525 | 8 | 8 | 21622 | 5 | 57.77% | 59.61% | 3 | 2 | 14604 | 3918 | 10300 | 386 | 13771 | 11119 | 11119 | 0 | 0 | 433 | 393 |
| 111 | 972.00 us | on_target | 273.00 us | 453.00 us | 244.00 us | 2.03 ms | 827.00 us | 897.00 us | 756.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 67.21% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |
| 58 | 861.00 us | on_target | 272.00 us | 411.00 us | 176.00 us | 2.14 ms | 828.00 us | 939.00 us | 824.00 us | 4394 | 6 | 6 | 11564 | 4 | 71.28% | 67.04% | 2 | 1 | 17710 | 4902 | 12327 | 481 | 16913 | 13370 | 13370 | 0 | 0 | 562 | 508 |
| 102 | 685.00 us | on_target | 272.00 us | 324.00 us | 88.00 us | 2.31 ms | 828.00 us | 1.03 ms | 912.00 us | 3167 | 3 | 3 | 8758 | 1 | 29.02% | 36.36% | 2 | 2 | 14286 | 3561 | 10354 | 371 | 13454 | 11150 | 11150 | 0 | 0 | 425 | 394 |
| 2 | 841.00 us | on_target | 271.00 us | 389.00 us | 180.00 us | 2.16 ms | 829.00 us | 961.00 us | 820.00 us | 2968 | 6 | 6 | 12247 | 4 | 85.60% | 75.55% | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |
| 55 | 992.00 us | on_target | 271.00 us | 461.00 us | 258.00 us | 2.01 ms | 829.00 us | 889.00 us | 742.00 us | 5482 | 9 | 9 | 18187 | 7 | 83.48% | 73.64% | 2 | 1 | 19908 | 6051 | 13352 | 505 | 19083 | 14469 | 14469 | 0 | 0 | 612 | 569 |
| 76 | 827.00 us | on_target | 271.00 us | 345.00 us | 209.00 us | 2.17 ms | 829.00 us | 1.00 ms | 791.00 us | 3682 | 8 | 8 | 17426 | 6 | 74.09% | 68.42% | 2 | 2 | 14557 | 4146 | 9972 | 439 | 13754 | 10926 | 10926 | 0 | 0 | 515 | 464 |
| 4 | 885.00 us | on_target | 270.00 us | 374.00 us | 240.00 us | 2.12 ms | 830.00 us | 976.00 us | 760.00 us | 2664 | 8 | 8 | 15958 | 6 | 88.60% | 77.08% | 2 | 0 | 17673 | 3174 | 14009 | 490 | 16826 | 15081 | 15081 | 0 | 0 | 582 | 510 |
| 46 | 957.00 us | on_target | 270.00 us | 452.00 us | 234.00 us | 2.04 ms | 830.00 us | 898.00 us | 766.00 us | 4640 | 7 | 7 | 16349 | 5 | 85.69% | 76.06% | 2 | 0 | 19906 | 5183 | 14196 | 527 | 19106 | 15316 | 15316 | 0 | 0 | 593 | 543 |
| 114 | 900.00 us | on_target | 270.00 us | 437.00 us | 191.00 us | 2.10 ms | 830.00 us | 913.00 us | 809.00 us | 5362 | 6 | 6 | 15559 | 4 | 58.94% | 62.30% | 2 | 0 | 19517 | 5919 | 13072 | 526 | 18687 | 14197 | 14197 | 0 | 0 | 599 | 557 |
| 197 | 957.00 us | on_target | 270.00 us | 365.00 us | 321.00 us | 2.04 ms | 830.00 us | 985.00 us | 679.00 us | 3736 | 9 | 9 | 27510 | 7 | 62.81% | 65.10% | 2 | 1 | 16301 | 4261 | 11526 | 514 | 15470 | 12653 | 12653 | 0 | 0 | 613 | 525 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 6 | 1.41 ms | on_target | 247.00 us | 970.00 us | 189.00 us | 1.59 ms | 853.00 us | 380.00 us | 811.00 us | 2692 | 5 | 5 | 16160 | 4 | 55.81% | 55.55% | 1 | 0 | 16975 | 3163 | 13370 | 442 | 16154 | 14339 | 14339 | 0 | 0 | 527 | 471 |
| 38 | 1.31 ms | on_target | 251.00 us | 593.00 us | 469.00 us | 1.69 ms | 849.00 us | 757.00 us | 531.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.44% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 28 | 1.12 ms | on_target | 261.00 us | 541.00 us | 313.00 us | 1.88 ms | 839.00 us | 809.00 us | 687.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.35% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 39 | 956.00 us | on_target | 254.00 us | 535.00 us | 167.00 us | 2.04 ms | 846.00 us | 815.00 us | 833.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.47% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 32 | 913.00 us | on_target | 261.00 us | 511.00 us | 141.00 us | 2.09 ms | 839.00 us | 839.00 us | 859.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 82.97% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 37 | 1.02 ms | on_target | 252.00 us | 509.00 us | 258.00 us | 1.98 ms | 848.00 us | 841.00 us | 742.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.03% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 1.00 ms | on_target | 278.00 us | 505.00 us | 218.00 us | 2.00 ms | 822.00 us | 845.00 us | 782.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.52% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 963.00 us | on_target | 261.00 us | 503.00 us | 198.00 us | 2.04 ms | 839.00 us | 847.00 us | 802.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.77% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 30 | 1.05 ms | on_target | 261.00 us | 503.00 us | 287.00 us | 1.95 ms | 839.00 us | 847.00 us | 713.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.32% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 33 | 993.00 us | on_target | 264.00 us | 502.00 us | 227.00 us | 2.01 ms | 836.00 us | 848.00 us | 773.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.63% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 979.00 us | on_target | 259.00 us | 491.00 us | 228.00 us | 2.02 ms | 841.00 us | 859.00 us | 772.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.42% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 27 | 1.17 ms | on_target | 253.00 us | 487.00 us | 430.00 us | 1.83 ms | 847.00 us | 863.00 us | 570.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.60% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 980.00 us | on_target | 253.00 us | 474.00 us | 252.00 us | 2.02 ms | 847.00 us | 876.00 us | 748.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.00% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 34 | 1.06 ms | on_target | 264.00 us | 471.00 us | 322.00 us | 1.94 ms | 836.00 us | 879.00 us | 678.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.28% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 36 | 1.03 ms | on_target | 257.00 us | 466.00 us | 305.00 us | 1.97 ms | 843.00 us | 884.00 us | 695.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.36% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 54 | 987.00 us | on_target | 273.00 us | 464.00 us | 249.00 us | 2.01 ms | 827.00 us | 886.00 us | 751.00 us | 5330 | 7 | 7 | 17320 | 7 | 100.00% | 85.14% | 0 | 0 | 19816 | 5862 | 13480 | 474 | 19009 | 14525 | 14525 | 0 | 0 | 571 | 532 |
| 50 | 940.00 us | on_target | 267.00 us | 463.00 us | 209.00 us | 2.06 ms | 833.00 us | 887.00 us | 791.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.29% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 53 | 986.00 us | on_target | 267.00 us | 463.00 us | 254.00 us | 2.01 ms | 833.00 us | 887.00 us | 746.00 us | 5421 | 8 | 8 | 16169 | 7 | 90.36% | 79.52% | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 118 | 856.00 us | on_target | 263.00 us | 463.00 us | 129.00 us | 2.14 ms | 837.00 us | 887.00 us | 871.00 us | 5604 | 4 | 4 | 10818 | 3 | 67.82% | 65.89% | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 55 | 992.00 us | on_target | 271.00 us | 461.00 us | 258.00 us | 2.01 ms | 829.00 us | 889.00 us | 742.00 us | 5482 | 9 | 9 | 18187 | 7 | 83.48% | 73.64% | 2 | 1 | 19908 | 6051 | 13352 | 505 | 19083 | 14469 | 14469 | 0 | 0 | 612 | 569 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.34 ms | on_target | 267.00 us | 381.00 us | 688.00 us | 1.66 ms | 833.00 us | 969.00 us | 312.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.68% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 1.14 ms | on_target | 254.00 us | 393.00 us | 493.00 us | 1.86 ms | 846.00 us | 957.00 us | 507.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.14% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 1.09 ms | on_target | 260.00 us | 351.00 us | 482.00 us | 1.91 ms | 840.00 us | 999.00 us | 518.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.23% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 20 | 1.20 ms | on_target | 282.00 us | 438.00 us | 474.00 us | 1.80 ms | 818.00 us | 912.00 us | 526.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.09% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 38 | 1.31 ms | on_target | 251.00 us | 593.00 us | 469.00 us | 1.69 ms | 849.00 us | 757.00 us | 531.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.44% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 13 | 1.09 ms | on_target | 259.00 us | 364.00 us | 464.00 us | 1.91 ms | 841.00 us | 986.00 us | 536.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 64.22% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 1.15 ms | on_target | 265.00 us | 421.00 us | 460.00 us | 1.85 ms | 835.00 us | 929.00 us | 540.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.82% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 121 | 1.16 ms | on_target | 253.00 us | 446.00 us | 455.00 us | 1.84 ms | 847.00 us | 904.00 us | 545.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.35% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 27 | 1.17 ms | on_target | 253.00 us | 487.00 us | 430.00 us | 1.83 ms | 847.00 us | 863.00 us | 570.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.60% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 49 | 1.12 ms | on_target | 255.00 us | 445.00 us | 423.00 us | 1.88 ms | 845.00 us | 905.00 us | 577.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.90% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 150 | 1.02 ms | on_target | 254.00 us | 342.00 us | 422.00 us | 1.98 ms | 846.00 us | 1.01 ms | 578.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 72.98% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 160 | 1.07 ms | on_target | 259.00 us | 399.00 us | 416.00 us | 1.93 ms | 841.00 us | 951.00 us | 584.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.02% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 116 | 1.12 ms | on_target | 267.00 us | 452.00 us | 398.00 us | 1.88 ms | 833.00 us | 898.00 us | 602.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.89% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 1.05 ms | on_target | 252.00 us | 411.00 us | 389.00 us | 1.95 ms | 848.00 us | 939.00 us | 611.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 65.55% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 169 | 1.09 ms | on_target | 252.00 us | 455.00 us | 384.00 us | 1.91 ms | 848.00 us | 895.00 us | 616.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.12% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 163 | 1.01 ms | on_target | 254.00 us | 372.00 us | 381.00 us | 1.99 ms | 846.00 us | 978.00 us | 619.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 78.47% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 124 | 1.09 ms | on_target | 253.00 us | 461.00 us | 380.00 us | 1.91 ms | 847.00 us | 889.00 us | 620.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.42% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 996.00 us | on_target | 253.00 us | 364.00 us | 378.00 us | 2.00 ms | 847.00 us | 986.00 us | 622.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.69% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 157 | 1.01 ms | on_target | 253.00 us | 385.00 us | 374.00 us | 1.99 ms | 847.00 us | 965.00 us | 626.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 55.88% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 70 | 1.05 ms | on_target | 268.00 us | 407.00 us | 371.00 us | 1.95 ms | 832.00 us | 943.00 us | 629.00 us | 4667 | 10 | 10 | 25338 | 9 | 91.28% | 79.51% | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.16 ms | on_target | 253.00 us | 446.00 us | 455.00 us | 1.84 ms | 847.00 us | 904.00 us | 545.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.35% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.34 ms | on_target | 267.00 us | 381.00 us | 688.00 us | 1.66 ms | 833.00 us | 969.00 us | 312.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.68% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.15 ms | on_target | 265.00 us | 421.00 us | 460.00 us | 1.85 ms | 835.00 us | 929.00 us | 540.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.82% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.09 ms | on_target | 253.00 us | 461.00 us | 380.00 us | 1.91 ms | 847.00 us | 889.00 us | 620.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.42% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 996.00 us | on_target | 253.00 us | 364.00 us | 378.00 us | 2.00 ms | 847.00 us | 986.00 us | 622.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.69% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 987.00 us | on_target | 255.00 us | 389.00 us | 342.00 us | 2.01 ms | 845.00 us | 961.00 us | 658.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 55.55% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.12 ms | on_target | 267.00 us | 452.00 us | 398.00 us | 1.88 ms | 833.00 us | 898.00 us | 602.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.89% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.14 ms | on_target | 254.00 us | 393.00 us | 493.00 us | 1.86 ms | 846.00 us | 957.00 us | 507.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.14% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 921.00 us | on_target | 254.00 us | 350.00 us | 316.00 us | 2.08 ms | 846.00 us | 1.00 ms | 684.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 59.49% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.09 ms | on_target | 260.00 us | 351.00 us | 482.00 us | 1.91 ms | 840.00 us | 999.00 us | 518.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.23% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.07 ms | on_target | 259.00 us | 399.00 us | 416.00 us | 1.93 ms | 841.00 us | 951.00 us | 584.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.02% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.09 ms | on_target | 259.00 us | 364.00 us | 464.00 us | 1.91 ms | 841.00 us | 986.00 us | 536.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 64.22% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.01 ms | on_target | 253.00 us | 385.00 us | 374.00 us | 1.99 ms | 847.00 us | 965.00 us | 626.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 55.88% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.20 ms | on_target | 282.00 us | 438.00 us | 474.00 us | 1.80 ms | 818.00 us | 912.00 us | 526.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.09% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.12 ms | on_target | 255.00 us | 445.00 us | 423.00 us | 1.88 ms | 845.00 us | 905.00 us | 577.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.90% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.31 ms | on_target | 251.00 us | 593.00 us | 469.00 us | 1.69 ms | 849.00 us | 757.00 us | 531.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.44% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 944.00 us | on_target | 247.00 us | 352.00 us | 344.00 us | 2.06 ms | 853.00 us | 998.00 us | 656.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 81.97% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 1.02 ms | on_target | 254.00 us | 342.00 us | 422.00 us | 1.98 ms | 846.00 us | 1.01 ms | 578.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 72.98% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 906.00 us | on_target | 253.00 us | 356.00 us | 295.00 us | 2.09 ms | 847.00 us | 994.00 us | 705.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 50.50% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.09 ms | on_target | 252.00 us | 455.00 us | 384.00 us | 1.91 ms | 848.00 us | 895.00 us | 616.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.12% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.31 ms | on_target | 251.00 us | 593.00 us | 469.00 us | 1.69 ms | 849.00 us | 757.00 us | 531.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.44% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 956.00 us | on_target | 254.00 us | 535.00 us | 167.00 us | 2.04 ms | 846.00 us | 815.00 us | 833.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.47% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.12 ms | on_target | 261.00 us | 541.00 us | 313.00 us | 1.88 ms | 839.00 us | 809.00 us | 687.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.35% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 963.00 us | on_target | 261.00 us | 503.00 us | 198.00 us | 2.04 ms | 839.00 us | 847.00 us | 802.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.77% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.02 ms | on_target | 252.00 us | 509.00 us | 258.00 us | 1.98 ms | 848.00 us | 841.00 us | 742.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.03% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 1.00 ms | on_target | 278.00 us | 505.00 us | 218.00 us | 2.00 ms | 822.00 us | 845.00 us | 782.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.52% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.09 ms | on_target | 252.00 us | 455.00 us | 384.00 us | 1.91 ms | 848.00 us | 895.00 us | 616.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.12% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.05 ms | on_target | 261.00 us | 503.00 us | 287.00 us | 1.95 ms | 839.00 us | 847.00 us | 713.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.32% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 979.00 us | on_target | 259.00 us | 491.00 us | 228.00 us | 2.02 ms | 841.00 us | 859.00 us | 772.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.42% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.09 ms | on_target | 253.00 us | 461.00 us | 380.00 us | 1.91 ms | 847.00 us | 889.00 us | 620.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.42% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.04 ms | on_target | 259.00 us | 445.00 us | 335.00 us | 1.96 ms | 841.00 us | 905.00 us | 665.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 62.68% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 913.00 us | on_target | 261.00 us | 511.00 us | 141.00 us | 2.09 ms | 839.00 us | 839.00 us | 859.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 82.97% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 941.00 us | on_target | 253.00 us | 453.00 us | 234.00 us | 2.06 ms | 847.00 us | 897.00 us | 766.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 55.12% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 947.00 us | on_target | 255.00 us | 444.00 us | 248.00 us | 2.05 ms | 845.00 us | 906.00 us | 752.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 54.03% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.17 ms | on_target | 253.00 us | 487.00 us | 430.00 us | 1.83 ms | 847.00 us | 863.00 us | 570.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.60% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.03 ms | on_target | 257.00 us | 466.00 us | 305.00 us | 1.97 ms | 843.00 us | 884.00 us | 695.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.36% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.02 ms | on_target | 257.00 us | 431.00 us | 336.00 us | 1.98 ms | 843.00 us | 919.00 us | 664.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 66.96% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 959.00 us | on_target | 263.00 us | 453.00 us | 242.00 us | 2.04 ms | 837.00 us | 897.00 us | 758.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.64% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 980.00 us | on_target | 253.00 us | 474.00 us | 252.00 us | 2.02 ms | 847.00 us | 876.00 us | 748.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.00% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 993.00 us | on_target | 264.00 us | 502.00 us | 227.00 us | 2.01 ms | 836.00 us | 848.00 us | 773.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.63% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.31 ms | on_target | 251.00 us | 593.00 us | 469.00 us | 1.69 ms | 849.00 us | 757.00 us | 531.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.44% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 956.00 us | on_target | 254.00 us | 535.00 us | 167.00 us | 2.04 ms | 846.00 us | 815.00 us | 833.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.47% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.12 ms | on_target | 261.00 us | 541.00 us | 313.00 us | 1.88 ms | 839.00 us | 809.00 us | 687.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.35% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.02 ms | on_target | 252.00 us | 509.00 us | 258.00 us | 1.98 ms | 848.00 us | 841.00 us | 742.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.03% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 963.00 us | on_target | 261.00 us | 503.00 us | 198.00 us | 2.04 ms | 839.00 us | 847.00 us | 802.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.77% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 1.00 ms | on_target | 278.00 us | 505.00 us | 218.00 us | 2.00 ms | 822.00 us | 845.00 us | 782.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.52% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.05 ms | on_target | 261.00 us | 503.00 us | 287.00 us | 1.95 ms | 839.00 us | 847.00 us | 713.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.32% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.17 ms | on_target | 253.00 us | 487.00 us | 430.00 us | 1.83 ms | 847.00 us | 863.00 us | 570.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.60% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 980.00 us | on_target | 253.00 us | 474.00 us | 252.00 us | 2.02 ms | 847.00 us | 876.00 us | 748.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.00% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 913.00 us | on_target | 261.00 us | 511.00 us | 141.00 us | 2.09 ms | 839.00 us | 839.00 us | 859.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 82.97% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.03 ms | on_target | 257.00 us | 466.00 us | 305.00 us | 1.97 ms | 843.00 us | 884.00 us | 695.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.36% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.06 ms | on_target | 264.00 us | 471.00 us | 322.00 us | 1.94 ms | 836.00 us | 879.00 us | 678.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.28% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 993.00 us | on_target | 264.00 us | 502.00 us | 227.00 us | 2.01 ms | 836.00 us | 848.00 us | 773.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.63% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 979.00 us | on_target | 259.00 us | 491.00 us | 228.00 us | 2.02 ms | 841.00 us | 859.00 us | 772.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.42% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.09 ms | on_target | 253.00 us | 461.00 us | 380.00 us | 1.91 ms | 847.00 us | 889.00 us | 620.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.42% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.09 ms | on_target | 252.00 us | 455.00 us | 384.00 us | 1.91 ms | 848.00 us | 895.00 us | 616.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.12% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 941.00 us | on_target | 253.00 us | 453.00 us | 234.00 us | 2.06 ms | 847.00 us | 897.00 us | 766.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 55.12% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 940.00 us | on_target | 267.00 us | 463.00 us | 209.00 us | 2.06 ms | 833.00 us | 887.00 us | 791.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.29% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 959.00 us | on_target | 263.00 us | 453.00 us | 242.00 us | 2.04 ms | 837.00 us | 897.00 us | 758.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.64% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 972.00 us | on_target | 273.00 us | 453.00 us | 244.00 us | 2.03 ms | 827.00 us | 897.00 us | 756.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 67.21% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

