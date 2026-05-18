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
| estimated_total | 909.84 us | 898.01 us | 1.13 ms | 1.52 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 253.90 us | 248.70 us | 262.12 us | 629.65 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 402.04 us | 392.43 us | 500.23 us | 626.70 us |
| run_length_ccl_scan | 387.40 us | 377.40 us | 481.08 us | 602.17 us |
| run_length_ccl_finalize | 14.33 us | 14.02 us | 19.33 us | 27.77 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 14.33 us | 14.02 us | 19.33 us | 27.77 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 253.90 us | 246.61 us | 434.80 us | 679.78 us |
| roi_decode | 3.70 us | 3.34 us | 7.26 us | 10.07 us |
| roi_prefilter_candidate_decode_total | 257.71 us | 250.47 us | 439.60 us | 683.42 us |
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
| real max | 1.51 ms |
| diagnostic max without single slowest frame | 1.39 ms |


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
| total | 0 | 1.51 ms | 629.00 us | 528.00 us | 357.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 65.54% | 3389 |
| ccl | 38 | 1.39 ms | 260.00 us | 626.00 us | 502.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 81.87% | 7905 |
| roi | 3 | 1.32 ms | 257.00 us | 388.00 us | 679.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 82.47% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.51 ms | 528.00 us | 357.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.39 ms | 626.00 us | 502.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.32 ms | 388.00 us | 679.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.32 ms | 257.00 us | 388.00 us | 679.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 82.47% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 9 | 1.17 ms | 247.00 us | 366.00 us | 561.00 us | 10 | 24264 | 10 | 24264 | 2426 | 3780 | 9 | 95.93% | 82.17% | 1 | 3014 | 17250 | 20.67% | 76.50% | 2.82% |
| 161 | 1.14 ms | 249.00 us | 399.00 us | 490.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 39.59% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 1.09 ms | 252.00 us | 360.00 us | 478.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 73.22% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 121 | 1.16 ms | 250.00 us | 448.00 us | 462.00 us | 12 | 62970 | 8 | 57681 | 7210 | 38640 | 6 | 88.21% | 69.04% | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 20 | 1.13 ms | 245.00 us | 422.00 us | 457.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 71.77% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 117 | 1.13 ms | 254.00 us | 432.00 us | 443.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 72.46% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 13 | 1.04 ms | 248.00 us | 358.00 us | 436.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 63.53% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 160 | 1.07 ms | 246.00 us | 405.00 us | 419.00 us | 9 | 36760 | 8 | 35434 | 4429 | 19440 | 3 | 14.62% | 17.66% | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 150 | 993.00 us | 251.00 us | 347.00 us | 395.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 73.92% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 130 | 991.00 us | 252.00 us | 368.00 us | 370.00 us | 9 | 43921 | 9 | 43921 | 4880 | 26565 | 6 | 81.18% | 62.16% | 3 | 3807 | 15991 | 27.62% | 68.76% | 3.61% |
| 77 | 958.00 us | 247.00 us | 345.00 us | 365.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 75.06% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 679.00 us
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
- roi_time: 679.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 163.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.00% | 31.60% |
| 2 | 135.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 19.88% | 25.59% |
| 3 | 46.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.77% | 7.12% |
| 4 | 41.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 6.03% | 5.21% |
| 5 | 35.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.15% | 5.47% |
| 6 | 26.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.82% | 4.01% |
| 7 | 24.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.53% | 4.05% |
| 8 | 24.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.53% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 28.16 ms | 82.08% | 367 | 6.14 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 34.30 ms | 25.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.87 ms | 64.46% | 72 | 2.13 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 6.00 ms | 44.00 us | 7 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 902.00 us | 71.19% | 2 | 365.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.27 ms | 158.00 us | 5 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 192.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.58% | 0.58% |
| 2 | 171.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.51% | 1.10% |
| 3 | 163.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.49% | 1.59% |
| 4 | 156.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.47% | 2.07% |
| 5 | 145.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.44% | 2.51% |
| 6 | 135.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.41% | 2.92% |
| 7 | 130.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.39% | 3.31% |
| 8 | 119.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.36% | 3.67% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.32 ms | 679.00 us | 560.00 us | 82.47% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 9 | 1.17 ms | 561.00 us | 461.00 us | 82.17% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |
| 3 | 38 | 1.39 ms | 502.00 us | 411.00 us | 81.87% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 199 | 1.09 ms | 478.00 us | 350.00 us | 73.22% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 5 | 49 | 1.16 ms | 434.00 us | 348.00 us | 80.18% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 6 | 27 | 1.16 ms | 420.00 us | 329.00 us | 78.33% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 20 | 1.13 ms | 457.00 us | 328.00 us | 71.77% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 8 | 117 | 1.13 ms | 443.00 us | 321.00 us | 72.46% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 116 | 1.08 ms | 398.00 us | 320.00 us | 80.40% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 121 | 1.16 ms | 462.00 us | 319.00 us | 69.04% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 11 | 163 | 1.01 ms | 378.00 us | 297.00 us | 78.57% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 150 | 993.00 us | 395.00 us | 292.00 us | 73.92% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 560.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 9 | 461.00 us | 9 | 23278 | 9 | 0 | 0 | small |
| 3 | 38 | 411.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 199 | 350.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 5 | 49 | 348.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 6 | 27 | 329.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 20 | 328.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 8 | 117 | 321.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.74 ms | 83.00 us | 32.00 us | 198.00 us |
| 4-7 | 125 | 672 | 1751330 | 20.86 ms | 166.00 us | 31.00 us | 321.00 us |
| 8-11 | 29 | 259 | 639834 | 8.00 ms | 276.00 us | 30.00 us | 560.00 us |
| 12+ | 1 | 12 | 26041 | 329.00 us | 329.00 us | 27.00 us | 329.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 13.81 us | 12.00 us | 25.00 us | 85.00 us | 14.61 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 13.71 us | 12.00 us | 25.00 us | 84.00 us | 14.50 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.36 us | 12.00 us | 22.00 us | 95.00 us | 14.14 ms |
| quad_filter | 2.03 us | 2.00 us | 4.00 us | 11.00 us | 2.15 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.3100 |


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
| 0 | 1.51 ms | on_target | 629.00 us | 528.00 us | 357.00 us | 1.49 ms | 471.00 us | 822.00 us | 643.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 65.54% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 38 | 1.39 ms | on_target | 260.00 us | 626.00 us | 502.00 us | 1.61 ms | 840.00 us | 724.00 us | 498.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.87% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 1.32 ms | on_target | 257.00 us | 388.00 us | 679.00 us | 1.68 ms | 843.00 us | 962.00 us | 321.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.47% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 7 | 1.23 ms | on_target | 378.00 us | 472.00 us | 382.00 us | 1.77 ms | 722.00 us | 878.00 us | 618.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 75.13% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 9 | 1.17 ms | on_target | 247.00 us | 366.00 us | 561.00 us | 1.83 ms | 853.00 us | 984.00 us | 439.00 us | 3014 | 10 | 10 | 24264 | 9 | 95.93% | 82.17% | 1 | 0 | 17250 | 3566 | 13197 | 487 | 16419 | 14290 | 14290 | 0 | 0 | 606 | 552 |
| 49 | 1.16 ms | on_target | 261.00 us | 467.00 us | 434.00 us | 1.84 ms | 839.00 us | 883.00 us | 566.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.18% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 121 | 1.16 ms | on_target | 250.00 us | 448.00 us | 462.00 us | 1.84 ms | 850.00 us | 902.00 us | 538.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 69.04% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 27 | 1.16 ms | on_target | 245.00 us | 490.00 us | 420.00 us | 1.84 ms | 855.00 us | 860.00 us | 580.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.33% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 161 | 1.14 ms | on_target | 249.00 us | 399.00 us | 490.00 us | 1.86 ms | 851.00 us | 951.00 us | 510.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.59% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 117 | 1.13 ms | on_target | 254.00 us | 432.00 us | 443.00 us | 1.87 ms | 846.00 us | 918.00 us | 557.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.46% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 20 | 1.13 ms | on_target | 245.00 us | 422.00 us | 457.00 us | 1.87 ms | 855.00 us | 928.00 us | 543.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.77% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 124 | 1.10 ms | on_target | 245.00 us | 466.00 us | 386.00 us | 1.90 ms | 855.00 us | 884.00 us | 614.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.65% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.10 ms | on_target | 246.00 us | 469.00 us | 381.00 us | 1.90 ms | 854.00 us | 881.00 us | 619.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.33% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 199 | 1.09 ms | on_target | 252.00 us | 360.00 us | 478.00 us | 1.91 ms | 848.00 us | 990.00 us | 522.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.22% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 34 | 1.09 ms | on_target | 263.00 us | 495.00 us | 332.00 us | 1.91 ms | 837.00 us | 855.00 us | 668.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.15% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 116 | 1.08 ms | on_target | 253.00 us | 432.00 us | 398.00 us | 1.92 ms | 847.00 us | 918.00 us | 602.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 80.40% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 36 | 1.08 ms | on_target | 258.00 us | 504.00 us | 320.00 us | 1.92 ms | 842.00 us | 846.00 us | 680.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.75% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 45 | 1.07 ms | on_target | 255.00 us | 459.00 us | 359.00 us | 1.93 ms | 845.00 us | 891.00 us | 641.00 us | 4728 | 11 | 11 | 24303 | 8 | 84.24% | 74.09% | 3 | 1 | 19890 | 5250 | 14131 | 509 | 19074 | 15215 | 15215 | 0 | 0 | 575 | 522 |
| 160 | 1.07 ms | on_target | 246.00 us | 405.00 us | 419.00 us | 1.93 ms | 854.00 us | 945.00 us | 581.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.66% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 28 | 1.07 ms | on_target | 246.00 us | 519.00 us | 301.00 us | 1.93 ms | 854.00 us | 831.00 us | 699.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.74% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.51 ms | on_target | 629.00 us | 528.00 us | 357.00 us | 1.49 ms | 471.00 us | 822.00 us | 643.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 65.54% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 7 | 1.23 ms | on_target | 378.00 us | 472.00 us | 382.00 us | 1.77 ms | 722.00 us | 878.00 us | 618.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 75.13% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 8 | 950.00 us | on_target | 367.00 us | 445.00 us | 137.00 us | 2.05 ms | 733.00 us | 905.00 us | 863.00 us | 2813 | 5 | 5 | 8815 | 4 | 88.39% | 74.45% | 1 | 0 | 16706 | 3285 | 12986 | 435 | 15878 | 13938 | 13938 | 0 | 0 | 517 | 472 |
| 1 | 925.00 us | on_target | 264.00 us | 405.00 us | 254.00 us | 2.08 ms | 836.00 us | 945.00 us | 746.00 us | 3159 | 8 | 8 | 17073 | 5 | 72.22% | 66.92% | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |
| 46 | 960.00 us | on_target | 264.00 us | 453.00 us | 242.00 us | 2.04 ms | 836.00 us | 897.00 us | 758.00 us | 4640 | 7 | 7 | 16349 | 5 | 85.69% | 76.44% | 2 | 0 | 19906 | 5183 | 14196 | 527 | 19106 | 15316 | 15316 | 0 | 0 | 593 | 543 |
| 34 | 1.09 ms | on_target | 263.00 us | 495.00 us | 332.00 us | 1.91 ms | 837.00 us | 855.00 us | 668.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.15% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 61 | 940.00 us | on_target | 263.00 us | 430.00 us | 246.00 us | 2.06 ms | 837.00 us | 920.00 us | 754.00 us | 4614 | 7 | 7 | 17614 | 5 | 80.68% | 72.76% | 2 | 1 | 18053 | 5138 | 12427 | 488 | 17245 | 13484 | 13484 | 0 | 0 | 569 | 524 |
| 100 | 869.00 us | on_target | 262.00 us | 318.00 us | 288.00 us | 2.13 ms | 838.00 us | 1.03 ms | 712.00 us | 2943 | 9 | 9 | 21929 | 7 | 72.91% | 70.48% | 2 | 2 | 13495 | 3361 | 9750 | 384 | 12675 | 10599 | 10599 | 0 | 0 | 465 | 418 |
| 105 | 946.00 us | on_target | 262.00 us | 380.00 us | 304.00 us | 2.05 ms | 838.00 us | 970.00 us | 696.00 us | 4147 | 9 | 9 | 23315 | 6 | 59.53% | 60.52% | 3 | 1 | 15906 | 4658 | 10790 | 458 | 15081 | 11793 | 11793 | 0 | 0 | 545 | 511 |
| 115 | 974.00 us | on_target | 262.00 us | 439.00 us | 272.00 us | 2.03 ms | 838.00 us | 911.00 us | 728.00 us | 5110 | 6 | 6 | 24125 | 4 | 73.28% | 68.75% | 2 | 2 | 19216 | 5677 | 13005 | 534 | 18392 | 14145 | 14145 | 0 | 0 | 606 | 567 |
| 44 | 970.00 us | on_target | 261.00 us | 432.00 us | 276.00 us | 2.03 ms | 839.00 us | 918.00 us | 724.00 us | 4328 | 7 | 7 | 18036 | 7 | 100.00% | 85.86% | 0 | 0 | 18720 | 4818 | 13443 | 459 | 17903 | 14431 | 14431 | 0 | 0 | 529 | 490 |
| 49 | 1.16 ms | on_target | 261.00 us | 467.00 us | 434.00 us | 1.84 ms | 839.00 us | 883.00 us | 566.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.18% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 57 | 914.00 us | on_target | 261.00 us | 421.00 us | 231.00 us | 2.09 ms | 839.00 us | 929.00 us | 769.00 us | 4514 | 7 | 7 | 16769 | 5 | 80.68% | 71.86% | 2 | 1 | 17871 | 5013 | 12373 | 485 | 17077 | 13419 | 13419 | 0 | 0 | 561 | 499 |
| 31 | 992.00 us | on_target | 260.00 us | 513.00 us | 218.00 us | 2.01 ms | 840.00 us | 837.00 us | 782.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.06% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 38 | 1.39 ms | on_target | 260.00 us | 626.00 us | 502.00 us | 1.61 ms | 840.00 us | 724.00 us | 498.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.87% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 85 | 717.00 us | on_target | 260.00 us | 337.00 us | 118.00 us | 2.28 ms | 840.00 us | 1.01 ms | 882.00 us | 3379 | 4 | 4 | 9494 | 2 | 47.33% | 55.08% | 2 | 2 | 13842 | 3897 | 9493 | 452 | 13032 | 10497 | 10497 | 0 | 0 | 552 | 518 |
| 37 | 1.06 ms | on_target | 259.00 us | 530.00 us | 268.00 us | 1.94 ms | 841.00 us | 820.00 us | 732.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 73.50% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 40 | 996.00 us | on_target | 259.00 us | 500.00 us | 237.00 us | 2.00 ms | 841.00 us | 850.00 us | 763.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.35% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 36 | 1.08 ms | on_target | 258.00 us | 504.00 us | 320.00 us | 1.92 ms | 842.00 us | 846.00 us | 680.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.75% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 39 | 976.00 us | on_target | 258.00 us | 547.00 us | 170.00 us | 2.02 ms | 842.00 us | 803.00 us | 830.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.94% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.39 ms | on_target | 260.00 us | 626.00 us | 502.00 us | 1.61 ms | 840.00 us | 724.00 us | 498.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.87% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 976.00 us | on_target | 258.00 us | 547.00 us | 170.00 us | 2.02 ms | 842.00 us | 803.00 us | 830.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.94% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 37 | 1.06 ms | on_target | 259.00 us | 530.00 us | 268.00 us | 1.94 ms | 841.00 us | 820.00 us | 732.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 73.50% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 0 | 1.51 ms | on_target | 629.00 us | 528.00 us | 357.00 us | 1.49 ms | 471.00 us | 822.00 us | 643.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 65.54% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 28 | 1.07 ms | on_target | 246.00 us | 519.00 us | 301.00 us | 1.93 ms | 854.00 us | 831.00 us | 699.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.74% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 31 | 992.00 us | on_target | 260.00 us | 513.00 us | 218.00 us | 2.01 ms | 840.00 us | 837.00 us | 782.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.06% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 35 | 1.03 ms | on_target | 257.00 us | 512.00 us | 265.00 us | 1.97 ms | 843.00 us | 838.00 us | 735.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.84% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 36 | 1.08 ms | on_target | 258.00 us | 504.00 us | 320.00 us | 1.92 ms | 842.00 us | 846.00 us | 680.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.75% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 32 | 901.00 us | on_target | 256.00 us | 503.00 us | 141.00 us | 2.10 ms | 844.00 us | 847.00 us | 859.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.10% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 40 | 996.00 us | on_target | 259.00 us | 500.00 us | 237.00 us | 2.00 ms | 841.00 us | 850.00 us | 763.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.35% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 33 | 982.00 us | on_target | 256.00 us | 499.00 us | 225.00 us | 2.02 ms | 844.00 us | 851.00 us | 775.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.66% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 29 | 936.00 us | on_target | 245.00 us | 496.00 us | 194.00 us | 2.06 ms | 855.00 us | 854.00 us | 806.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.35% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 30 | 1.02 ms | on_target | 246.00 us | 495.00 us | 282.00 us | 1.98 ms | 854.00 us | 855.00 us | 718.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.75% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 34 | 1.09 ms | on_target | 263.00 us | 495.00 us | 332.00 us | 1.91 ms | 837.00 us | 855.00 us | 668.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.15% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 27 | 1.16 ms | on_target | 245.00 us | 490.00 us | 420.00 us | 1.84 ms | 855.00 us | 860.00 us | 580.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.33% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 50 | 938.00 us | on_target | 255.00 us | 478.00 us | 204.00 us | 2.06 ms | 845.00 us | 872.00 us | 796.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 70.58% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 53 | 987.00 us | on_target | 256.00 us | 478.00 us | 251.00 us | 2.01 ms | 844.00 us | 872.00 us | 749.00 us | 5421 | 8 | 8 | 16169 | 7 | 90.36% | 79.28% | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 7 | 1.23 ms | on_target | 378.00 us | 472.00 us | 382.00 us | 1.77 ms | 722.00 us | 878.00 us | 618.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 75.13% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 111 | 975.00 us | on_target | 256.00 us | 471.00 us | 246.00 us | 2.02 ms | 844.00 us | 879.00 us | 754.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 67.88% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |
| 41 | 867.00 us | on_target | 256.00 us | 469.00 us | 140.00 us | 2.13 ms | 844.00 us | 881.00 us | 860.00 us | 5428 | 5 | 5 | 8385 | 5 | 100.00% | 84.28% | 0 | 0 | 20105 | 5976 | 13624 | 505 | 19281 | 14713 | 14713 | 0 | 0 | 584 | 548 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.32 ms | on_target | 257.00 us | 388.00 us | 679.00 us | 1.68 ms | 843.00 us | 962.00 us | 321.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.47% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 9 | 1.17 ms | on_target | 247.00 us | 366.00 us | 561.00 us | 1.83 ms | 853.00 us | 984.00 us | 439.00 us | 3014 | 10 | 10 | 24264 | 9 | 95.93% | 82.17% | 1 | 0 | 17250 | 3566 | 13197 | 487 | 16419 | 14290 | 14290 | 0 | 0 | 606 | 552 |
| 38 | 1.39 ms | on_target | 260.00 us | 626.00 us | 502.00 us | 1.61 ms | 840.00 us | 724.00 us | 498.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.87% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 161 | 1.14 ms | on_target | 249.00 us | 399.00 us | 490.00 us | 1.86 ms | 851.00 us | 951.00 us | 510.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.59% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 1.09 ms | on_target | 252.00 us | 360.00 us | 478.00 us | 1.91 ms | 848.00 us | 990.00 us | 522.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.22% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 121 | 1.16 ms | on_target | 250.00 us | 448.00 us | 462.00 us | 1.84 ms | 850.00 us | 902.00 us | 538.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 69.04% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 1.13 ms | on_target | 245.00 us | 422.00 us | 457.00 us | 1.87 ms | 855.00 us | 928.00 us | 543.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.77% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 117 | 1.13 ms | on_target | 254.00 us | 432.00 us | 443.00 us | 1.87 ms | 846.00 us | 918.00 us | 557.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.46% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 13 | 1.04 ms | on_target | 248.00 us | 358.00 us | 436.00 us | 1.96 ms | 852.00 us | 992.00 us | 564.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.53% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 49 | 1.16 ms | on_target | 261.00 us | 467.00 us | 434.00 us | 1.84 ms | 839.00 us | 883.00 us | 566.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.18% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 1.16 ms | on_target | 245.00 us | 490.00 us | 420.00 us | 1.84 ms | 855.00 us | 860.00 us | 580.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.33% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 160 | 1.07 ms | on_target | 246.00 us | 405.00 us | 419.00 us | 1.93 ms | 854.00 us | 945.00 us | 581.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.66% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 116 | 1.08 ms | on_target | 253.00 us | 432.00 us | 398.00 us | 1.92 ms | 847.00 us | 918.00 us | 602.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 80.40% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 150 | 993.00 us | on_target | 251.00 us | 347.00 us | 395.00 us | 2.01 ms | 849.00 us | 1.00 ms | 605.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.92% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 1.06 ms | on_target | 246.00 us | 423.00 us | 388.00 us | 1.94 ms | 854.00 us | 927.00 us | 612.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 65.97% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 124 | 1.10 ms | on_target | 245.00 us | 466.00 us | 386.00 us | 1.90 ms | 855.00 us | 884.00 us | 614.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.65% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 7 | 1.23 ms | on_target | 378.00 us | 472.00 us | 382.00 us | 1.77 ms | 722.00 us | 878.00 us | 618.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 75.13% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 157 | 1.01 ms | on_target | 247.00 us | 386.00 us | 382.00 us | 1.99 ms | 853.00 us | 964.00 us | 618.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 57.06% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 169 | 1.10 ms | on_target | 246.00 us | 469.00 us | 381.00 us | 1.90 ms | 854.00 us | 881.00 us | 619.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.33% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 163 | 1.01 ms | on_target | 246.00 us | 385.00 us | 378.00 us | 1.99 ms | 854.00 us | 965.00 us | 622.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 78.57% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.16 ms | on_target | 250.00 us | 448.00 us | 462.00 us | 1.84 ms | 850.00 us | 902.00 us | 538.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 69.04% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.32 ms | on_target | 257.00 us | 388.00 us | 679.00 us | 1.68 ms | 843.00 us | 962.00 us | 321.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.47% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.13 ms | on_target | 254.00 us | 432.00 us | 443.00 us | 1.87 ms | 846.00 us | 918.00 us | 557.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.46% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.10 ms | on_target | 245.00 us | 466.00 us | 386.00 us | 1.90 ms | 855.00 us | 884.00 us | 614.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.65% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 991.00 us | on_target | 252.00 us | 368.00 us | 370.00 us | 2.01 ms | 848.00 us | 982.00 us | 630.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.16% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 985.00 us | on_target | 252.00 us | 395.00 us | 337.00 us | 2.02 ms | 848.00 us | 955.00 us | 663.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 55.19% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.08 ms | on_target | 253.00 us | 432.00 us | 398.00 us | 1.92 ms | 847.00 us | 918.00 us | 602.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 80.40% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.14 ms | on_target | 249.00 us | 399.00 us | 490.00 us | 1.86 ms | 851.00 us | 951.00 us | 510.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.59% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 925.00 us | on_target | 247.00 us | 352.00 us | 325.00 us | 2.08 ms | 853.00 us | 998.00 us | 675.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 60.92% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.09 ms | on_target | 252.00 us | 360.00 us | 478.00 us | 1.91 ms | 848.00 us | 990.00 us | 522.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.22% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.07 ms | on_target | 246.00 us | 405.00 us | 419.00 us | 1.93 ms | 854.00 us | 945.00 us | 581.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.66% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.04 ms | on_target | 248.00 us | 358.00 us | 436.00 us | 1.96 ms | 852.00 us | 992.00 us | 564.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.53% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.01 ms | on_target | 247.00 us | 386.00 us | 382.00 us | 1.99 ms | 853.00 us | 964.00 us | 618.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 57.06% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.13 ms | on_target | 245.00 us | 422.00 us | 457.00 us | 1.87 ms | 855.00 us | 928.00 us | 543.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.77% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.16 ms | on_target | 261.00 us | 467.00 us | 434.00 us | 1.84 ms | 839.00 us | 883.00 us | 566.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.18% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.39 ms | on_target | 260.00 us | 626.00 us | 502.00 us | 1.61 ms | 840.00 us | 724.00 us | 498.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.87% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 1.23 ms | on_target | 378.00 us | 472.00 us | 382.00 us | 1.77 ms | 722.00 us | 878.00 us | 618.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 75.13% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 993.00 us | on_target | 251.00 us | 347.00 us | 395.00 us | 2.01 ms | 849.00 us | 1.00 ms | 605.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.92% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 896.00 us | on_target | 245.00 us | 353.00 us | 297.00 us | 2.10 ms | 855.00 us | 997.00 us | 703.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 50.84% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.10 ms | on_target | 246.00 us | 469.00 us | 381.00 us | 1.90 ms | 854.00 us | 881.00 us | 619.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.33% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.39 ms | on_target | 260.00 us | 626.00 us | 502.00 us | 1.61 ms | 840.00 us | 724.00 us | 498.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.87% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 976.00 us | on_target | 258.00 us | 547.00 us | 170.00 us | 2.02 ms | 842.00 us | 803.00 us | 830.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.94% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.07 ms | on_target | 246.00 us | 519.00 us | 301.00 us | 1.93 ms | 854.00 us | 831.00 us | 699.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.74% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 936.00 us | on_target | 245.00 us | 496.00 us | 194.00 us | 2.06 ms | 855.00 us | 854.00 us | 806.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.35% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.06 ms | on_target | 259.00 us | 530.00 us | 268.00 us | 1.94 ms | 841.00 us | 820.00 us | 732.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 73.50% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 992.00 us | on_target | 260.00 us | 513.00 us | 218.00 us | 2.01 ms | 840.00 us | 837.00 us | 782.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.06% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.10 ms | on_target | 246.00 us | 469.00 us | 381.00 us | 1.90 ms | 854.00 us | 881.00 us | 619.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.33% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.02 ms | on_target | 246.00 us | 495.00 us | 282.00 us | 1.98 ms | 854.00 us | 855.00 us | 718.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.75% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 996.00 us | on_target | 259.00 us | 500.00 us | 237.00 us | 2.00 ms | 841.00 us | 850.00 us | 763.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.35% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.10 ms | on_target | 245.00 us | 466.00 us | 386.00 us | 1.90 ms | 855.00 us | 884.00 us | 614.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.65% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.04 ms | on_target | 246.00 us | 453.00 us | 340.00 us | 1.96 ms | 854.00 us | 897.00 us | 660.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 62.05% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 901.00 us | on_target | 256.00 us | 503.00 us | 141.00 us | 2.10 ms | 844.00 us | 847.00 us | 859.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.10% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 945.00 us | on_target | 252.00 us | 461.00 us | 231.00 us | 2.06 ms | 848.00 us | 889.00 us | 769.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.27% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 948.00 us | on_target | 246.00 us | 447.00 us | 253.00 us | 2.05 ms | 854.00 us | 903.00 us | 747.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 52.56% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.16 ms | on_target | 245.00 us | 490.00 us | 420.00 us | 1.84 ms | 855.00 us | 860.00 us | 580.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.33% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.08 ms | on_target | 258.00 us | 504.00 us | 320.00 us | 1.92 ms | 842.00 us | 846.00 us | 680.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.75% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.02 ms | on_target | 247.00 us | 443.00 us | 333.00 us | 1.98 ms | 853.00 us | 907.00 us | 667.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 66.96% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 949.00 us | on_target | 248.00 us | 463.00 us | 237.00 us | 2.05 ms | 852.00 us | 887.00 us | 763.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 83.12% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 1.03 ms | on_target | 257.00 us | 512.00 us | 265.00 us | 1.97 ms | 843.00 us | 838.00 us | 735.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.84% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 982.00 us | on_target | 256.00 us | 499.00 us | 225.00 us | 2.02 ms | 844.00 us | 851.00 us | 775.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.66% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.39 ms | on_target | 260.00 us | 626.00 us | 502.00 us | 1.61 ms | 840.00 us | 724.00 us | 498.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.87% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 976.00 us | on_target | 258.00 us | 547.00 us | 170.00 us | 2.02 ms | 842.00 us | 803.00 us | 830.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.94% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.07 ms | on_target | 246.00 us | 519.00 us | 301.00 us | 1.93 ms | 854.00 us | 831.00 us | 699.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.74% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.06 ms | on_target | 259.00 us | 530.00 us | 268.00 us | 1.94 ms | 841.00 us | 820.00 us | 732.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 73.50% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 936.00 us | on_target | 245.00 us | 496.00 us | 194.00 us | 2.06 ms | 855.00 us | 854.00 us | 806.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.35% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 992.00 us | on_target | 260.00 us | 513.00 us | 218.00 us | 2.01 ms | 840.00 us | 837.00 us | 782.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 77.06% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.02 ms | on_target | 246.00 us | 495.00 us | 282.00 us | 1.98 ms | 854.00 us | 855.00 us | 718.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.75% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.16 ms | on_target | 245.00 us | 490.00 us | 420.00 us | 1.84 ms | 855.00 us | 860.00 us | 580.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.33% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 1.03 ms | on_target | 257.00 us | 512.00 us | 265.00 us | 1.97 ms | 843.00 us | 838.00 us | 735.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.84% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 901.00 us | on_target | 256.00 us | 503.00 us | 141.00 us | 2.10 ms | 844.00 us | 847.00 us | 859.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.10% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.08 ms | on_target | 258.00 us | 504.00 us | 320.00 us | 1.92 ms | 842.00 us | 846.00 us | 680.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.75% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.09 ms | on_target | 263.00 us | 495.00 us | 332.00 us | 1.91 ms | 837.00 us | 855.00 us | 668.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.15% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 982.00 us | on_target | 256.00 us | 499.00 us | 225.00 us | 2.02 ms | 844.00 us | 851.00 us | 775.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.66% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 996.00 us | on_target | 259.00 us | 500.00 us | 237.00 us | 2.00 ms | 841.00 us | 850.00 us | 763.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.35% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.10 ms | on_target | 245.00 us | 466.00 us | 386.00 us | 1.90 ms | 855.00 us | 884.00 us | 614.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.65% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.10 ms | on_target | 246.00 us | 469.00 us | 381.00 us | 1.90 ms | 854.00 us | 881.00 us | 619.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.33% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 945.00 us | on_target | 252.00 us | 461.00 us | 231.00 us | 2.06 ms | 848.00 us | 889.00 us | 769.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.27% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 938.00 us | on_target | 255.00 us | 478.00 us | 204.00 us | 2.06 ms | 845.00 us | 872.00 us | 796.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 70.58% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 949.00 us | on_target | 248.00 us | 463.00 us | 237.00 us | 2.05 ms | 852.00 us | 887.00 us | 763.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 83.12% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 975.00 us | on_target | 256.00 us | 471.00 us | 246.00 us | 2.02 ms | 844.00 us | 879.00 us | 754.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 67.88% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

