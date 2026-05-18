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
| estimated_total | 937.13 us | 916.38 us | 1.18 ms | 1.57 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 268.88 us | 263.13 us | 305.23 us | 660.78 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 406.66 us | 392.22 us | 516.70 us | 798.49 us |
| run_length_ccl_scan | 390.80 us | 376.86 us | 494.88 us | 764.96 us |
| run_length_ccl_finalize | 15.49 us | 15.12 us | 20.95 us | 33.16 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 15.49 us | 15.12 us | 20.95 us | 33.16 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 261.60 us | 250.48 us | 445.41 us | 839.67 us |
| roi_decode | 3.90 us | 3.42 us | 7.86 us | 17.47 us |
| roi_prefilter_candidate_decode_total | 265.63 us | 255.95 us | 450.02 us | 847.57 us |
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
| real max | 1.57 ms |
| diagnostic max without single slowest frame | 1.48 ms |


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
| total | 38 | 1.57 ms | 264.00 us | 798.00 us | 504.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 81.54% | 7905 |
| ccl | 38 | 1.57 ms | 264.00 us | 798.00 us | 504.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 81.54% | 7905 |
| roi | 157 | 1.47 ms | 253.00 us | 377.00 us | 839.00 us | 16723 | 29.73% | 67.46% | 2.79% | 12 | 34474 | 12 | 34474 | 11520 | 7 | 65.89% | 80.21% | 4482 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.57 ms | 798.00 us | 504.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.57 ms | 798.00 us | 504.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 157 | 1.47 ms | 377.00 us | 839.00 us | 16723 | 4973 | 11282 | 468 | 29.73% | 67.46% | 2.79% | 12 | 34474 | 12 | 34474 | 11520 | 5 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 157 | 1.47 ms | 253.00 us | 377.00 us | 839.00 us | 12 | 34474 | 12 | 34474 | 2872 | 11520 | 7 | 65.89% | 80.21% | 5 | 4482 | 16723 | 29.73% | 67.46% | 2.79% |
| 3 | 1.33 ms | 263.00 us | 385.00 us | 679.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 82.47% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 1.17 ms | 254.00 us | 393.00 us | 526.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 42.20% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 1.08 ms | 253.00 us | 353.00 us | 476.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 73.10% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 20 | 1.18 ms | 263.00 us | 442.00 us | 473.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 71.45% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 121 | 1.16 ms | 255.00 us | 447.00 us | 461.00 us | 12 | 62970 | 8 | 57681 | 7210 | 38640 | 6 | 88.21% | 68.76% | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 117 | 1.15 ms | 265.00 us | 429.00 us | 452.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 72.12% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 10 | 1.10 ms | 262.00 us | 390.00 us | 448.00 us | 9 | 24033 | 9 | 24033 | 2670 | 6804 | 7 | 67.44% | 70.98% | 2 | 3236 | 17833 | 21.49% | 75.38% | 3.11% |
| 13 | 1.05 ms | 257.00 us | 351.00 us | 442.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 63.57% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 160 | 1.11 ms | 274.00 us | 407.00 us | 428.00 us | 9 | 36760 | 8 | 35434 | 4429 | 19440 | 3 | 14.62% | 17.52% | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 150 | 985.00 us | 256.00 us | 339.00 us | 389.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 73.26% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 130 | 1.04 ms | 272.00 us | 381.00 us | 388.00 us | 9 | 43921 | 9 | 43921 | 4880 | 26565 | 6 | 81.18% | 62.37% | 3 | 3807 | 15991 | 27.62% | 68.76% | 3.61% |
| 77 | 996.00 us | 264.00 us | 346.00 us | 385.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 76.36% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |
| 163 | 1.01 ms | 254.00 us | 375.00 us | 383.00 us | 10 | 28709 | 10 | 28709 | 2870 | 7242 | 9 | 92.00% | 76.76% | 1 | 4382 | 16354 | 30.24% | 66.46% | 3.28% |
| 151 | 924.00 us | 251.00 us | 331.00 us | 341.00 us | 12 | 26367 | 12 | 26367 | 2197 | 3905 | 8 | 55.85% | 52.19% | 4 | 3166 | 14787 | 24.94% | 71.56% | 3.48% |


## Worst ROI Frame Area Breakdown

- frame: 157
- roi_time: 839.00 us
- merged_rois: 12
- merged_roi_area: 34474
- largest_roi_area: 11520

| Rank | ROI Area | Share |
| ---: | ---: | ---: |
| 1 | 11520 | 33.41% |
| 2 | 3408 | 9.88% |
| 3 | 2961 | 8.58% |
| 4 | 2850 | 8.26% |
| 5 | 2656 | 7.70% |
| 6 | 2124 | 6.16% |
| 7 | 1794 | 5.20% |
| 8 | 1596 | 4.62% |


## Worst ROI Frame Timing Breakdown

- frame: 157
- roi_time: 839.00 us
- merged_rois: 12
- merged_roi_area: 34474

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 480.00 us | 1320 | 428 | 32.42% | 75 | 438 | 0 | 24 | 0 | 57.21% | 3.82% |
| 2 | 58.00 us | 11520 | 2893 | 25.11% | 625 | 2689 | 2 | 94 | 0 | 6.91% | 33.41% |
| 3 | 40.00 us | 2850 | 767 | 26.91% | 193 | 757 | 2 | 55 | 0 | 4.76% | 8.26% |
| 4 | 27.00 us | 2124 | 755 | 35.54% | 173 | 538 | 0 | 59 | 0 | 3.21% | 6.16% |
| 5 | 25.00 us | 2656 | 612 | 23.04% | 119 | 728 | 0 | 32 | 1 | 2.97% | 7.70% |
| 6 | 24.00 us | 1794 | 370 | 20.62% | 102 | 417 | 2 | 44 | 0 | 2.86% | 5.20% |
| 7 | 23.00 us | 3408 | 1161 | 34.06% | 222 | 752 | 0 | 71 | 1 | 2.74% | 9.88% |
| 8 | 23.00 us | 1596 | 502 | 31.45% | 106 | 530 | 0 | 28 | 0 | 2.74% | 4.62% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 29.18 ms | 82.26% | 367 | 6.29 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 35.48 ms | 26.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.98 ms | 64.65% | 72 | 2.17 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 6.15 ms | 45.00 us | 8 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 924.00 us | 71.13% | 2 | 375.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.30 ms | 162.00 us | 6 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 480.00 us | 1320 | 428 | 32.42% | 75 | 438 | 0 | 24 | 1.40% | 1.40% |
| 2 | 196.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 1.98% |
| 3 | 169.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.49% | 2.47% |
| 4 | 163.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.47% | 2.95% |
| 5 | 159.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.46% | 3.42% |
| 6 | 149.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.43% | 3.86% |
| 7 | 142.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.41% | 4.27% |
| 8 | 137.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 4.67% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 157 | 1.47 ms | 839.00 us | 673.00 us | 80.21% | 22716 | 65.89% | 7 | 12 | 34474 | 5 |
| 2 | 3 | 1.33 ms | 679.00 us | 560.00 us | 82.47% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 3 | 38 | 1.57 ms | 504.00 us | 411.00 us | 81.54% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 19 | 1.29 ms | 445.00 us | 349.00 us | 78.42% | 24975 | 93.10% | 7 | 9 | 26825 | 2 |
| 5 | 199 | 1.08 ms | 476.00 us | 348.00 us | 73.10% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 6 | 49 | 1.16 ms | 429.00 us | 344.00 us | 80.18% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 7 | 20 | 1.18 ms | 473.00 us | 338.00 us | 71.45% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 8 | 117 | 1.15 ms | 452.00 us | 326.00 us | 72.12% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 27 | 1.17 ms | 409.00 us | 320.00 us | 78.23% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 10 | 116 | 1.10 ms | 397.00 us | 319.00 us | 80.35% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 10 | 1.10 ms | 448.00 us | 318.00 us | 70.98% | 16209 | 67.44% | 7 | 9 | 24033 | 2 |
| 12 | 121 | 1.16 ms | 461.00 us | 317.00 us | 68.76% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 157 | 673.00 us | 7 | 22716 | 6 | 1 | 0 | small |
| 2 | 3 | 560.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 3 | 38 | 411.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 19 | 349.00 us | 7 | 24975 | 4 | 3 | 0 | small |
| 5 | 199 | 348.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 6 | 49 | 344.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 7 | 20 | 338.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 8 | 117 | 326.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.85 ms | 85.00 us | 33.00 us | 203.00 us |
| 4-7 | 125 | 672 | 1751330 | 22.02 ms | 176.00 us | 32.00 us | 673.00 us |
| 8-11 | 29 | 259 | 639834 | 7.89 ms | 272.00 us | 30.00 us | 560.00 us |
| 12+ | 1 | 12 | 26041 | 320.00 us | 320.00 us | 26.00 us | 320.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 14.17 us | 13.00 us | 25.00 us | 87.00 us | 14.99 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 14.05 us | 13.00 us | 25.00 us | 87.00 us | 14.86 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 14.30 us | 12.00 us | 24.00 us | 470.00 us | 15.13 ms |
| quad_filter | 1.81 us | 2.00 us | 3.00 us | 11.00 us | 1.92 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2589 |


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
| 38 | 1.57 ms | on_target | 264.00 us | 798.00 us | 504.00 us | 1.43 ms | 836.00 us | 552.00 us | 496.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.54% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 0 | 1.48 ms | on_target | 660.00 us | 456.00 us | 362.00 us | 1.52 ms | 440.00 us | 894.00 us | 638.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 68.50% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 157 | 1.47 ms | on_target | 253.00 us | 377.00 us | 839.00 us | 1.53 ms | 847.00 us | 973.00 us | 161.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 80.21% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 5 | 1.34 ms | on_target | 409.00 us | 528.00 us | 407.00 us | 1.66 ms | 691.00 us | 822.00 us | 593.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 57.00% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 3 | 1.33 ms | on_target | 263.00 us | 385.00 us | 679.00 us | 1.67 ms | 837.00 us | 965.00 us | 321.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.47% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 1 | 1.31 ms | on_target | 389.00 us | 553.00 us | 372.00 us | 1.69 ms | 711.00 us | 797.00 us | 628.00 us | 3159 | 8 | 8 | 17073 | 5 | 72.22% | 63.97% | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |
| 7 | 1.29 ms | on_target | 396.00 us | 525.00 us | 369.00 us | 1.71 ms | 704.00 us | 825.00 us | 631.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 82.92% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 19 | 1.29 ms | on_target | 305.00 us | 539.00 us | 445.00 us | 1.71 ms | 795.00 us | 811.00 us | 555.00 us | 4210 | 9 | 9 | 26825 | 7 | 93.10% | 78.42% | 2 | 1 | 19270 | 4697 | 14125 | 448 | 18451 | 15118 | 15118 | 0 | 0 | 545 | 487 |
| 123 | 1.22 ms | on_target | 388.00 us | 578.00 us | 257.00 us | 1.78 ms | 712.00 us | 772.00 us | 743.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.80% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 20 | 1.18 ms | on_target | 263.00 us | 442.00 us | 473.00 us | 1.82 ms | 837.00 us | 908.00 us | 527.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.45% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 161 | 1.17 ms | on_target | 254.00 us | 393.00 us | 526.00 us | 1.83 ms | 846.00 us | 957.00 us | 474.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 42.20% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 27 | 1.17 ms | on_target | 262.00 us | 496.00 us | 409.00 us | 1.83 ms | 838.00 us | 854.00 us | 591.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.23% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 124 | 1.17 ms | on_target | 266.00 us | 488.00 us | 410.00 us | 1.83 ms | 834.00 us | 862.00 us | 590.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 20.00% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 121 | 1.16 ms | on_target | 255.00 us | 447.00 us | 461.00 us | 1.84 ms | 845.00 us | 903.00 us | 539.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.76% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 1.16 ms | on_target | 263.00 us | 463.00 us | 429.00 us | 1.84 ms | 837.00 us | 887.00 us | 571.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.18% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 140 | 1.15 ms | on_target | 391.00 us | 595.00 us | 163.00 us | 1.85 ms | 709.00 us | 755.00 us | 837.00 us | 5605 | 4 | 4 | 11681 | 3 | 60.00% | 60.73% | 1 | 1 | 18954 | 6177 | 12229 | 548 | 18182 | 13405 | 13405 | 0 | 0 | 628 | 572 |
| 117 | 1.15 ms | on_target | 265.00 us | 429.00 us | 452.00 us | 1.85 ms | 835.00 us | 921.00 us | 548.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.12% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 11 | 1.13 ms | on_target | 379.00 us | 406.00 us | 340.00 us | 1.87 ms | 721.00 us | 944.00 us | 660.00 us | 3123 | 9 | 9 | 25207 | 7 | 69.29% | 66.47% | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 160 | 1.11 ms | on_target | 274.00 us | 407.00 us | 428.00 us | 1.89 ms | 826.00 us | 943.00 us | 572.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.52% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 10 | 1.10 ms | on_target | 262.00 us | 390.00 us | 448.00 us | 1.90 ms | 838.00 us | 960.00 us | 552.00 us | 3236 | 9 | 9 | 24033 | 7 | 67.44% | 70.98% | 2 | 0 | 17833 | 3834 | 13444 | 555 | 17012 | 14665 | 14665 | 0 | 0 | 666 | 598 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.48 ms | on_target | 660.00 us | 456.00 us | 362.00 us | 1.52 ms | 440.00 us | 894.00 us | 638.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 68.50% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 5 | 1.34 ms | on_target | 409.00 us | 528.00 us | 407.00 us | 1.66 ms | 691.00 us | 822.00 us | 593.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 57.00% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 7 | 1.29 ms | on_target | 396.00 us | 525.00 us | 369.00 us | 1.71 ms | 704.00 us | 825.00 us | 631.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 82.92% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 140 | 1.15 ms | on_target | 391.00 us | 595.00 us | 163.00 us | 1.85 ms | 709.00 us | 755.00 us | 837.00 us | 5605 | 4 | 4 | 11681 | 3 | 60.00% | 60.73% | 1 | 1 | 18954 | 6177 | 12229 | 548 | 18182 | 13405 | 13405 | 0 | 0 | 628 | 572 |
| 1 | 1.31 ms | on_target | 389.00 us | 553.00 us | 372.00 us | 1.69 ms | 711.00 us | 797.00 us | 628.00 us | 3159 | 8 | 8 | 17073 | 5 | 72.22% | 63.97% | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |
| 123 | 1.22 ms | on_target | 388.00 us | 578.00 us | 257.00 us | 1.78 ms | 712.00 us | 772.00 us | 743.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.80% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 11 | 1.13 ms | on_target | 379.00 us | 406.00 us | 340.00 us | 1.87 ms | 721.00 us | 944.00 us | 660.00 us | 3123 | 9 | 9 | 25207 | 7 | 69.29% | 66.47% | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 2 | 1.09 ms | on_target | 360.00 us | 490.00 us | 238.00 us | 1.91 ms | 740.00 us | 860.00 us | 762.00 us | 2968 | 6 | 6 | 12247 | 4 | 85.60% | 76.05% | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |
| 143 | 961.00 us | on_target | 338.00 us | 453.00 us | 168.00 us | 2.04 ms | 762.00 us | 897.00 us | 832.00 us | 4167 | 5 | 5 | 15146 | 2 | 25.72% | 30.35% | 3 | 2 | 15924 | 4648 | 10788 | 488 | 15121 | 11837 | 11837 | 0 | 0 | 561 | 481 |
| 19 | 1.29 ms | on_target | 305.00 us | 539.00 us | 445.00 us | 1.71 ms | 795.00 us | 811.00 us | 555.00 us | 4210 | 9 | 9 | 26825 | 7 | 93.10% | 78.42% | 2 | 1 | 19270 | 4697 | 14125 | 448 | 18451 | 15118 | 15118 | 0 | 0 | 545 | 487 |
| 160 | 1.11 ms | on_target | 274.00 us | 407.00 us | 428.00 us | 1.89 ms | 826.00 us | 943.00 us | 572.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.52% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 127 | 821.00 us | on_target | 273.00 us | 388.00 us | 159.00 us | 2.18 ms | 827.00 us | 962.00 us | 841.00 us | 4076 | 5 | 5 | 13080 | 3 | 51.80% | 52.83% | 2 | 1 | 16233 | 4591 | 11156 | 486 | 15398 | 12215 | 12215 | 0 | 0 | 573 | 515 |
| 107 | 751.00 us | on_target | 272.00 us | 366.00 us | 112.00 us | 2.25 ms | 828.00 us | 984.00 us | 888.00 us | 3742 | 3 | 3 | 9519 | 2 | 62.81% | 60.71% | 1 | 1 | 15932 | 4191 | 11324 | 417 | 15082 | 12216 | 12216 | 0 | 0 | 475 | 449 |
| 130 | 1.04 ms | on_target | 272.00 us | 381.00 us | 388.00 us | 1.96 ms | 828.00 us | 969.00 us | 612.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.37% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 55 | 1.00 ms | on_target | 271.00 us | 469.00 us | 262.00 us | 2.00 ms | 829.00 us | 881.00 us | 738.00 us | 5482 | 9 | 9 | 18187 | 7 | 83.48% | 73.28% | 2 | 1 | 19908 | 6051 | 13352 | 505 | 19083 | 14469 | 14469 | 0 | 0 | 612 | 569 |
| 65 | 836.00 us | on_target | 271.00 us | 412.00 us | 151.00 us | 2.16 ms | 829.00 us | 938.00 us | 849.00 us | 4632 | 6 | 6 | 10841 | 3 | 48.12% | 50.99% | 3 | 0 | 17702 | 5091 | 12146 | 465 | 16891 | 13121 | 13121 | 0 | 0 | 510 | 459 |
| 98 | 768.00 us | on_target | 271.00 us | 331.00 us | 165.00 us | 2.23 ms | 829.00 us | 1.02 ms | 835.00 us | 3295 | 6 | 6 | 14131 | 4 | 59.50% | 58.18% | 2 | 2 | 13814 | 3707 | 9708 | 399 | 12999 | 10563 | 10563 | 0 | 0 | 456 | 412 |
| 133 | 808.00 us | on_target | 271.00 us | 331.00 us | 205.00 us | 2.19 ms | 829.00 us | 1.02 ms | 795.00 us | 2872 | 6 | 6 | 16734 | 4 | 59.42% | 61.95% | 2 | 2 | 13652 | 3371 | 9788 | 493 | 12862 | 10845 | 10845 | 0 | 0 | 564 | 499 |
| 139 | 870.00 us | on_target | 271.00 us | 444.00 us | 154.00 us | 2.13 ms | 829.00 us | 906.00 us | 846.00 us | 5458 | 5 | 5 | 13406 | 2 | 31.64% | 36.36% | 3 | 1 | 18738 | 5967 | 12264 | 507 | 17936 | 13340 | 13340 | 0 | 0 | 569 | 509 |
| 9 | 1.01 ms | on_target | 270.00 us | 377.00 us | 359.00 us | 1.99 ms | 830.00 us | 973.00 us | 641.00 us | 3014 | 10 | 10 | 24264 | 9 | 95.93% | 81.33% | 1 | 0 | 17250 | 3566 | 13197 | 487 | 16419 | 14290 | 14290 | 0 | 0 | 606 | 552 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.57 ms | on_target | 264.00 us | 798.00 us | 504.00 us | 1.43 ms | 836.00 us | 552.00 us | 496.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.54% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 140 | 1.15 ms | on_target | 391.00 us | 595.00 us | 163.00 us | 1.85 ms | 709.00 us | 755.00 us | 837.00 us | 5605 | 4 | 4 | 11681 | 3 | 60.00% | 60.73% | 1 | 1 | 18954 | 6177 | 12229 | 548 | 18182 | 13405 | 13405 | 0 | 0 | 628 | 572 |
| 123 | 1.22 ms | on_target | 388.00 us | 578.00 us | 257.00 us | 1.78 ms | 712.00 us | 772.00 us | 743.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.80% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 1 | 1.31 ms | on_target | 389.00 us | 553.00 us | 372.00 us | 1.69 ms | 711.00 us | 797.00 us | 628.00 us | 3159 | 8 | 8 | 17073 | 5 | 72.22% | 63.97% | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |
| 19 | 1.29 ms | on_target | 305.00 us | 539.00 us | 445.00 us | 1.71 ms | 795.00 us | 811.00 us | 555.00 us | 4210 | 9 | 9 | 26825 | 7 | 93.10% | 78.42% | 2 | 1 | 19270 | 4697 | 14125 | 448 | 18451 | 15118 | 15118 | 0 | 0 | 545 | 487 |
| 39 | 978.00 us | on_target | 264.00 us | 537.00 us | 176.00 us | 2.02 ms | 836.00 us | 813.00 us | 824.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 64.20% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 5 | 1.34 ms | on_target | 409.00 us | 528.00 us | 407.00 us | 1.66 ms | 691.00 us | 822.00 us | 593.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 57.00% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 7 | 1.29 ms | on_target | 396.00 us | 525.00 us | 369.00 us | 1.71 ms | 704.00 us | 825.00 us | 631.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 82.92% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 28 | 1.09 ms | on_target | 252.00 us | 520.00 us | 313.00 us | 1.91 ms | 848.00 us | 830.00 us | 687.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.99% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.04 ms | on_target | 268.00 us | 516.00 us | 257.00 us | 1.96 ms | 832.00 us | 834.00 us | 743.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.09% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 992.00 us | on_target | 262.00 us | 511.00 us | 217.00 us | 2.01 ms | 838.00 us | 839.00 us | 783.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.95% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 968.00 us | on_target | 260.00 us | 509.00 us | 198.00 us | 2.03 ms | 840.00 us | 841.00 us | 802.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.77% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 40 | 1.00 ms | on_target | 262.00 us | 502.00 us | 236.00 us | 2.00 ms | 838.00 us | 848.00 us | 764.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.64% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 30 | 1.06 ms | on_target | 267.00 us | 499.00 us | 293.00 us | 1.94 ms | 833.00 us | 851.00 us | 707.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 83.27% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.17 ms | on_target | 262.00 us | 496.00 us | 409.00 us | 1.83 ms | 838.00 us | 854.00 us | 591.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.23% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.07 ms | on_target | 264.00 us | 495.00 us | 314.00 us | 1.93 ms | 836.00 us | 855.00 us | 686.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.29% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 32 | 894.00 us | on_target | 269.00 us | 493.00 us | 131.00 us | 2.11 ms | 831.00 us | 857.00 us | 869.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 83.96% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 2 | 1.09 ms | on_target | 360.00 us | 490.00 us | 238.00 us | 1.91 ms | 740.00 us | 860.00 us | 762.00 us | 2968 | 6 | 6 | 12247 | 4 | 85.60% | 76.05% | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |
| 34 | 1.08 ms | on_target | 263.00 us | 489.00 us | 326.00 us | 1.92 ms | 837.00 us | 861.00 us | 674.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.41% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 35 | 1.02 ms | on_target | 269.00 us | 489.00 us | 261.00 us | 1.98 ms | 831.00 us | 861.00 us | 739.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.09% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 157 | 1.47 ms | on_target | 253.00 us | 377.00 us | 839.00 us | 1.53 ms | 847.00 us | 973.00 us | 161.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 80.21% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 3 | 1.33 ms | on_target | 263.00 us | 385.00 us | 679.00 us | 1.67 ms | 837.00 us | 965.00 us | 321.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.47% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 1.17 ms | on_target | 254.00 us | 393.00 us | 526.00 us | 1.83 ms | 846.00 us | 957.00 us | 474.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 42.20% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 1.57 ms | on_target | 264.00 us | 798.00 us | 504.00 us | 1.43 ms | 836.00 us | 552.00 us | 496.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.54% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 199 | 1.08 ms | on_target | 253.00 us | 353.00 us | 476.00 us | 1.92 ms | 847.00 us | 997.00 us | 524.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.10% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 20 | 1.18 ms | on_target | 263.00 us | 442.00 us | 473.00 us | 1.82 ms | 837.00 us | 908.00 us | 527.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.45% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 1.16 ms | on_target | 255.00 us | 447.00 us | 461.00 us | 1.84 ms | 845.00 us | 903.00 us | 539.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.76% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 117 | 1.15 ms | on_target | 265.00 us | 429.00 us | 452.00 us | 1.85 ms | 835.00 us | 921.00 us | 548.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.12% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 10 | 1.10 ms | on_target | 262.00 us | 390.00 us | 448.00 us | 1.90 ms | 838.00 us | 960.00 us | 552.00 us | 3236 | 9 | 9 | 24033 | 7 | 67.44% | 70.98% | 2 | 0 | 17833 | 3834 | 13444 | 555 | 17012 | 14665 | 14665 | 0 | 0 | 666 | 598 |
| 19 | 1.29 ms | on_target | 305.00 us | 539.00 us | 445.00 us | 1.71 ms | 795.00 us | 811.00 us | 555.00 us | 4210 | 9 | 9 | 26825 | 7 | 93.10% | 78.42% | 2 | 1 | 19270 | 4697 | 14125 | 448 | 18451 | 15118 | 15118 | 0 | 0 | 545 | 487 |
| 13 | 1.05 ms | on_target | 257.00 us | 351.00 us | 442.00 us | 1.95 ms | 843.00 us | 999.00 us | 558.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.57% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 49 | 1.16 ms | on_target | 263.00 us | 463.00 us | 429.00 us | 1.84 ms | 837.00 us | 887.00 us | 571.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.18% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 1.11 ms | on_target | 274.00 us | 407.00 us | 428.00 us | 1.89 ms | 826.00 us | 943.00 us | 572.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.52% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 124 | 1.17 ms | on_target | 266.00 us | 488.00 us | 410.00 us | 1.83 ms | 834.00 us | 862.00 us | 590.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 20.00% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 27 | 1.17 ms | on_target | 262.00 us | 496.00 us | 409.00 us | 1.83 ms | 838.00 us | 854.00 us | 591.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.23% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 5 | 1.34 ms | on_target | 409.00 us | 528.00 us | 407.00 us | 1.66 ms | 691.00 us | 822.00 us | 593.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 57.00% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 116 | 1.10 ms | on_target | 268.00 us | 436.00 us | 397.00 us | 1.90 ms | 832.00 us | 914.00 us | 603.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 80.35% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 150 | 985.00 us | on_target | 256.00 us | 339.00 us | 389.00 us | 2.02 ms | 844.00 us | 1.01 ms | 611.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.26% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 130 | 1.04 ms | on_target | 272.00 us | 381.00 us | 388.00 us | 1.96 ms | 828.00 us | 969.00 us | 612.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.37% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 77 | 996.00 us | on_target | 264.00 us | 346.00 us | 385.00 us | 2.00 ms | 836.00 us | 1.00 ms | 615.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 76.36% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.16 ms | on_target | 255.00 us | 447.00 us | 461.00 us | 1.84 ms | 845.00 us | 903.00 us | 539.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.76% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.33 ms | on_target | 263.00 us | 385.00 us | 679.00 us | 1.67 ms | 837.00 us | 965.00 us | 321.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.47% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.15 ms | on_target | 265.00 us | 429.00 us | 452.00 us | 1.85 ms | 835.00 us | 921.00 us | 548.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.12% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.17 ms | on_target | 266.00 us | 488.00 us | 410.00 us | 1.83 ms | 834.00 us | 862.00 us | 590.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 20.00% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 1.04 ms | on_target | 272.00 us | 381.00 us | 388.00 us | 1.96 ms | 828.00 us | 969.00 us | 612.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.37% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 1.04 ms | on_target | 269.00 us | 413.00 us | 353.00 us | 1.96 ms | 831.00 us | 937.00 us | 647.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 54.95% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.10 ms | on_target | 268.00 us | 436.00 us | 397.00 us | 1.90 ms | 832.00 us | 914.00 us | 603.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 80.35% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.17 ms | on_target | 254.00 us | 393.00 us | 526.00 us | 1.83 ms | 846.00 us | 957.00 us | 474.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 42.20% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 971.00 us | on_target | 268.00 us | 367.00 us | 335.00 us | 2.03 ms | 832.00 us | 983.00 us | 665.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 60.59% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.08 ms | on_target | 253.00 us | 353.00 us | 476.00 us | 1.92 ms | 847.00 us | 997.00 us | 524.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.10% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.11 ms | on_target | 274.00 us | 407.00 us | 428.00 us | 1.89 ms | 826.00 us | 943.00 us | 572.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.52% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.05 ms | on_target | 257.00 us | 351.00 us | 442.00 us | 1.95 ms | 843.00 us | 999.00 us | 558.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.57% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.47 ms | on_target | 253.00 us | 377.00 us | 839.00 us | 1.53 ms | 847.00 us | 973.00 us | 161.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 80.21% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.18 ms | on_target | 263.00 us | 442.00 us | 473.00 us | 1.82 ms | 837.00 us | 908.00 us | 527.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.45% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.16 ms | on_target | 263.00 us | 463.00 us | 429.00 us | 1.84 ms | 837.00 us | 887.00 us | 571.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.18% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.57 ms | on_target | 264.00 us | 798.00 us | 504.00 us | 1.43 ms | 836.00 us | 552.00 us | 496.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.54% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 1.29 ms | on_target | 396.00 us | 525.00 us | 369.00 us | 1.71 ms | 704.00 us | 825.00 us | 631.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 82.92% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 985.00 us | on_target | 256.00 us | 339.00 us | 389.00 us | 2.02 ms | 844.00 us | 1.01 ms | 611.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.26% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 905.00 us | on_target | 254.00 us | 355.00 us | 295.00 us | 2.10 ms | 846.00 us | 995.00 us | 705.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 50.84% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.09 ms | on_target | 252.00 us | 464.00 us | 378.00 us | 1.91 ms | 848.00 us | 886.00 us | 622.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.70% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.57 ms | on_target | 264.00 us | 798.00 us | 504.00 us | 1.43 ms | 836.00 us | 552.00 us | 496.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.54% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 978.00 us | on_target | 264.00 us | 537.00 us | 176.00 us | 2.02 ms | 836.00 us | 813.00 us | 824.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 64.20% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.09 ms | on_target | 252.00 us | 520.00 us | 313.00 us | 1.91 ms | 848.00 us | 830.00 us | 687.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.99% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 968.00 us | on_target | 260.00 us | 509.00 us | 198.00 us | 2.03 ms | 840.00 us | 841.00 us | 802.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.77% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.04 ms | on_target | 268.00 us | 516.00 us | 257.00 us | 1.96 ms | 832.00 us | 834.00 us | 743.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.09% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 992.00 us | on_target | 262.00 us | 511.00 us | 217.00 us | 2.01 ms | 838.00 us | 839.00 us | 783.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.95% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.09 ms | on_target | 252.00 us | 464.00 us | 378.00 us | 1.91 ms | 848.00 us | 886.00 us | 622.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.70% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.06 ms | on_target | 267.00 us | 499.00 us | 293.00 us | 1.94 ms | 833.00 us | 851.00 us | 707.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 83.27% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 1.00 ms | on_target | 262.00 us | 502.00 us | 236.00 us | 2.00 ms | 838.00 us | 848.00 us | 764.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.64% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.17 ms | on_target | 266.00 us | 488.00 us | 410.00 us | 1.83 ms | 834.00 us | 862.00 us | 590.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 20.00% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.04 ms | on_target | 259.00 us | 446.00 us | 332.00 us | 1.96 ms | 841.00 us | 904.00 us | 668.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 63.55% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 894.00 us | on_target | 269.00 us | 493.00 us | 131.00 us | 2.11 ms | 831.00 us | 857.00 us | 869.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 83.96% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 1.22 ms | on_target | 388.00 us | 578.00 us | 257.00 us | 1.78 ms | 712.00 us | 772.00 us | 743.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.80% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 948.00 us | on_target | 259.00 us | 442.00 us | 246.00 us | 2.05 ms | 841.00 us | 908.00 us | 754.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 53.65% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.17 ms | on_target | 262.00 us | 496.00 us | 409.00 us | 1.83 ms | 838.00 us | 854.00 us | 591.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.23% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.07 ms | on_target | 264.00 us | 495.00 us | 314.00 us | 1.93 ms | 836.00 us | 855.00 us | 686.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.29% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.02 ms | on_target | 252.00 us | 432.00 us | 335.00 us | 1.98 ms | 848.00 us | 918.00 us | 665.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 67.16% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 954.00 us | on_target | 253.00 us | 460.00 us | 240.00 us | 2.05 ms | 847.00 us | 890.00 us | 760.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.50% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 1.02 ms | on_target | 269.00 us | 489.00 us | 261.00 us | 1.98 ms | 831.00 us | 861.00 us | 739.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.09% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 975.00 us | on_target | 263.00 us | 484.00 us | 227.00 us | 2.02 ms | 837.00 us | 866.00 us | 773.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.96% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.57 ms | on_target | 264.00 us | 798.00 us | 504.00 us | 1.43 ms | 836.00 us | 552.00 us | 496.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.54% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 978.00 us | on_target | 264.00 us | 537.00 us | 176.00 us | 2.02 ms | 836.00 us | 813.00 us | 824.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 64.20% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.09 ms | on_target | 252.00 us | 520.00 us | 313.00 us | 1.91 ms | 848.00 us | 830.00 us | 687.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.99% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.04 ms | on_target | 268.00 us | 516.00 us | 257.00 us | 1.96 ms | 832.00 us | 834.00 us | 743.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.09% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 968.00 us | on_target | 260.00 us | 509.00 us | 198.00 us | 2.03 ms | 840.00 us | 841.00 us | 802.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.77% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 992.00 us | on_target | 262.00 us | 511.00 us | 217.00 us | 2.01 ms | 838.00 us | 839.00 us | 783.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.95% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.06 ms | on_target | 267.00 us | 499.00 us | 293.00 us | 1.94 ms | 833.00 us | 851.00 us | 707.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 83.27% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.17 ms | on_target | 262.00 us | 496.00 us | 409.00 us | 1.83 ms | 838.00 us | 854.00 us | 591.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.23% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 1.02 ms | on_target | 269.00 us | 489.00 us | 261.00 us | 1.98 ms | 831.00 us | 861.00 us | 739.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.09% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 894.00 us | on_target | 269.00 us | 493.00 us | 131.00 us | 2.11 ms | 831.00 us | 857.00 us | 869.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 83.96% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.07 ms | on_target | 264.00 us | 495.00 us | 314.00 us | 1.93 ms | 836.00 us | 855.00 us | 686.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.29% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.08 ms | on_target | 263.00 us | 489.00 us | 326.00 us | 1.92 ms | 837.00 us | 861.00 us | 674.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.41% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 975.00 us | on_target | 263.00 us | 484.00 us | 227.00 us | 2.02 ms | 837.00 us | 866.00 us | 773.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.96% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 1.00 ms | on_target | 262.00 us | 502.00 us | 236.00 us | 2.00 ms | 838.00 us | 848.00 us | 764.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.64% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.17 ms | on_target | 266.00 us | 488.00 us | 410.00 us | 1.83 ms | 834.00 us | 862.00 us | 590.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 20.00% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.09 ms | on_target | 252.00 us | 464.00 us | 378.00 us | 1.91 ms | 848.00 us | 886.00 us | 622.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.70% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 1.22 ms | on_target | 388.00 us | 578.00 us | 257.00 us | 1.78 ms | 712.00 us | 772.00 us | 743.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.80% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 936.00 us | on_target | 262.00 us | 464.00 us | 209.00 us | 2.06 ms | 838.00 us | 886.00 us | 791.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.77% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 954.00 us | on_target | 253.00 us | 460.00 us | 240.00 us | 2.05 ms | 847.00 us | 890.00 us | 760.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.50% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 973.00 us | on_target | 268.00 us | 456.00 us | 248.00 us | 2.03 ms | 832.00 us | 894.00 us | 752.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 67.74% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

