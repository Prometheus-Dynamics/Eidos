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
| estimated_total | 919.90 us | 908.57 us | 1.15 ms | 1.52 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 255.42 us | 253.31 us | 261.89 us | 623.67 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 410.18 us | 402.58 us | 510.67 us | 650.97 us |
| run_length_ccl_scan | 394.40 us | 385.49 us | 489.47 us | 623.79 us |
| run_length_ccl_finalize | 15.43 us | 14.86 us | 20.72 us | 25.98 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 15.43 us | 14.86 us | 20.72 us | 25.98 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 254.30 us | 245.76 us | 440.57 us | 665.76 us |
| roi_decode | 3.64 us | 3.30 us | 7.00 us | 10.40 us |
| roi_prefilter_candidate_decode_total | 258.06 us | 249.17 us | 443.96 us | 669.61 us |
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
| real max | 1.52 ms |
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
| total | 27 | 1.52 ms | 312.00 us | 650.00 us | 556.00 us | 22255 | 29.43% | 68.13% | 2.43% | 14 | 28606 | 14 | 28606 | 3306 | 12 | 91.03% | 78.77% | 5958 |
| ccl | 27 | 1.52 ms | 312.00 us | 650.00 us | 556.00 us | 22255 | 29.43% | 68.13% | 2.43% | 14 | 28606 | 14 | 28606 | 3306 | 12 | 91.03% | 78.77% | 5958 |
| roi | 3 | 1.37 ms | 309.00 us | 393.00 us | 665.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 81.95% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 27 | 1.52 ms | 650.00 us | 556.00 us | 22255 | 6550 | 15164 | 541 | 29.43% | 68.13% | 2.43% | 14 | 28606 | 14 | 28606 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 27 | 1.52 ms | 650.00 us | 556.00 us | 22255 | 6550 | 15164 | 541 | 29.43% | 68.13% | 2.43% | 14 | 28606 | 14 | 28606 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.37 ms | 393.00 us | 665.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.37 ms | 309.00 us | 393.00 us | 665.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 81.95% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 1.15 ms | 260.00 us | 410.00 us | 484.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 40.49% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 11 | 1.17 ms | 252.00 us | 436.00 us | 479.00 us | 9 | 25207 | 9 | 25207 | 2800 | 6720 | 7 | 69.29% | 65.55% | 2 | 3123 | 17709 | 20.90% | 76.00% | 3.08% |
| 199 | 1.08 ms | 249.00 us | 355.00 us | 476.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 73.10% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 121 | 1.20 ms | 255.00 us | 465.00 us | 475.00 us | 12 | 62970 | 8 | 57681 | 7210 | 38640 | 6 | 88.21% | 68.84% | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 20 | 1.18 ms | 257.00 us | 454.00 us | 472.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 70.76% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 13 | 1.10 ms | 261.00 us | 378.00 us | 461.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 63.55% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 117 | 1.11 ms | 251.00 us | 420.00 us | 440.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 72.50% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 150 | 989.00 us | 250.00 us | 349.00 us | 389.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 73.00% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 164 | 1.00 ms | 246.00 us | 373.00 us | 381.00 us | 11 | 28866 | 11 | 28866 | 2624 | 6900 | 9 | 81.06% | 73.22% | 2 | 4197 | 16042 | 29.49% | 67.28% | 3.21% |
| 77 | 984.00 us | 253.00 us | 354.00 us | 376.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 73.93% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 665.00 us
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
- roi_time: 665.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 160.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.06% | 31.60% |
| 2 | 133.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 20.00% | 25.59% |
| 3 | 42.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.31% | 7.12% |
| 4 | 34.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.11% | 5.47% |
| 5 | 32.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 4.81% | 5.21% |
| 6 | 31.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 4.66% | 4.05% |
| 7 | 26.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.90% | 4.01% |
| 8 | 23.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.45% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 28.02 ms | 82.09% | 367 | 6.11 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 34.13 ms | 25.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.87 ms | 64.38% | 72 | 2.14 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 6.02 ms | 44.00 us | 7 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 889.00 us | 71.80% | 2 | 349.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.24 ms | 154.00 us | 5 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 190.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 162.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 1.07% |
| 3 | 160.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.48% | 1.56% |
| 4 | 155.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.47% | 2.03% |
| 5 | 137.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.41% | 2.45% |
| 6 | 134.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 2.86% |
| 7 | 133.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 3.26% |
| 8 | 116.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.35% | 3.62% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.37 ms | 665.00 us | 545.00 us | 81.95% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 27 | 1.52 ms | 556.00 us | 438.00 us | 78.77% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 3 | 38 | 1.36 ms | 480.00 us | 388.00 us | 80.83% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 199 | 1.08 ms | 476.00 us | 348.00 us | 73.10% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 5 | 49 | 1.16 ms | 434.00 us | 344.00 us | 79.26% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 6 | 20 | 1.18 ms | 472.00 us | 334.00 us | 70.76% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 7 | 121 | 1.20 ms | 475.00 us | 327.00 us | 68.84% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 8 | 117 | 1.11 ms | 440.00 us | 319.00 us | 72.50% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 11 | 1.17 ms | 479.00 us | 314.00 us | 65.55% | 17467 | 69.29% | 7 | 9 | 25207 | 2 |
| 10 | 116 | 1.04 ms | 371.00 us | 295.00 us | 79.51% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 70 | 1.05 ms | 370.00 us | 294.00 us | 79.45% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |
| 12 | 13 | 1.10 ms | 461.00 us | 293.00 us | 63.55% | 27412 | 77.38% | 7 | 9 | 35425 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 545.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 27 | 438.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 3 | 38 | 388.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 199 | 348.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 5 | 49 | 344.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 6 | 20 | 334.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 7 | 121 | 327.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 8 | 117 | 319.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.71 ms | 82.00 us | 32.00 us | 190.00 us |
| 4-7 | 125 | 672 | 1751330 | 20.83 ms | 166.00 us | 30.00 us | 327.00 us |
| 8-11 | 29 | 259 | 639834 | 7.80 ms | 269.00 us | 30.00 us | 545.00 us |
| 12+ | 1 | 12 | 26041 | 438.00 us | 438.00 us | 36.00 us | 438.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 13.16 us | 12.00 us | 23.00 us | 79.00 us | 13.92 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 13.04 us | 12.00 us | 23.00 us | 78.00 us | 13.79 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 14.15 us | 13.00 us | 23.00 us | 100.00 us | 14.97 ms |
| quad_filter | 1.76 us | 2.00 us | 3.00 us | 10.00 us | 1.86 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.3123 |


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
| 27 | 1.52 ms | on_target | 312.00 us | 650.00 us | 556.00 us | 1.48 ms | 788.00 us | 700.00 us | 444.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.77% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 0 | 1.43 ms | on_target | 623.00 us | 459.00 us | 345.00 us | 1.57 ms | 477.00 us | 891.00 us | 655.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 65.79% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 3 | 1.37 ms | on_target | 309.00 us | 393.00 us | 665.00 us | 1.63 ms | 791.00 us | 957.00 us | 335.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.95% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 38 | 1.36 ms | on_target | 248.00 us | 630.00 us | 480.00 us | 1.64 ms | 852.00 us | 720.00 us | 520.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.83% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 37 | 1.26 ms | on_target | 376.00 us | 621.00 us | 264.00 us | 1.74 ms | 724.00 us | 729.00 us | 736.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 72.72% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 121 | 1.20 ms | on_target | 255.00 us | 465.00 us | 475.00 us | 1.80 ms | 845.00 us | 885.00 us | 525.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.84% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 1.18 ms | on_target | 257.00 us | 454.00 us | 472.00 us | 1.82 ms | 843.00 us | 896.00 us | 528.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.76% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 11 | 1.17 ms | on_target | 252.00 us | 436.00 us | 479.00 us | 1.83 ms | 848.00 us | 914.00 us | 521.00 us | 3123 | 9 | 9 | 25207 | 7 | 69.29% | 65.55% | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 49 | 1.16 ms | on_target | 252.00 us | 471.00 us | 434.00 us | 1.84 ms | 848.00 us | 879.00 us | 566.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.26% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 161 | 1.15 ms | on_target | 260.00 us | 410.00 us | 484.00 us | 1.85 ms | 840.00 us | 940.00 us | 516.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 40.49% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 124 | 1.14 ms | on_target | 255.00 us | 494.00 us | 393.00 us | 1.86 ms | 845.00 us | 856.00 us | 607.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.32% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 55 | 1.13 ms | on_target | 307.00 us | 575.00 us | 246.00 us | 1.87 ms | 793.00 us | 775.00 us | 754.00 us | 5482 | 9 | 9 | 18187 | 7 | 83.48% | 73.17% | 2 | 1 | 19908 | 6051 | 13352 | 505 | 19083 | 14469 | 14469 | 0 | 0 | 612 | 569 |
| 36 | 1.12 ms | on_target | 255.00 us | 499.00 us | 362.00 us | 1.88 ms | 845.00 us | 851.00 us | 638.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.00% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 117 | 1.11 ms | on_target | 251.00 us | 420.00 us | 440.00 us | 1.89 ms | 849.00 us | 930.00 us | 560.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.50% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 28 | 1.11 ms | on_target | 259.00 us | 544.00 us | 307.00 us | 1.89 ms | 841.00 us | 806.00 us | 693.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.54% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 13 | 1.10 ms | on_target | 261.00 us | 378.00 us | 461.00 us | 1.90 ms | 839.00 us | 972.00 us | 539.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.55% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 169 | 1.09 ms | on_target | 250.00 us | 467.00 us | 376.00 us | 1.91 ms | 850.00 us | 883.00 us | 624.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.98% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 199 | 1.08 ms | on_target | 249.00 us | 355.00 us | 476.00 us | 1.92 ms | 851.00 us | 995.00 us | 524.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.10% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 34 | 1.08 ms | on_target | 253.00 us | 493.00 us | 330.00 us | 1.92 ms | 847.00 us | 857.00 us | 670.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 62.72% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 160 | 1.06 ms | on_target | 245.00 us | 414.00 us | 402.00 us | 1.94 ms | 855.00 us | 936.00 us | 598.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.15% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.43 ms | on_target | 623.00 us | 459.00 us | 345.00 us | 1.57 ms | 477.00 us | 891.00 us | 655.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 65.79% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 37 | 1.26 ms | on_target | 376.00 us | 621.00 us | 264.00 us | 1.74 ms | 724.00 us | 729.00 us | 736.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 72.72% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 27 | 1.52 ms | on_target | 312.00 us | 650.00 us | 556.00 us | 1.48 ms | 788.00 us | 700.00 us | 444.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.77% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 3 | 1.37 ms | on_target | 309.00 us | 393.00 us | 665.00 us | 1.63 ms | 791.00 us | 957.00 us | 335.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.95% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 55 | 1.13 ms | on_target | 307.00 us | 575.00 us | 246.00 us | 1.87 ms | 793.00 us | 775.00 us | 754.00 us | 5482 | 9 | 9 | 18187 | 7 | 83.48% | 73.17% | 2 | 1 | 19908 | 6051 | 13352 | 505 | 19083 | 14469 | 14469 | 0 | 0 | 612 | 569 |
| 12 | 933.00 us | on_target | 282.00 us | 384.00 us | 266.00 us | 2.07 ms | 818.00 us | 966.00 us | 734.00 us | 2932 | 7 | 7 | 19821 | 5 | 62.36% | 63.90% | 2 | 1 | 17044 | 3429 | 13182 | 433 | 16206 | 14158 | 14158 | 0 | 0 | 543 | 497 |
| 115 | 987.00 us | on_target | 275.00 us | 443.00 us | 268.00 us | 2.01 ms | 825.00 us | 907.00 us | 732.00 us | 5110 | 6 | 6 | 24125 | 4 | 73.28% | 68.28% | 2 | 2 | 19216 | 5677 | 13005 | 534 | 18392 | 14145 | 14145 | 0 | 0 | 606 | 567 |
| 142 | 869.00 us | on_target | 263.00 us | 404.00 us | 201.00 us | 2.13 ms | 837.00 us | 946.00 us | 799.00 us | 4494 | 6 | 6 | 17464 | 4 | 57.39% | 55.22% | 2 | 2 | 16394 | 4959 | 10954 | 481 | 15594 | 11970 | 11970 | 0 | 0 | 535 | 465 |
| 89 | 804.00 us | on_target | 262.00 us | 353.00 us | 188.00 us | 2.20 ms | 838.00 us | 997.00 us | 812.00 us | 3515 | 6 | 6 | 15225 | 4 | 65.16% | 63.82% | 2 | 2 | 15013 | 3927 | 10704 | 382 | 14207 | 11537 | 11537 | 0 | 0 | 451 | 412 |
| 13 | 1.10 ms | on_target | 261.00 us | 378.00 us | 461.00 us | 1.90 ms | 839.00 us | 972.00 us | 539.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.55% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 90 | 912.00 us | on_target | 261.00 us | 368.00 us | 282.00 us | 2.09 ms | 839.00 us | 982.00 us | 718.00 us | 3868 | 6 | 6 | 21176 | 4 | 74.22% | 71.27% | 2 | 1 | 15696 | 4295 | 10975 | 426 | 14894 | 11883 | 11883 | 0 | 0 | 482 | 427 |
| 141 | 790.00 us | on_target | 261.00 us | 423.00 us | 105.00 us | 2.21 ms | 839.00 us | 927.00 us | 895.00 us | 4923 | 3 | 3 | 10019 | 1 | 23.15% | 29.52% | 2 | 2 | 17183 | 5419 | 11274 | 490 | 16391 | 12326 | 12326 | 0 | 0 | 562 | 496 |
| 16 | 880.00 us | on_target | 260.00 us | 379.00 us | 239.00 us | 2.12 ms | 840.00 us | 971.00 us | 761.00 us | 3090 | 8 | 8 | 17698 | 8 | 100.00% | 83.68% | 0 | 0 | 16747 | 3600 | 12711 | 436 | 15931 | 13683 | 13683 | 0 | 0 | 536 | 510 |
| 33 | 978.00 us | on_target | 260.00 us | 496.00 us | 222.00 us | 2.02 ms | 840.00 us | 854.00 us | 778.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.76% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 78 | 843.00 us | on_target | 260.00 us | 374.00 us | 208.00 us | 2.16 ms | 840.00 us | 976.00 us | 792.00 us | 3990 | 7 | 7 | 16200 | 5 | 70.03% | 65.38% | 2 | 1 | 15185 | 4407 | 10383 | 395 | 14372 | 11246 | 11246 | 0 | 0 | 468 | 417 |
| 79 | 801.00 us | on_target | 260.00 us | 397.00 us | 143.00 us | 2.20 ms | 840.00 us | 953.00 us | 857.00 us | 4592 | 5 | 5 | 11854 | 3 | 58.23% | 57.34% | 2 | 2 | 16154 | 4989 | 10788 | 377 | 15343 | 11606 | 11606 | 0 | 0 | 441 | 397 |
| 93 | 786.00 us | on_target | 260.00 us | 423.00 us | 103.00 us | 2.21 ms | 840.00 us | 927.00 us | 897.00 us | 5188 | 4 | 4 | 10258 | 1 | 18.16% | 20.38% | 3 | 2 | 18169 | 5662 | 12065 | 442 | 17343 | 13012 | 13012 | 0 | 0 | 505 | 474 |
| 109 | 845.00 us | on_target | 260.00 us | 422.00 us | 163.00 us | 2.15 ms | 840.00 us | 928.00 us | 837.00 us | 4625 | 5 | 5 | 13762 | 4 | 77.21% | 69.93% | 1 | 0 | 18573 | 5143 | 12939 | 491 | 17743 | 13981 | 13981 | 0 | 0 | 551 | 518 |
| 145 | 972.00 us | on_target | 260.00 us | 391.00 us | 321.00 us | 2.03 ms | 840.00 us | 959.00 us | 679.00 us | 4071 | 10 | 10 | 27124 | 6 | 53.93% | 53.89% | 4 | 2 | 15901 | 4608 | 10769 | 524 | 15090 | 11911 | 11911 | 0 | 0 | 618 | 537 |
| 161 | 1.15 ms | on_target | 260.00 us | 410.00 us | 484.00 us | 1.85 ms | 840.00 us | 940.00 us | 516.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 40.49% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 27 | 1.52 ms | on_target | 312.00 us | 650.00 us | 556.00 us | 1.48 ms | 788.00 us | 700.00 us | 444.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.77% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 38 | 1.36 ms | on_target | 248.00 us | 630.00 us | 480.00 us | 1.64 ms | 852.00 us | 720.00 us | 520.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.83% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 37 | 1.26 ms | on_target | 376.00 us | 621.00 us | 264.00 us | 1.74 ms | 724.00 us | 729.00 us | 736.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 72.72% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 55 | 1.13 ms | on_target | 307.00 us | 575.00 us | 246.00 us | 1.87 ms | 793.00 us | 775.00 us | 754.00 us | 5482 | 9 | 9 | 18187 | 7 | 83.48% | 73.17% | 2 | 1 | 19908 | 6051 | 13352 | 505 | 19083 | 14469 | 14469 | 0 | 0 | 612 | 569 |
| 28 | 1.11 ms | on_target | 259.00 us | 544.00 us | 307.00 us | 1.89 ms | 841.00 us | 806.00 us | 693.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.54% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 973.00 us | on_target | 252.00 us | 526.00 us | 194.00 us | 2.03 ms | 848.00 us | 824.00 us | 806.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.31% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 1.00 ms | on_target | 254.00 us | 522.00 us | 223.00 us | 2.00 ms | 846.00 us | 828.00 us | 777.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 73.99% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 39 | 933.00 us | on_target | 248.00 us | 519.00 us | 165.00 us | 2.07 ms | 852.00 us | 831.00 us | 835.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 61.21% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 30 | 1.05 ms | on_target | 253.00 us | 515.00 us | 287.00 us | 1.95 ms | 847.00 us | 835.00 us | 713.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.66% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 32 | 896.00 us | on_target | 254.00 us | 510.00 us | 131.00 us | 2.10 ms | 846.00 us | 840.00 us | 869.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 83.96% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 35 | 1.02 ms | on_target | 255.00 us | 504.00 us | 259.00 us | 1.98 ms | 845.00 us | 846.00 us | 741.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.28% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 36 | 1.12 ms | on_target | 255.00 us | 499.00 us | 362.00 us | 1.88 ms | 845.00 us | 851.00 us | 638.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.00% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 33 | 978.00 us | on_target | 260.00 us | 496.00 us | 222.00 us | 2.02 ms | 840.00 us | 854.00 us | 778.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.76% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 124 | 1.14 ms | on_target | 255.00 us | 494.00 us | 393.00 us | 1.86 ms | 845.00 us | 856.00 us | 607.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.32% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 34 | 1.08 ms | on_target | 253.00 us | 493.00 us | 330.00 us | 1.92 ms | 847.00 us | 857.00 us | 670.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 62.72% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 40 | 954.00 us | on_target | 243.00 us | 485.00 us | 225.00 us | 2.05 ms | 857.00 us | 865.00 us | 775.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.44% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 2 | 955.00 us | on_target | 248.00 us | 480.00 us | 226.00 us | 2.04 ms | 852.00 us | 870.00 us | 774.00 us | 2968 | 6 | 6 | 12247 | 4 | 85.60% | 75.22% | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |
| 53 | 983.00 us | on_target | 254.00 us | 480.00 us | 247.00 us | 2.02 ms | 846.00 us | 870.00 us | 753.00 us | 5421 | 8 | 8 | 16169 | 7 | 90.36% | 78.94% | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 123 | 977.00 us | on_target | 254.00 us | 480.00 us | 242.00 us | 2.02 ms | 846.00 us | 870.00 us | 758.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 57.85% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 939.00 us | on_target | 254.00 us | 479.00 us | 204.00 us | 2.06 ms | 846.00 us | 871.00 us | 796.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 70.58% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.37 ms | on_target | 309.00 us | 393.00 us | 665.00 us | 1.63 ms | 791.00 us | 957.00 us | 335.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.95% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 27 | 1.52 ms | on_target | 312.00 us | 650.00 us | 556.00 us | 1.48 ms | 788.00 us | 700.00 us | 444.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.77% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 161 | 1.15 ms | on_target | 260.00 us | 410.00 us | 484.00 us | 1.85 ms | 840.00 us | 940.00 us | 516.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 40.49% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 1.36 ms | on_target | 248.00 us | 630.00 us | 480.00 us | 1.64 ms | 852.00 us | 720.00 us | 520.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.83% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 11 | 1.17 ms | on_target | 252.00 us | 436.00 us | 479.00 us | 1.83 ms | 848.00 us | 914.00 us | 521.00 us | 3123 | 9 | 9 | 25207 | 7 | 69.29% | 65.55% | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 199 | 1.08 ms | on_target | 249.00 us | 355.00 us | 476.00 us | 1.92 ms | 851.00 us | 995.00 us | 524.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.10% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 121 | 1.20 ms | on_target | 255.00 us | 465.00 us | 475.00 us | 1.80 ms | 845.00 us | 885.00 us | 525.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.84% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 1.18 ms | on_target | 257.00 us | 454.00 us | 472.00 us | 1.82 ms | 843.00 us | 896.00 us | 528.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.76% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 1.10 ms | on_target | 261.00 us | 378.00 us | 461.00 us | 1.90 ms | 839.00 us | 972.00 us | 539.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.55% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 1.11 ms | on_target | 251.00 us | 420.00 us | 440.00 us | 1.89 ms | 849.00 us | 930.00 us | 560.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.50% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 1.16 ms | on_target | 252.00 us | 471.00 us | 434.00 us | 1.84 ms | 848.00 us | 879.00 us | 566.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.26% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 1.06 ms | on_target | 245.00 us | 414.00 us | 402.00 us | 1.94 ms | 855.00 us | 936.00 us | 598.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.15% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 124 | 1.14 ms | on_target | 255.00 us | 494.00 us | 393.00 us | 1.86 ms | 845.00 us | 856.00 us | 607.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.32% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 150 | 989.00 us | on_target | 250.00 us | 349.00 us | 389.00 us | 2.01 ms | 850.00 us | 1.00 ms | 611.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.00% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 1.05 ms | on_target | 251.00 us | 421.00 us | 381.00 us | 1.95 ms | 849.00 us | 929.00 us | 619.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 65.35% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 164 | 1.00 ms | on_target | 246.00 us | 373.00 us | 381.00 us | 2.00 ms | 854.00 us | 977.00 us | 619.00 us | 4197 | 11 | 11 | 28866 | 9 | 81.06% | 73.22% | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |
| 130 | 1.02 ms | on_target | 253.00 us | 389.00 us | 380.00 us | 1.98 ms | 847.00 us | 961.00 us | 620.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 61.84% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 157 | 1.01 ms | on_target | 247.00 us | 388.00 us | 379.00 us | 1.99 ms | 853.00 us | 962.00 us | 621.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 56.46% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 77 | 984.00 us | on_target | 253.00 us | 354.00 us | 376.00 us | 2.02 ms | 847.00 us | 996.00 us | 624.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 73.93% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 169 | 1.09 ms | on_target | 250.00 us | 467.00 us | 376.00 us | 1.91 ms | 850.00 us | 883.00 us | 624.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.98% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.20 ms | on_target | 255.00 us | 465.00 us | 475.00 us | 1.80 ms | 845.00 us | 885.00 us | 525.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.84% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.37 ms | on_target | 309.00 us | 393.00 us | 665.00 us | 1.63 ms | 791.00 us | 957.00 us | 335.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.95% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.11 ms | on_target | 251.00 us | 420.00 us | 440.00 us | 1.89 ms | 849.00 us | 930.00 us | 560.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.50% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.14 ms | on_target | 255.00 us | 494.00 us | 393.00 us | 1.86 ms | 845.00 us | 856.00 us | 607.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.32% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 1.02 ms | on_target | 253.00 us | 389.00 us | 380.00 us | 1.98 ms | 847.00 us | 961.00 us | 620.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 61.84% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 1.01 ms | on_target | 253.00 us | 410.00 us | 352.00 us | 1.99 ms | 847.00 us | 940.00 us | 648.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 53.97% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.04 ms | on_target | 246.00 us | 428.00 us | 371.00 us | 1.96 ms | 854.00 us | 922.00 us | 629.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.51% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.15 ms | on_target | 260.00 us | 410.00 us | 484.00 us | 1.85 ms | 840.00 us | 940.00 us | 516.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 40.49% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 938.00 us | on_target | 259.00 us | 364.00 us | 314.00 us | 2.06 ms | 841.00 us | 986.00 us | 686.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 59.87% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.08 ms | on_target | 249.00 us | 355.00 us | 476.00 us | 1.92 ms | 851.00 us | 995.00 us | 524.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.10% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.06 ms | on_target | 245.00 us | 414.00 us | 402.00 us | 1.94 ms | 855.00 us | 936.00 us | 598.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.15% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.10 ms | on_target | 261.00 us | 378.00 us | 461.00 us | 1.90 ms | 839.00 us | 972.00 us | 539.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.55% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.01 ms | on_target | 247.00 us | 388.00 us | 379.00 us | 1.99 ms | 853.00 us | 962.00 us | 621.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 56.46% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.18 ms | on_target | 257.00 us | 454.00 us | 472.00 us | 1.82 ms | 843.00 us | 896.00 us | 528.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 70.76% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.16 ms | on_target | 252.00 us | 471.00 us | 434.00 us | 1.84 ms | 848.00 us | 879.00 us | 566.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.26% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.36 ms | on_target | 248.00 us | 630.00 us | 480.00 us | 1.64 ms | 852.00 us | 720.00 us | 520.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.83% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 938.00 us | on_target | 241.00 us | 358.00 us | 339.00 us | 2.06 ms | 859.00 us | 992.00 us | 661.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 81.71% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 989.00 us | on_target | 250.00 us | 349.00 us | 389.00 us | 2.01 ms | 850.00 us | 1.00 ms | 611.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.00% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 902.00 us | on_target | 245.00 us | 357.00 us | 299.00 us | 2.10 ms | 855.00 us | 993.00 us | 701.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 51.17% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.09 ms | on_target | 250.00 us | 467.00 us | 376.00 us | 1.91 ms | 850.00 us | 883.00 us | 624.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.98% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.36 ms | on_target | 248.00 us | 630.00 us | 480.00 us | 1.64 ms | 852.00 us | 720.00 us | 520.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.83% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 933.00 us | on_target | 248.00 us | 519.00 us | 165.00 us | 2.07 ms | 852.00 us | 831.00 us | 835.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 61.21% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.11 ms | on_target | 259.00 us | 544.00 us | 307.00 us | 1.89 ms | 841.00 us | 806.00 us | 693.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.54% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 973.00 us | on_target | 252.00 us | 526.00 us | 194.00 us | 2.03 ms | 848.00 us | 824.00 us | 806.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.31% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.26 ms | on_target | 376.00 us | 621.00 us | 264.00 us | 1.74 ms | 724.00 us | 729.00 us | 736.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 72.72% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 1.00 ms | on_target | 254.00 us | 522.00 us | 223.00 us | 2.00 ms | 846.00 us | 828.00 us | 777.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 73.99% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.09 ms | on_target | 250.00 us | 467.00 us | 376.00 us | 1.91 ms | 850.00 us | 883.00 us | 624.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.98% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.05 ms | on_target | 253.00 us | 515.00 us | 287.00 us | 1.95 ms | 847.00 us | 835.00 us | 713.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.66% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 954.00 us | on_target | 243.00 us | 485.00 us | 225.00 us | 2.05 ms | 857.00 us | 865.00 us | 775.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.44% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.14 ms | on_target | 255.00 us | 494.00 us | 393.00 us | 1.86 ms | 845.00 us | 856.00 us | 607.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.32% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.04 ms | on_target | 245.00 us | 463.00 us | 333.00 us | 1.96 ms | 855.00 us | 887.00 us | 667.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 63.06% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 896.00 us | on_target | 254.00 us | 510.00 us | 131.00 us | 2.10 ms | 846.00 us | 840.00 us | 869.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 83.96% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 977.00 us | on_target | 254.00 us | 480.00 us | 242.00 us | 2.02 ms | 846.00 us | 870.00 us | 758.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 57.85% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 947.00 us | on_target | 245.00 us | 455.00 us | 246.00 us | 2.05 ms | 855.00 us | 895.00 us | 754.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 53.65% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.52 ms | on_target | 312.00 us | 650.00 us | 556.00 us | 1.48 ms | 788.00 us | 700.00 us | 444.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.77% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.12 ms | on_target | 255.00 us | 499.00 us | 362.00 us | 1.88 ms | 845.00 us | 851.00 us | 638.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.00% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.02 ms | on_target | 246.00 us | 448.00 us | 329.00 us | 1.98 ms | 854.00 us | 902.00 us | 671.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 66.26% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 983.00 us | on_target | 259.00 us | 478.00 us | 245.00 us | 2.02 ms | 841.00 us | 872.00 us | 755.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.44% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 1.02 ms | on_target | 255.00 us | 504.00 us | 259.00 us | 1.98 ms | 845.00 us | 846.00 us | 741.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.28% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 978.00 us | on_target | 260.00 us | 496.00 us | 222.00 us | 2.02 ms | 840.00 us | 854.00 us | 778.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.76% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.36 ms | on_target | 248.00 us | 630.00 us | 480.00 us | 1.64 ms | 852.00 us | 720.00 us | 520.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.83% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 933.00 us | on_target | 248.00 us | 519.00 us | 165.00 us | 2.07 ms | 852.00 us | 831.00 us | 835.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 61.21% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.11 ms | on_target | 259.00 us | 544.00 us | 307.00 us | 1.89 ms | 841.00 us | 806.00 us | 693.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.54% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.26 ms | on_target | 376.00 us | 621.00 us | 264.00 us | 1.74 ms | 724.00 us | 729.00 us | 736.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 72.72% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 973.00 us | on_target | 252.00 us | 526.00 us | 194.00 us | 2.03 ms | 848.00 us | 824.00 us | 806.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.31% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 1.00 ms | on_target | 254.00 us | 522.00 us | 223.00 us | 2.00 ms | 846.00 us | 828.00 us | 777.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 73.99% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.05 ms | on_target | 253.00 us | 515.00 us | 287.00 us | 1.95 ms | 847.00 us | 835.00 us | 713.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.66% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.52 ms | on_target | 312.00 us | 650.00 us | 556.00 us | 1.48 ms | 788.00 us | 700.00 us | 444.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.77% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 1.02 ms | on_target | 255.00 us | 504.00 us | 259.00 us | 1.98 ms | 845.00 us | 846.00 us | 741.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.28% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 896.00 us | on_target | 254.00 us | 510.00 us | 131.00 us | 2.10 ms | 846.00 us | 840.00 us | 869.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 83.96% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.12 ms | on_target | 255.00 us | 499.00 us | 362.00 us | 1.88 ms | 845.00 us | 851.00 us | 638.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.00% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.08 ms | on_target | 253.00 us | 493.00 us | 330.00 us | 1.92 ms | 847.00 us | 857.00 us | 670.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 62.72% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 978.00 us | on_target | 260.00 us | 496.00 us | 222.00 us | 2.02 ms | 840.00 us | 854.00 us | 778.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.76% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 954.00 us | on_target | 243.00 us | 485.00 us | 225.00 us | 2.05 ms | 857.00 us | 865.00 us | 775.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.44% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.14 ms | on_target | 255.00 us | 494.00 us | 393.00 us | 1.86 ms | 845.00 us | 856.00 us | 607.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.32% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.09 ms | on_target | 250.00 us | 467.00 us | 376.00 us | 1.91 ms | 850.00 us | 883.00 us | 624.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.98% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 977.00 us | on_target | 254.00 us | 480.00 us | 242.00 us | 2.02 ms | 846.00 us | 870.00 us | 758.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 57.85% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 939.00 us | on_target | 254.00 us | 479.00 us | 204.00 us | 2.06 ms | 846.00 us | 871.00 us | 796.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 70.58% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 983.00 us | on_target | 259.00 us | 478.00 us | 245.00 us | 2.02 ms | 841.00 us | 872.00 us | 755.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.44% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 966.00 us | on_target | 253.00 us | 469.00 us | 243.00 us | 2.03 ms | 847.00 us | 881.00 us | 757.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 67.48% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

