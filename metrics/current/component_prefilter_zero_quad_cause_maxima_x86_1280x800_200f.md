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
| estimated_total | 920.93 us | 914.60 us | 1.15 ms | 1.49 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 265.02 us | 255.49 us | 298.98 us | 679.38 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 399.74 us | 392.77 us | 490.30 us | 595.06 us |
| run_length_ccl_scan | 384.00 us | 376.02 us | 468.23 us | 569.84 us |
| run_length_ccl_finalize | 15.39 us | 15.11 us | 21.21 us | 25.30 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 15.39 us | 15.11 us | 21.21 us | 25.30 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 256.17 us | 251.74 us | 417.11 us | 677.56 us |
| roi_decode | 3.73 us | 3.32 us | 7.44 us | 10.55 us |
| roi_prefilter_candidate_decode_total | 260.02 us | 254.78 us | 420.46 us | 680.89 us |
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
| diagnostic max without single slowest frame | 1.34 ms |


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
| total | 0 | 1.49 ms | 679.00 us | 454.00 us | 356.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 65.16% | 3389 |
| ccl | 38 | 1.34 ms | 259.00 us | 595.00 us | 484.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 81.40% | 7905 |
| roi | 3 | 1.32 ms | 262.00 us | 382.00 us | 677.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 82.27% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.49 ms | 454.00 us | 356.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.34 ms | 595.00 us | 484.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.32 ms | 382.00 us | 677.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.32 ms | 262.00 us | 382.00 us | 677.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 82.27% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 199 | 1.09 ms | 252.00 us | 349.00 us | 491.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 72.70% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 161 | 1.14 ms | 254.00 us | 396.00 us | 487.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 39.83% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 121 | 1.17 ms | 262.00 us | 442.00 us | 461.00 us | 12 | 62970 | 8 | 57681 | 7210 | 38640 | 6 | 88.21% | 69.19% | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 20 | 1.12 ms | 257.00 us | 415.00 us | 450.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 71.11% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 13 | 1.04 ms | 249.00 us | 354.00 us | 436.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 63.07% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 117 | 1.09 ms | 250.00 us | 411.00 us | 429.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 72.26% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 160 | 1.07 ms | 253.00 us | 397.00 us | 422.00 us | 9 | 36760 | 8 | 35434 | 4429 | 19440 | 3 | 14.62% | 18.00% | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 150 | 984.00 us | 257.00 us | 338.00 us | 389.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 73.00% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 77 | 994.00 us | 266.00 us | 346.00 us | 382.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 75.39% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |
| 157 | 1.01 ms | 252.00 us | 380.00 us | 380.00 us | 12 | 34474 | 12 | 34474 | 2872 | 11520 | 7 | 65.89% | 55.26% | 5 | 4482 | 16723 | 29.73% | 67.46% | 2.79% |
| 130 | 984.00 us | 255.00 us | 361.00 us | 367.00 us | 9 | 43921 | 9 | 43921 | 4880 | 26565 | 6 | 81.18% | 61.85% | 3 | 3807 | 15991 | 27.62% | 68.76% | 3.61% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 677.00 us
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
- roi_time: 677.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 165.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.37% | 31.60% |
| 2 | 137.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 20.23% | 25.59% |
| 3 | 45.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.64% | 7.12% |
| 4 | 35.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.16% | 5.47% |
| 5 | 34.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.02% | 5.21% |
| 6 | 26.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.84% | 4.01% |
| 7 | 25.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.69% | 4.05% |
| 8 | 24.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.54% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 28.35 ms | 82.00% | 367 | 6.22 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 34.57 ms | 25.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.85 ms | 64.41% | 72 | 2.13 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 5.98 ms | 44.00 us | 7 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 884.00 us | 70.77% | 2 | 365.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.25 ms | 156.00 us | 5 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 185.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.55% | 0.55% |
| 2 | 165.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.49% | 1.05% |
| 3 | 161.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.48% | 1.54% |
| 4 | 157.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.47% | 2.01% |
| 5 | 144.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.43% | 2.45% |
| 6 | 137.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.41% | 2.86% |
| 7 | 130.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.39% | 3.26% |
| 8 | 118.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.35% | 3.61% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.32 ms | 677.00 us | 557.00 us | 82.27% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 1.34 ms | 484.00 us | 394.00 us | 81.40% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 1.09 ms | 491.00 us | 357.00 us | 72.70% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 1.11 ms | 417.00 us | 332.00 us | 79.61% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 27 | 1.15 ms | 413.00 us | 323.00 us | 78.20% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 6 | 20 | 1.12 ms | 450.00 us | 320.00 us | 71.11% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 7 | 121 | 1.17 ms | 461.00 us | 319.00 us | 69.19% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 8 | 117 | 1.09 ms | 429.00 us | 310.00 us | 72.26% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 70 | 1.05 ms | 378.00 us | 303.00 us | 80.15% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |
| 10 | 116 | 1.05 ms | 380.00 us | 299.00 us | 78.68% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 163 | 1.01 ms | 377.00 us | 295.00 us | 78.24% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 9 | 1.12 ms | 359.00 us | 291.00 us | 81.05% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 557.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 394.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 357.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 332.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 27 | 323.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 6 | 20 | 320.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 7 | 121 | 319.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 8 | 117 | 310.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.76 ms | 83.00 us | 32.00 us | 195.00 us |
| 4-7 | 125 | 672 | 1751330 | 21.23 ms | 169.00 us | 31.00 us | 319.00 us |
| 8-11 | 29 | 259 | 639834 | 7.77 ms | 268.00 us | 30.00 us | 557.00 us |
| 12+ | 1 | 12 | 26041 | 323.00 us | 323.00 us | 26.00 us | 323.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 13.90 us | 13.00 us | 24.00 us | 82.00 us | 14.71 ms |
| background_clear | 4 ns | 0 ns | 0 ns | 4.00 us | 5.00 us |
| background_scan | 13.77 us | 12.00 us | 24.00 us | 81.00 us | 14.57 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.66 us | 12.00 us | 23.00 us | 92.00 us | 14.46 ms |
| quad_filter | 1.79 us | 2.00 us | 3.00 us | 11.00 us | 1.90 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.3104 |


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
| 0 | 1.49 ms | on_target | 679.00 us | 454.00 us | 356.00 us | 1.51 ms | 421.00 us | 896.00 us | 644.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 65.16% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 38 | 1.34 ms | on_target | 259.00 us | 595.00 us | 484.00 us | 1.66 ms | 841.00 us | 755.00 us | 516.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.40% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 95 | 1.33 ms | on_target | 406.00 us | 553.00 us | 365.00 us | 1.67 ms | 694.00 us | 797.00 us | 635.00 us | 4777 | 9 | 9 | 20419 | 6 | 58.74% | 58.90% | 3 | 2 | 16662 | 5227 | 11007 | 428 | 15841 | 11924 | 11924 | 0 | 0 | 489 | 450 |
| 3 | 1.32 ms | on_target | 262.00 us | 382.00 us | 677.00 us | 1.68 ms | 838.00 us | 968.00 us | 323.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.27% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 96 | 1.25 ms | on_target | 452.00 us | 543.00 us | 258.00 us | 1.75 ms | 648.00 us | 807.00 us | 742.00 us | 3979 | 6 | 6 | 13733 | 4 | 58.71% | 58.13% | 2 | 2 | 15176 | 4444 | 10295 | 437 | 14361 | 11246 | 11246 | 0 | 0 | 514 | 465 |
| 176 | 1.25 ms | on_target | 596.00 us | 357.00 us | 300.00 us | 1.75 ms | 504.00 us | 993.00 us | 700.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 51.33% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 97 | 1.24 ms | on_target | 428.00 us | 448.00 us | 359.00 us | 1.76 ms | 672.00 us | 902.00 us | 641.00 us | 3542 | 9 | 9 | 21375 | 7 | 72.72% | 68.52% | 2 | 1 | 14285 | 3991 | 9871 | 423 | 13473 | 10786 | 10786 | 0 | 0 | 492 | 449 |
| 51 | 1.19 ms | on_target | 261.00 us | 546.00 us | 385.00 us | 1.81 ms | 839.00 us | 804.00 us | 615.00 us | 5086 | 8 | 8 | 18143 | 6 | 84.70% | 69.87% | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 121 | 1.17 ms | on_target | 262.00 us | 442.00 us | 461.00 us | 1.83 ms | 838.00 us | 908.00 us | 539.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 69.19% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 27 | 1.15 ms | on_target | 256.00 us | 482.00 us | 413.00 us | 1.85 ms | 844.00 us | 868.00 us | 587.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.20% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 161 | 1.14 ms | on_target | 254.00 us | 396.00 us | 487.00 us | 1.86 ms | 846.00 us | 954.00 us | 513.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.83% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 1.12 ms | on_target | 257.00 us | 415.00 us | 450.00 us | 1.88 ms | 843.00 us | 935.00 us | 550.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.11% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 9 | 1.12 ms | on_target | 316.00 us | 442.00 us | 359.00 us | 1.88 ms | 784.00 us | 908.00 us | 641.00 us | 3014 | 10 | 10 | 24264 | 9 | 95.93% | 81.05% | 1 | 0 | 17250 | 3566 | 13197 | 487 | 16419 | 14290 | 14290 | 0 | 0 | 606 | 552 |
| 49 | 1.11 ms | on_target | 250.00 us | 448.00 us | 417.00 us | 1.89 ms | 850.00 us | 902.00 us | 583.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.61% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 124 | 1.10 ms | on_target | 252.00 us | 460.00 us | 385.00 us | 1.90 ms | 848.00 us | 890.00 us | 615.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.18% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.09 ms | on_target | 253.00 us | 462.00 us | 377.00 us | 1.91 ms | 847.00 us | 888.00 us | 623.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.84% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 199 | 1.09 ms | on_target | 252.00 us | 349.00 us | 491.00 us | 1.91 ms | 848.00 us | 1.00 ms | 509.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 72.70% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 1 | 1.09 ms | on_target | 262.00 us | 503.00 us | 326.00 us | 1.91 ms | 838.00 us | 847.00 us | 674.00 us | 3159 | 8 | 8 | 17073 | 5 | 72.22% | 66.87% | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |
| 117 | 1.09 ms | on_target | 250.00 us | 411.00 us | 429.00 us | 1.91 ms | 850.00 us | 939.00 us | 571.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.26% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 1.07 ms | on_target | 253.00 us | 397.00 us | 422.00 us | 1.93 ms | 847.00 us | 953.00 us | 578.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.00% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.49 ms | on_target | 679.00 us | 454.00 us | 356.00 us | 1.51 ms | 421.00 us | 896.00 us | 644.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 65.16% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 176 | 1.25 ms | on_target | 596.00 us | 357.00 us | 300.00 us | 1.75 ms | 504.00 us | 993.00 us | 700.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 51.33% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 96 | 1.25 ms | on_target | 452.00 us | 543.00 us | 258.00 us | 1.75 ms | 648.00 us | 807.00 us | 742.00 us | 3979 | 6 | 6 | 13733 | 4 | 58.71% | 58.13% | 2 | 2 | 15176 | 4444 | 10295 | 437 | 14361 | 11246 | 11246 | 0 | 0 | 514 | 465 |
| 97 | 1.24 ms | on_target | 428.00 us | 448.00 us | 359.00 us | 1.76 ms | 672.00 us | 902.00 us | 641.00 us | 3542 | 9 | 9 | 21375 | 7 | 72.72% | 68.52% | 2 | 1 | 14285 | 3991 | 9871 | 423 | 13473 | 10786 | 10786 | 0 | 0 | 492 | 449 |
| 95 | 1.33 ms | on_target | 406.00 us | 553.00 us | 365.00 us | 1.67 ms | 694.00 us | 797.00 us | 635.00 us | 4777 | 9 | 9 | 20419 | 6 | 58.74% | 58.90% | 3 | 2 | 16662 | 5227 | 11007 | 428 | 15841 | 11924 | 11924 | 0 | 0 | 489 | 450 |
| 98 | 985.00 us | on_target | 375.00 us | 436.00 us | 172.00 us | 2.02 ms | 725.00 us | 914.00 us | 828.00 us | 3295 | 6 | 6 | 14131 | 4 | 59.50% | 58.72% | 2 | 2 | 13814 | 3707 | 9708 | 399 | 12999 | 10563 | 10563 | 0 | 0 | 456 | 412 |
| 82 | 910.00 us | on_target | 335.00 us | 417.00 us | 157.00 us | 2.09 ms | 765.00 us | 933.00 us | 843.00 us | 4197 | 4 | 4 | 9370 | 3 | 73.85% | 63.05% | 1 | 1 | 15321 | 4623 | 10308 | 390 | 14543 | 11166 | 11166 | 0 | 0 | 468 | 426 |
| 9 | 1.12 ms | on_target | 316.00 us | 442.00 us | 359.00 us | 1.88 ms | 784.00 us | 908.00 us | 641.00 us | 3014 | 10 | 10 | 24264 | 9 | 95.93% | 81.05% | 1 | 0 | 17250 | 3566 | 13197 | 487 | 16419 | 14290 | 14290 | 0 | 0 | 606 | 552 |
| 89 | 962.00 us | on_target | 311.00 us | 414.00 us | 236.00 us | 2.04 ms | 789.00 us | 936.00 us | 764.00 us | 3515 | 6 | 6 | 15225 | 4 | 65.16% | 64.83% | 2 | 2 | 15013 | 3927 | 10704 | 382 | 14207 | 11537 | 11537 | 0 | 0 | 451 | 412 |
| 52 | 916.00 us | on_target | 298.00 us | 461.00 us | 155.00 us | 2.08 ms | 802.00 us | 889.00 us | 845.00 us | 5111 | 6 | 6 | 10659 | 3 | 57.51% | 56.12% | 3 | 0 | 19970 | 5638 | 13860 | 472 | 19176 | 14902 | 14902 | 0 | 0 | 570 | 527 |
| 100 | 905.00 us | on_target | 289.00 us | 318.00 us | 297.00 us | 2.10 ms | 811.00 us | 1.03 ms | 703.00 us | 2943 | 9 | 9 | 21929 | 7 | 72.91% | 71.04% | 2 | 2 | 13495 | 3361 | 9750 | 384 | 12675 | 10599 | 10599 | 0 | 0 | 465 | 418 |
| 165 | 1.00 ms | on_target | 284.00 us | 369.00 us | 352.00 us | 2.00 ms | 816.00 us | 981.00 us | 648.00 us | 4035 | 11 | 11 | 27423 | 7 | 65.87% | 63.35% | 4 | 2 | 15847 | 4556 | 10787 | 504 | 15028 | 11882 | 11882 | 0 | 0 | 591 | 521 |
| 107 | 864.00 us | on_target | 278.00 us | 443.00 us | 142.00 us | 2.14 ms | 822.00 us | 907.00 us | 858.00 us | 3742 | 3 | 3 | 9519 | 2 | 62.81% | 61.26% | 1 | 1 | 15932 | 4191 | 11324 | 417 | 15082 | 12216 | 12216 | 0 | 0 | 475 | 449 |
| 66 | 860.00 us | on_target | 272.00 us | 427.00 us | 160.00 us | 2.14 ms | 828.00 us | 923.00 us | 840.00 us | 5093 | 6 | 6 | 11299 | 4 | 69.86% | 63.75% | 2 | 0 | 18283 | 5530 | 12323 | 430 | 17466 | 13238 | 13238 | 0 | 0 | 485 | 437 |
| 60 | 925.00 us | on_target | 270.00 us | 433.00 us | 222.00 us | 2.08 ms | 830.00 us | 917.00 us | 778.00 us | 4761 | 6 | 6 | 15492 | 4 | 78.01% | 70.27% | 2 | 0 | 18562 | 5319 | 12719 | 524 | 17750 | 13844 | 13844 | 0 | 0 | 601 | 558 |
| 56 | 1.03 ms | on_target | 269.00 us | 446.00 us | 310.00 us | 1.97 ms | 831.00 us | 904.00 us | 690.00 us | 5157 | 10 | 10 | 20519 | 9 | 92.03% | 80.00% | 1 | 0 | 19243 | 5694 | 13058 | 491 | 18412 | 14135 | 14135 | 0 | 0 | 586 | 537 |
| 59 | 814.00 us | on_target | 269.00 us | 408.00 us | 137.00 us | 2.19 ms | 831.00 us | 942.00 us | 863.00 us | 4254 | 5 | 5 | 9566 | 3 | 64.39% | 60.58% | 2 | 0 | 17434 | 4738 | 12237 | 459 | 16621 | 13230 | 13230 | 0 | 0 | 534 | 484 |
| 70 | 1.05 ms | on_target | 269.00 us | 407.00 us | 378.00 us | 1.95 ms | 831.00 us | 943.00 us | 622.00 us | 4667 | 10 | 10 | 25338 | 9 | 91.28% | 80.15% | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 80 | 783.00 us | on_target | 268.00 us | 392.00 us | 121.00 us | 2.22 ms | 832.00 us | 958.00 us | 879.00 us | 4750 | 4 | 4 | 10333 | 2 | 53.02% | 54.54% | 2 | 1 | 16609 | 5184 | 11019 | 406 | 15796 | 11904 | 11904 | 0 | 0 | 479 | 434 |
| 57 | 922.00 us | on_target | 267.00 us | 417.00 us | 237.00 us | 2.08 ms | 833.00 us | 933.00 us | 763.00 us | 4514 | 7 | 7 | 16769 | 5 | 80.68% | 72.57% | 2 | 1 | 17871 | 5013 | 12373 | 485 | 17077 | 13419 | 13419 | 0 | 0 | 561 | 499 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.34 ms | on_target | 259.00 us | 595.00 us | 484.00 us | 1.66 ms | 841.00 us | 755.00 us | 516.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.40% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 95 | 1.33 ms | on_target | 406.00 us | 553.00 us | 365.00 us | 1.67 ms | 694.00 us | 797.00 us | 635.00 us | 4777 | 9 | 9 | 20419 | 6 | 58.74% | 58.90% | 3 | 2 | 16662 | 5227 | 11007 | 428 | 15841 | 11924 | 11924 | 0 | 0 | 489 | 450 |
| 51 | 1.19 ms | on_target | 261.00 us | 546.00 us | 385.00 us | 1.81 ms | 839.00 us | 804.00 us | 615.00 us | 5086 | 8 | 8 | 18143 | 6 | 84.70% | 69.87% | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 96 | 1.25 ms | on_target | 452.00 us | 543.00 us | 258.00 us | 1.75 ms | 648.00 us | 807.00 us | 742.00 us | 3979 | 6 | 6 | 13733 | 4 | 58.71% | 58.13% | 2 | 2 | 15176 | 4444 | 10295 | 437 | 14361 | 11246 | 11246 | 0 | 0 | 514 | 465 |
| 39 | 945.00 us | on_target | 257.00 us | 522.00 us | 164.00 us | 2.06 ms | 843.00 us | 828.00 us | 836.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.80% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.06 ms | on_target | 251.00 us | 509.00 us | 301.00 us | 1.94 ms | 849.00 us | 841.00 us | 699.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.74% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.01 ms | on_target | 255.00 us | 506.00 us | 251.00 us | 1.99 ms | 845.00 us | 844.00 us | 749.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.90% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 1 | 1.09 ms | on_target | 262.00 us | 503.00 us | 326.00 us | 1.91 ms | 838.00 us | 847.00 us | 674.00 us | 3159 | 8 | 8 | 17073 | 5 | 72.22% | 66.87% | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |
| 31 | 958.00 us | on_target | 252.00 us | 494.00 us | 210.00 us | 2.04 ms | 848.00 us | 856.00 us | 790.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.19% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 941.00 us | on_target | 260.00 us | 490.00 us | 190.00 us | 2.06 ms | 840.00 us | 860.00 us | 810.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.42% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 30 | 1.02 ms | on_target | 253.00 us | 484.00 us | 287.00 us | 1.98 ms | 847.00 us | 866.00 us | 713.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 85.01% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.15 ms | on_target | 256.00 us | 482.00 us | 413.00 us | 1.85 ms | 844.00 us | 868.00 us | 587.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.20% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 40 | 967.00 us | on_target | 258.00 us | 479.00 us | 228.00 us | 2.03 ms | 842.00 us | 871.00 us | 772.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.42% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 72 | 1.00 ms | on_target | 265.00 us | 475.00 us | 259.00 us | 2.00 ms | 835.00 us | 875.00 us | 741.00 us | 3794 | 7 | 7 | 13922 | 5 | 70.20% | 65.25% | 2 | 1 | 15065 | 4215 | 10437 | 413 | 14234 | 11316 | 11316 | 0 | 0 | 466 | 421 |
| 53 | 991.00 us | on_target | 265.00 us | 474.00 us | 251.00 us | 2.01 ms | 835.00 us | 876.00 us | 749.00 us | 5421 | 8 | 8 | 16169 | 7 | 90.36% | 79.28% | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 32 | 854.00 us | on_target | 255.00 us | 471.00 us | 127.00 us | 2.15 ms | 845.00 us | 879.00 us | 873.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.03% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.04 ms | on_target | 254.00 us | 470.00 us | 311.00 us | 1.96 ms | 846.00 us | 880.00 us | 689.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.09% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 35 | 979.00 us | on_target | 257.00 us | 469.00 us | 252.00 us | 2.02 ms | 843.00 us | 881.00 us | 748.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.39% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 34 | 1.03 ms | on_target | 251.00 us | 467.00 us | 314.00 us | 1.97 ms | 849.00 us | 883.00 us | 686.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.37% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 55 | 991.00 us | on_target | 262.00 us | 466.00 us | 262.00 us | 2.01 ms | 838.00 us | 884.00 us | 738.00 us | 5482 | 9 | 9 | 18187 | 7 | 83.48% | 73.28% | 2 | 1 | 19908 | 6051 | 13352 | 505 | 19083 | 14469 | 14469 | 0 | 0 | 612 | 569 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.32 ms | on_target | 262.00 us | 382.00 us | 677.00 us | 1.68 ms | 838.00 us | 968.00 us | 323.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.27% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 199 | 1.09 ms | on_target | 252.00 us | 349.00 us | 491.00 us | 1.91 ms | 848.00 us | 1.00 ms | 509.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 72.70% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 161 | 1.14 ms | on_target | 254.00 us | 396.00 us | 487.00 us | 1.86 ms | 846.00 us | 954.00 us | 513.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.83% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 1.34 ms | on_target | 259.00 us | 595.00 us | 484.00 us | 1.66 ms | 841.00 us | 755.00 us | 516.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.40% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 1.17 ms | on_target | 262.00 us | 442.00 us | 461.00 us | 1.83 ms | 838.00 us | 908.00 us | 539.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 69.19% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 1.12 ms | on_target | 257.00 us | 415.00 us | 450.00 us | 1.88 ms | 843.00 us | 935.00 us | 550.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.11% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 1.04 ms | on_target | 249.00 us | 354.00 us | 436.00 us | 1.96 ms | 851.00 us | 996.00 us | 564.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.07% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 1.09 ms | on_target | 250.00 us | 411.00 us | 429.00 us | 1.91 ms | 850.00 us | 939.00 us | 571.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.26% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 1.07 ms | on_target | 253.00 us | 397.00 us | 422.00 us | 1.93 ms | 847.00 us | 953.00 us | 578.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.00% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 49 | 1.11 ms | on_target | 250.00 us | 448.00 us | 417.00 us | 1.89 ms | 850.00 us | 902.00 us | 583.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.61% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 1.15 ms | on_target | 256.00 us | 482.00 us | 413.00 us | 1.85 ms | 844.00 us | 868.00 us | 587.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.20% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 984.00 us | on_target | 257.00 us | 338.00 us | 389.00 us | 2.02 ms | 843.00 us | 1.01 ms | 611.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.00% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 51 | 1.19 ms | on_target | 261.00 us | 546.00 us | 385.00 us | 1.81 ms | 839.00 us | 804.00 us | 615.00 us | 5086 | 8 | 8 | 18143 | 6 | 84.70% | 69.87% | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 124 | 1.10 ms | on_target | 252.00 us | 460.00 us | 385.00 us | 1.90 ms | 848.00 us | 890.00 us | 615.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.18% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 153 | 1.05 ms | on_target | 251.00 us | 415.00 us | 383.00 us | 1.95 ms | 849.00 us | 935.00 us | 617.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 65.79% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 77 | 994.00 us | on_target | 266.00 us | 346.00 us | 382.00 us | 2.01 ms | 834.00 us | 1.00 ms | 618.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 75.39% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 116 | 1.05 ms | on_target | 252.00 us | 413.00 us | 380.00 us | 1.95 ms | 848.00 us | 937.00 us | 620.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 78.68% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 157 | 1.01 ms | on_target | 252.00 us | 380.00 us | 380.00 us | 1.99 ms | 848.00 us | 970.00 us | 620.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 55.26% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 70 | 1.05 ms | on_target | 269.00 us | 407.00 us | 378.00 us | 1.95 ms | 831.00 us | 943.00 us | 622.00 us | 4667 | 10 | 10 | 25338 | 9 | 91.28% | 80.15% | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 163 | 1.01 ms | on_target | 253.00 us | 379.00 us | 377.00 us | 1.99 ms | 847.00 us | 971.00 us | 623.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 78.24% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.17 ms | on_target | 262.00 us | 442.00 us | 461.00 us | 1.83 ms | 838.00 us | 908.00 us | 539.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 69.19% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.32 ms | on_target | 262.00 us | 382.00 us | 677.00 us | 1.68 ms | 838.00 us | 968.00 us | 323.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.27% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.09 ms | on_target | 250.00 us | 411.00 us | 429.00 us | 1.91 ms | 850.00 us | 939.00 us | 571.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.26% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.10 ms | on_target | 252.00 us | 460.00 us | 385.00 us | 1.90 ms | 848.00 us | 890.00 us | 615.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.18% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 984.00 us | on_target | 255.00 us | 361.00 us | 367.00 us | 2.02 ms | 845.00 us | 989.00 us | 633.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 61.85% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 980.00 us | on_target | 255.00 us | 388.00 us | 336.00 us | 2.02 ms | 845.00 us | 962.00 us | 664.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 55.05% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.05 ms | on_target | 252.00 us | 413.00 us | 380.00 us | 1.95 ms | 848.00 us | 937.00 us | 620.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 78.68% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.14 ms | on_target | 254.00 us | 396.00 us | 487.00 us | 1.86 ms | 846.00 us | 954.00 us | 513.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.83% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 926.00 us | on_target | 253.00 us | 345.00 us | 327.00 us | 2.07 ms | 847.00 us | 1.00 ms | 673.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 59.63% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.09 ms | on_target | 252.00 us | 349.00 us | 491.00 us | 1.91 ms | 848.00 us | 1.00 ms | 509.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 72.70% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.07 ms | on_target | 253.00 us | 397.00 us | 422.00 us | 1.93 ms | 847.00 us | 953.00 us | 578.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.00% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.04 ms | on_target | 249.00 us | 354.00 us | 436.00 us | 1.96 ms | 851.00 us | 996.00 us | 564.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.07% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.01 ms | on_target | 252.00 us | 380.00 us | 380.00 us | 1.99 ms | 848.00 us | 970.00 us | 620.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 55.26% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.12 ms | on_target | 257.00 us | 415.00 us | 450.00 us | 1.88 ms | 843.00 us | 935.00 us | 550.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.11% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.11 ms | on_target | 250.00 us | 448.00 us | 417.00 us | 1.89 ms | 850.00 us | 902.00 us | 583.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.61% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.34 ms | on_target | 259.00 us | 595.00 us | 484.00 us | 1.66 ms | 841.00 us | 755.00 us | 516.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.40% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 951.00 us | on_target | 257.00 us | 348.00 us | 345.00 us | 2.05 ms | 843.00 us | 1.00 ms | 655.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 82.02% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 984.00 us | on_target | 257.00 us | 338.00 us | 389.00 us | 2.02 ms | 843.00 us | 1.01 ms | 611.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.00% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 1.25 ms | on_target | 596.00 us | 357.00 us | 300.00 us | 1.75 ms | 504.00 us | 993.00 us | 700.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 51.33% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.09 ms | on_target | 253.00 us | 462.00 us | 377.00 us | 1.91 ms | 847.00 us | 888.00 us | 623.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.84% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.34 ms | on_target | 259.00 us | 595.00 us | 484.00 us | 1.66 ms | 841.00 us | 755.00 us | 516.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.40% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 945.00 us | on_target | 257.00 us | 522.00 us | 164.00 us | 2.06 ms | 843.00 us | 828.00 us | 836.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.80% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.06 ms | on_target | 251.00 us | 509.00 us | 301.00 us | 1.94 ms | 849.00 us | 841.00 us | 699.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.74% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 941.00 us | on_target | 260.00 us | 490.00 us | 190.00 us | 2.06 ms | 840.00 us | 860.00 us | 810.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.42% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.01 ms | on_target | 255.00 us | 506.00 us | 251.00 us | 1.99 ms | 845.00 us | 844.00 us | 749.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.90% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 958.00 us | on_target | 252.00 us | 494.00 us | 210.00 us | 2.04 ms | 848.00 us | 856.00 us | 790.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.19% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.09 ms | on_target | 253.00 us | 462.00 us | 377.00 us | 1.91 ms | 847.00 us | 888.00 us | 623.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.84% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.02 ms | on_target | 253.00 us | 484.00 us | 287.00 us | 1.98 ms | 847.00 us | 866.00 us | 713.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 85.01% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 967.00 us | on_target | 258.00 us | 479.00 us | 228.00 us | 2.03 ms | 842.00 us | 871.00 us | 772.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.42% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.10 ms | on_target | 252.00 us | 460.00 us | 385.00 us | 1.90 ms | 848.00 us | 890.00 us | 615.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.18% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.04 ms | on_target | 254.00 us | 449.00 us | 338.00 us | 1.96 ms | 846.00 us | 901.00 us | 662.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 62.42% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 854.00 us | on_target | 255.00 us | 471.00 us | 127.00 us | 2.15 ms | 845.00 us | 879.00 us | 873.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.03% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 943.00 us | on_target | 256.00 us | 456.00 us | 230.00 us | 2.06 ms | 844.00 us | 894.00 us | 770.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.52% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 946.00 us | on_target | 254.00 us | 440.00 us | 251.00 us | 2.05 ms | 846.00 us | 910.00 us | 749.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 54.98% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.15 ms | on_target | 256.00 us | 482.00 us | 413.00 us | 1.85 ms | 844.00 us | 868.00 us | 587.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.20% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.04 ms | on_target | 254.00 us | 470.00 us | 311.00 us | 1.96 ms | 846.00 us | 880.00 us | 689.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.09% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.02 ms | on_target | 252.00 us | 441.00 us | 330.00 us | 1.98 ms | 848.00 us | 909.00 us | 670.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 66.06% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 970.00 us | on_target | 259.00 us | 466.00 us | 244.00 us | 2.03 ms | 841.00 us | 884.00 us | 756.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.37% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 979.00 us | on_target | 257.00 us | 469.00 us | 252.00 us | 2.02 ms | 843.00 us | 881.00 us | 748.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.39% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 932.00 us | on_target | 253.00 us | 463.00 us | 214.00 us | 2.07 ms | 847.00 us | 887.00 us | 786.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.42% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.34 ms | on_target | 259.00 us | 595.00 us | 484.00 us | 1.66 ms | 841.00 us | 755.00 us | 516.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.40% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 945.00 us | on_target | 257.00 us | 522.00 us | 164.00 us | 2.06 ms | 843.00 us | 828.00 us | 836.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.80% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.06 ms | on_target | 251.00 us | 509.00 us | 301.00 us | 1.94 ms | 849.00 us | 841.00 us | 699.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.74% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.01 ms | on_target | 255.00 us | 506.00 us | 251.00 us | 1.99 ms | 845.00 us | 844.00 us | 749.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.90% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 941.00 us | on_target | 260.00 us | 490.00 us | 190.00 us | 2.06 ms | 840.00 us | 860.00 us | 810.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.42% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 958.00 us | on_target | 252.00 us | 494.00 us | 210.00 us | 2.04 ms | 848.00 us | 856.00 us | 790.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.19% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.02 ms | on_target | 253.00 us | 484.00 us | 287.00 us | 1.98 ms | 847.00 us | 866.00 us | 713.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 85.01% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.15 ms | on_target | 256.00 us | 482.00 us | 413.00 us | 1.85 ms | 844.00 us | 868.00 us | 587.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.20% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 979.00 us | on_target | 257.00 us | 469.00 us | 252.00 us | 2.02 ms | 843.00 us | 881.00 us | 748.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.39% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 854.00 us | on_target | 255.00 us | 471.00 us | 127.00 us | 2.15 ms | 845.00 us | 879.00 us | 873.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.03% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.04 ms | on_target | 254.00 us | 470.00 us | 311.00 us | 1.96 ms | 846.00 us | 880.00 us | 689.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.09% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.03 ms | on_target | 251.00 us | 467.00 us | 314.00 us | 1.97 ms | 849.00 us | 883.00 us | 686.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.37% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 932.00 us | on_target | 253.00 us | 463.00 us | 214.00 us | 2.07 ms | 847.00 us | 887.00 us | 786.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.42% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 967.00 us | on_target | 258.00 us | 479.00 us | 228.00 us | 2.03 ms | 842.00 us | 871.00 us | 772.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.42% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.10 ms | on_target | 252.00 us | 460.00 us | 385.00 us | 1.90 ms | 848.00 us | 890.00 us | 615.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.18% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.09 ms | on_target | 253.00 us | 462.00 us | 377.00 us | 1.91 ms | 847.00 us | 888.00 us | 623.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.84% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 943.00 us | on_target | 256.00 us | 456.00 us | 230.00 us | 2.06 ms | 844.00 us | 894.00 us | 770.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.52% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 909.00 us | on_target | 253.00 us | 450.00 us | 205.00 us | 2.09 ms | 847.00 us | 900.00 us | 795.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.70% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 970.00 us | on_target | 259.00 us | 466.00 us | 244.00 us | 2.03 ms | 841.00 us | 884.00 us | 756.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.37% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 922.00 us | on_target | 253.00 us | 433.00 us | 235.00 us | 2.08 ms | 847.00 us | 917.00 us | 765.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 68.08% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

