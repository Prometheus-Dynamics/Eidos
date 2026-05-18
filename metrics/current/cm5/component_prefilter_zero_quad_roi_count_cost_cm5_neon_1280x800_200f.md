# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw`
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
| estimated_total | 3.25 ms | 3.24 ms | 3.98 ms | 4.68 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.03 ms | 1.01 ms | 1.10 ms | 1.51 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.29 ms | 1.26 ms | 1.60 ms | 1.89 ms |
| run_length_ccl_scan | 1.26 ms | 1.24 ms | 1.55 ms | 1.84 ms |
| run_length_ccl_finalize | 28.24 us | 27.59 us | 37.83 us | 46.70 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 28.24 us | 27.59 us | 37.83 us | 46.70 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 930.43 us | 915.04 us | 1.55 ms | 2.45 ms |
| roi_decode | 12.36 us | 11.33 us | 23.63 us | 59.35 us |
| roi_prefilter_candidate_decode_total | 943.15 us | 924.54 us | 1.58 ms | 2.46 ms |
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
| > 2.50 ms | 196 |
| > 3.00 ms | 149 |
| > 3.50 ms | 45 |
| > 4.00 ms | 8 |
| real max | 4.68 ms |
| diagnostic max without single slowest frame | 4.67 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 5 |
| ccl_bound | 31 |
| roi_bound | 46 |
| mixed | 30 |
| aggregate_under_stage_targets | 37 |
| total | 149 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 5 |
| ccl | 31 |
| roi | 46 |
| mask+ccl | 1 |
| mask+roi | 3 |
| ccl+roi | 26 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 37 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 3 | 4.68 ms | 1.02 ms | 1.22 ms | 2.45 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2748 |
| ccl | 38 | 4.67 ms | 1.02 ms | 1.89 ms | 1.76 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| roi | 3 | 4.68 ms | 1.02 ms | 1.22 ms | 2.45 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 4.68 ms | 1.22 ms | 2.45 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 4.67 ms | 1.89 ms | 1.76 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 4.68 ms | 1.22 ms | 2.45 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 4.68 ms | 1.02 ms | 1.22 ms | 2.45 ms | 13 | 51782 | 13 | 51782 | 16368 | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 199 | 3.98 ms | 1.00 ms | 1.15 ms | 1.82 ms | 12 | 38466 | 12 | 38466 | 7176 | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 161 | 4.15 ms | 1.01 ms | 1.31 ms | 1.82 ms | 10 | 39430 | 10 | 39430 | 19153 | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 20 | 4.14 ms | 1.02 ms | 1.38 ms | 1.74 ms | 13 | 34001 | 13 | 34001 | 5751 | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 13 | 3.86 ms | 1.00 ms | 1.17 ms | 1.69 ms | 9 | 35425 | 9 | 35425 | 11934 | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 121 | 4.12 ms | 1.01 ms | 1.45 ms | 1.66 ms | 12 | 62970 | 8 | 57681 | 38640 | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 49 | 4.09 ms | 1.00 ms | 1.47 ms | 1.62 ms | 11 | 30573 | 11 | 30573 | 5056 | 2 | 5247 | 20388 | 28.40% | 69.14% | 2.44% |
| 117 | 3.96 ms | 1.00 ms | 1.35 ms | 1.60 ms | 9 | 46587 | 8 | 45267 | 29041 | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 160 | 3.90 ms | 1.01 ms | 1.34 ms | 1.55 ms | 9 | 36760 | 8 | 35434 | 19440 | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 150 | 3.60 ms | 1.01 ms | 1.12 ms | 1.47 ms | 12 | 29676 | 12 | 29676 | 3905 | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 116 | 3.79 ms | 1.00 ms | 1.38 ms | 1.41 ms | 6 | 40701 | 6 | 40701 | 28270 | 0 | 5045 | 18987 | 29.55% | 67.74% | 2.70% |
| 153 | 3.78 ms | 1.01 ms | 1.37 ms | 1.40 ms | 11 | 28666 | 11 | 28666 | 4200 | 3 | 5102 | 18634 | 30.62% | 66.36% | 3.01% |
| 163 | 3.65 ms | 1.02 ms | 1.23 ms | 1.39 ms | 10 | 28709 | 10 | 28709 | 7242 | 1 | 4382 | 16354 | 30.24% | 66.46% | 3.28% |
| 77 | 3.50 ms | 1.00 ms | 1.10 ms | 1.39 ms | 12 | 27260 | 12 | 27260 | 3360 | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |
| 157 | 3.63 ms | 1.00 ms | 1.25 ms | 1.38 ms | 12 | 34474 | 12 | 34474 | 11520 | 5 | 4482 | 16723 | 29.73% | 67.46% | 2.79% |
| 130 | 3.56 ms | 1.01 ms | 1.19 ms | 1.35 ms | 9 | 43921 | 9 | 43921 | 26565 | 3 | 3807 | 15991 | 27.62% | 68.76% | 3.61% |
| 70 | 3.98 ms | 1.35 ms | 1.28 ms | 1.35 ms | 10 | 25338 | 10 | 25338 | 3900 | 1 | 4667 | 17116 | 29.84% | 67.72% | 2.43% |
| 9 | 3.54 ms | 1.01 ms | 1.19 ms | 1.34 ms | 10 | 24264 | 10 | 24264 | 3780 | 1 | 3014 | 17250 | 20.67% | 76.50% | 2.82% |
| 164 | 3.56 ms | 1.02 ms | 1.20 ms | 1.33 ms | 11 | 28866 | 11 | 28866 | 6900 | 2 | 4197 | 16042 | 29.49% | 67.28% | 3.21% |
| 159 | 3.67 ms | 1.04 ms | 1.30 ms | 1.33 ms | 12 | 26828 | 12 | 26828 | 3977 | 5 | 4643 | 17262 | 30.72% | 65.78% | 3.49% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 2.45 ms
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
- roi_time: 2.45 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 625.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 25.54% | 31.60% |
| 2 | 548.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 22.39% | 25.59% |
| 3 | 184.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.51% | 7.12% |
| 4 | 143.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.84% | 5.47% |
| 5 | 138.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.63% | 5.21% |
| 6 | 100.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.08% | 4.01% |
| 7 | 97.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.96% | 4.05% |
| 8 | 95.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.88% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 112.48 ms | 81.93% | 367 | 24.79 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 137.27 ms | 101.00 us | 45 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 15.97 ms | 63.72% | 72 | 9.09 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 25.06 ms | 187.00 us | 32 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 3.69 ms | 70.87% | 2 | 1.52 ms | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 5.21 ms | 651.00 us | 24 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 783.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.59% | 0.59% |
| 2 | 669.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.50% | 1.09% |
| 3 | 662.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 1.59% |
| 4 | 625.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.47% | 2.07% |
| 5 | 593.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.44% | 2.52% |
| 6 | 548.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.41% | 2.93% |
| 7 | 534.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.34% |
| 8 | 472.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.35% | 3.69% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 4.68 ms | 2.45 ms | 2.18 ms | 89.25% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 4.67 ms | 1.76 ms | 1.54 ms | 87.56% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 3.98 ms | 1.82 ms | 1.46 ms | 80.30% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 4.09 ms | 1.62 ms | 1.41 ms | 87.00% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 20 | 4.14 ms | 1.74 ms | 1.34 ms | 77.31% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 6 | 27 | 4.14 ms | 1.55 ms | 1.32 ms | 85.45% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 117 | 3.96 ms | 1.60 ms | 1.29 ms | 80.93% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 8 | 121 | 4.12 ms | 1.66 ms | 1.29 ms | 77.97% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 116 | 3.79 ms | 1.41 ms | 1.25 ms | 89.26% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 163 | 3.65 ms | 1.39 ms | 1.20 ms | 86.15% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 11 | 9 | 3.54 ms | 1.34 ms | 1.20 ms | 89.41% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |
| 12 | 150 | 3.60 ms | 1.47 ms | 1.18 ms | 80.55% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 2.18 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 1.54 ms | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 1.46 ms | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 1.41 ms | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 20 | 1.34 ms | 10 | 26715 | 9 | 1 | 0 | small |
| 6 | 27 | 1.32 ms | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 117 | 1.29 ms | 6 | 38988 | 5 | 0 | 1 | small |
| 8 | 121 | 1.29 ms | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 15.13 ms | 336.00 us | 131.00 us | 798.00 us |
| 4-7 | 125 | 672 | 1751330 | 84.07 ms | 672.00 us | 125.00 us | 1.29 ms |
| 8-11 | 29 | 259 | 639834 | 31.62 ms | 1.09 ms | 122.00 us | 2.18 ms |
| 12+ | 1 | 12 | 26041 | 1.32 ms | 1.32 ms | 110.00 us | 1.32 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2933 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 69 | 3.36 ms | 358.00 us | 1.06 ms | 1.32 ms | 979.00 us | 41.00 us | 30.00 us | 21.00 us | 17774 | 8 | 18015 |
| 162 | 3.28 ms | 284.00 us | 1.03 ms | 1.25 ms | 997.00 us | 65.00 us | 99.00 us | 3.00 us | 16676 | 7 | 21590 |
| 61 | 3.26 ms | 260.00 us | 1.01 ms | 1.33 ms | 918.00 us | 88.00 us | 22.00 us | 82.00 us | 18053 | 7 | 17614 |
| 95 | 3.23 ms | 230.00 us | 1.06 ms | 1.25 ms | 917.00 us | 36.00 us | 102.00 us | 83.00 us | 16662 | 9 | 20419 |
| 25 | 3.21 ms | 209.00 us | 1.00 ms | 1.33 ms | 882.00 us | 100.00 us | 24.00 us | 118.00 us | 18833 | 7 | 16315 |
| 71 | 3.21 ms | 206.00 us | 1.04 ms | 1.20 ms | 971.00 us | 61.00 us | 154.00 us | 29.00 us | 15944 | 8 | 18936 |
| 182 | 3.20 ms | 198.00 us | 1.01 ms | 1.33 ms | 853.00 us | 90.00 us | 16.00 us | 147.00 us | 18425 | 8 | 19496 |
| 94 | 3.19 ms | 194.00 us | 1.03 ms | 1.31 ms | 857.00 us | 73.00 us | 41.00 us | 143.00 us | 17680 | 7 | 17698 |
| 174 | 3.19 ms | 194.00 us | 1.02 ms | 1.21 ms | 962.00 us | 83.00 us | 136.00 us | 38.00 us | 16217 | 8 | 21631 |
| 57 | 3.19 ms | 191.00 us | 1.02 ms | 1.31 ms | 856.00 us | 76.00 us | 39.00 us | 144.00 us | 17871 | 7 | 16769 |
| 166 | 3.18 ms | 184.00 us | 1.01 ms | 1.24 ms | 930.00 us | 87.00 us | 110.00 us | 70.00 us | 16937 | 8 | 20277 |
| 172 | 3.18 ms | 182.00 us | 1.01 ms | 1.34 ms | 833.00 us | 88.00 us | 14.00 us | 167.00 us | 18059 | 7 | 19249 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 1 | 414.81 | 1679 |
| mask_excess_over_stage_target_us | 0 | 11.81 | 407 |
| ccl_excess_over_stage_target_us | 0 | 53.88 | 539 |
| roi_excess_over_stage_target_us | 0 | 137.99 | 1447 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 22 |
| ccl | 49 |
| roi | 78 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 4.68 ms | roi_bound | 1.02 ms | 1.22 ms | 2.45 ms | -1.68 ms | 84.00 us | 135.00 us | -1.45 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 38 | 4.67 ms | mixed | 1.02 ms | 1.89 ms | 1.76 ms | -1.67 ms | 82.00 us | -539.00 us | -761.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 161 | 4.15 ms | roi_bound | 1.01 ms | 1.31 ms | 1.82 ms | -1.15 ms | 85.00 us | 38.00 us | -819.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 4.14 ms | mixed | 1.02 ms | 1.38 ms | 1.74 ms | -1.14 ms | 81.00 us | -30.00 us | -737.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 27 | 4.14 ms | mixed | 1.00 ms | 1.59 ms | 1.55 ms | -1.14 ms | 97.00 us | -236.00 us | -547.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 4.12 ms | mixed | 1.01 ms | 1.45 ms | 1.66 ms | -1.12 ms | 90.00 us | -100.00 us | -657.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 4.09 ms | mixed | 1.00 ms | 1.47 ms | 1.62 ms | -1.09 ms | 98.00 us | -116.00 us | -616.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 124 | 4.01 ms | mixed | 1.06 ms | 1.58 ms | 1.37 ms | -1.01 ms | 39.00 us | -234.00 us | -367.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 70 | 3.98 ms | mixed | 1.35 ms | 1.28 ms | 1.35 ms | -984.00 us | -250.00 us | 67.00 us | -350.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 199 | 3.98 ms | roi_bound | 1.00 ms | 1.15 ms | 1.82 ms | -978.00 us | 99.00 us | 197.00 us | -823.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 117 | 3.96 ms | mixed | 1.00 ms | 1.35 ms | 1.60 ms | -960.00 us | 95.00 us | -4.00 us | -600.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 3.90 ms | roi_bound | 1.01 ms | 1.34 ms | 1.55 ms | -899.00 us | 90.00 us | 12.00 us | -549.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 169 | 3.90 ms | mixed | 1.02 ms | 1.51 ms | 1.36 ms | -899.00 us | 78.00 us | -161.00 us | -365.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 13 | 3.86 ms | roi_bound | 1.00 ms | 1.17 ms | 1.69 ms | -857.00 us | 100.00 us | 180.00 us | -686.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 28 | 3.84 ms | mixed | 1.02 ms | 1.67 ms | 1.15 ms | -838.00 us | 83.00 us | -316.00 us | -153.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 0 | 3.79 ms | mixed | 1.28 ms | 1.33 ms | 1.17 ms | -794.00 us | -183.00 us | 15.00 us | -174.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 116 | 3.79 ms | mixed | 1.00 ms | 1.38 ms | 1.41 ms | -792.00 us | 95.00 us | -31.00 us | -406.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 3.78 ms | mixed | 1.01 ms | 1.37 ms | 1.40 ms | -777.00 us | 91.00 us | -18.00 us | -399.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 34 | 3.78 ms | mixed | 1.01 ms | 1.54 ms | 1.22 ms | -776.00 us | 85.00 us | -189.00 us | -221.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 36 | 3.73 ms | mixed | 1.03 ms | 1.57 ms | 1.13 ms | -726.00 us | 73.00 us | -218.00 us | -129.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 52 | 3.51 ms | mixed | 1.51 ms | 1.45 ms | 558.00 us | -513.00 us | -407.00 us | -97.00 us | 442.00 us | 5111 | 6 | 6 | 10659 | 3 | 0 | 19970 | 5638 | 13860 | 472 | 19176 | 14902 | 14902 | 0 | 0 | 570 | 527 |
| 176 | 3.63 ms | mixed | 1.38 ms | 1.17 ms | 1.09 ms | -634.00 us | -281.00 us | 185.00 us | -87.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 70 | 3.98 ms | mixed | 1.35 ms | 1.28 ms | 1.35 ms | -984.00 us | -250.00 us | 67.00 us | -350.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 192 | 3.22 ms | mask_bound | 1.30 ms | 1.22 ms | 693.00 us | -218.00 us | -201.00 us | 127.00 us | 307.00 us | 3474 | 5 | 5 | 14664 | 2 | 2 | 16089 | 4005 | 11578 | 506 | 15249 | 12692 | 12692 | 0 | 0 | 608 | 531 |
| 143 | 3.10 ms | mask_bound | 1.30 ms | 1.24 ms | 561.00 us | -100.00 us | -196.00 us | 108.00 us | 439.00 us | 4167 | 5 | 5 | 15146 | 3 | 2 | 15924 | 4648 | 10788 | 488 | 15121 | 11837 | 11837 | 0 | 0 | 561 | 481 |
| 0 | 3.79 ms | mixed | 1.28 ms | 1.33 ms | 1.17 ms | -794.00 us | -183.00 us | 15.00 us | -174.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 89 | 3.10 ms | mask_bound | 1.26 ms | 1.13 ms | 703.00 us | -95.00 us | -158.00 us | 217.00 us | 297.00 us | 3515 | 6 | 6 | 15225 | 2 | 2 | 15013 | 3927 | 10704 | 382 | 14207 | 11537 | 11537 | 0 | 0 | 451 | 412 |
| 108 | 3.24 ms | mask_bound | 1.15 ms | 1.23 ms | 862.00 us | -241.00 us | -51.00 us | 123.00 us | 138.00 us | 3930 | 7 | 7 | 18933 | 3 | 2 | 16881 | 4412 | 12018 | 451 | 16047 | 12990 | 12990 | 0 | 0 | 521 | 482 |
| 1 | 3.34 ms | mask_bound | 1.13 ms | 1.28 ms | 926.00 us | -340.00 us | -32.00 us | 70.00 us | 74.00 us | 3159 | 8 | 8 | 17073 | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |
| 193 | 3.12 ms | aggregate_under_stage_targets | 1.09 ms | 1.24 ms | 789.00 us | -125.00 us | 5.00 us | 110.00 us | 211.00 us | 3805 | 7 | 7 | 19508 | 4 | 2 | 16845 | 4370 | 11924 | 551 | 16014 | 13125 | 13125 | 0 | 0 | 650 | 565 |
| 56 | 3.61 ms | mixed | 1.08 ms | 1.41 ms | 1.12 ms | -608.00 us | 17.00 us | -56.00 us | -118.00 us | 5157 | 10 | 10 | 20519 | 1 | 0 | 19243 | 5694 | 13058 | 491 | 18412 | 14135 | 14135 | 0 | 0 | 586 | 537 |
| 139 | 3.00 ms | ccl_bound | 1.08 ms | 1.39 ms | 524.00 us | -1.00 us | 18.00 us | -44.00 us | 476.00 us | 5458 | 5 | 5 | 13406 | 3 | 1 | 18738 | 5967 | 12264 | 507 | 17936 | 13340 | 13340 | 0 | 0 | 569 | 509 |
| 175 | 3.08 ms | aggregate_under_stage_targets | 1.08 ms | 1.19 ms | 810.00 us | -85.00 us | 18.00 us | 158.00 us | 190.00 us | 3682 | 8 | 8 | 18684 | 3 | 1 | 16171 | 4265 | 11367 | 539 | 15332 | 12571 | 12571 | 0 | 0 | 665 | 583 |
| 53 | 3.46 ms | ccl_bound | 1.07 ms | 1.48 ms | 909.00 us | -459.00 us | 26.00 us | -125.00 us | 91.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 55 | 3.48 ms | ccl_bound | 1.07 ms | 1.46 ms | 953.00 us | -480.00 us | 29.00 us | -105.00 us | 47.00 us | 5482 | 9 | 9 | 18187 | 2 | 1 | 19908 | 6051 | 13352 | 505 | 19083 | 14469 | 14469 | 0 | 0 | 612 | 569 |
| 19 | 3.71 ms | mixed | 1.07 ms | 1.39 ms | 1.25 ms | -713.00 us | 30.00 us | -38.00 us | -254.00 us | 4210 | 9 | 9 | 26825 | 2 | 1 | 19270 | 4697 | 14125 | 448 | 18451 | 15118 | 15118 | 0 | 0 | 545 | 487 |
| 106 | 3.18 ms | aggregate_under_stage_targets | 1.06 ms | 1.20 ms | 915.00 us | -177.00 us | 35.00 us | 154.00 us | 85.00 us | 3997 | 8 | 8 | 20583 | 4 | 0 | 15893 | 4487 | 10938 | 468 | 15056 | 11943 | 11943 | 0 | 0 | 537 | 490 |
| 95 | 3.23 ms | aggregate_under_stage_targets | 1.06 ms | 1.25 ms | 917.00 us | -230.00 us | 36.00 us | 102.00 us | 83.00 us | 4777 | 9 | 9 | 20419 | 3 | 2 | 16662 | 5227 | 11007 | 428 | 15841 | 11924 | 11924 | 0 | 0 | 489 | 450 |
| 39 | 3.35 ms | ccl_bound | 1.06 ms | 1.68 ms | 608.00 us | -353.00 us | 39.00 us | -334.00 us | 392.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 124 | 4.01 ms | mixed | 1.06 ms | 1.58 ms | 1.37 ms | -1.01 ms | 39.00 us | -234.00 us | -367.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 4.67 ms | mixed | 1.02 ms | 1.89 ms | 1.76 ms | -1.67 ms | 82.00 us | -539.00 us | -761.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 50 | 3.60 ms | ccl_bound | 1.00 ms | 1.82 ms | 778.00 us | -598.00 us | 98.00 us | -467.00 us | 222.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 118 | 3.25 ms | ccl_bound | 1.00 ms | 1.75 ms | 487.00 us | -245.00 us | 96.00 us | -402.00 us | 513.00 us | 5604 | 4 | 4 | 10818 | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 39 | 3.35 ms | ccl_bound | 1.06 ms | 1.68 ms | 608.00 us | -353.00 us | 39.00 us | -334.00 us | 392.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.84 ms | mixed | 1.02 ms | 1.67 ms | 1.15 ms | -838.00 us | 83.00 us | -316.00 us | -153.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.64 ms | ccl_bound | 1.04 ms | 1.66 ms | 938.00 us | -637.00 us | 59.00 us | -307.00 us | 62.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 3.34 ms | ccl_bound | 1.01 ms | 1.61 ms | 718.00 us | -340.00 us | 94.00 us | -264.00 us | 282.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 3.39 ms | ccl_bound | 1.00 ms | 1.61 ms | 774.00 us | -389.00 us | 98.00 us | -262.00 us | 226.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 183 | 3.33 ms | ccl_bound | 1.00 ms | 1.61 ms | 723.00 us | -333.00 us | 98.00 us | -257.00 us | 277.00 us | 4423 | 7 | 7 | 17618 | 3 | 1 | 18055 | 4988 | 12512 | 555 | 17225 | 13716 | 13716 | 0 | 0 | 649 | 565 |
| 35 | 3.70 ms | mixed | 1.05 ms | 1.59 ms | 1.06 ms | -703.00 us | 52.00 us | -245.00 us | -58.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 27 | 4.14 ms | mixed | 1.00 ms | 1.59 ms | 1.55 ms | -1.14 ms | 97.00 us | -236.00 us | -547.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 124 | 4.01 ms | mixed | 1.06 ms | 1.58 ms | 1.37 ms | -1.01 ms | 39.00 us | -234.00 us | -367.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 30 | 3.63 ms | mixed | 1.00 ms | 1.58 ms | 1.05 ms | -635.00 us | 96.00 us | -231.00 us | -49.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 36 | 3.73 ms | mixed | 1.03 ms | 1.57 ms | 1.13 ms | -726.00 us | 73.00 us | -218.00 us | -129.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 32 | 3.06 ms | ccl_bound | 1.00 ms | 1.57 ms | 494.00 us | -65.00 us | 97.00 us | -216.00 us | 506.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 40 | 3.43 ms | ccl_bound | 1.02 ms | 1.56 ms | 852.00 us | -432.00 us | 78.00 us | -208.00 us | 148.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 34 | 3.78 ms | mixed | 1.01 ms | 1.54 ms | 1.22 ms | -776.00 us | 85.00 us | -189.00 us | -221.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 123 | 3.44 ms | ccl_bound | 1.06 ms | 1.53 ms | 852.00 us | -445.00 us | 42.00 us | -184.00 us | 148.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 33 | 3.33 ms | ccl_bound | 1.02 ms | 1.53 ms | 783.00 us | -334.00 us | 80.00 us | -180.00 us | 217.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 169 | 3.90 ms | mixed | 1.02 ms | 1.51 ms | 1.36 ms | -899.00 us | 78.00 us | -161.00 us | -365.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 4.68 ms | roi_bound | 1.02 ms | 1.22 ms | 2.45 ms | -1.68 ms | 84.00 us | 135.00 us | -1.45 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 199 | 3.98 ms | roi_bound | 1.00 ms | 1.15 ms | 1.82 ms | -978.00 us | 99.00 us | 197.00 us | -823.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 161 | 4.15 ms | roi_bound | 1.01 ms | 1.31 ms | 1.82 ms | -1.15 ms | 85.00 us | 38.00 us | -819.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 4.67 ms | mixed | 1.02 ms | 1.89 ms | 1.76 ms | -1.67 ms | 82.00 us | -539.00 us | -761.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 4.14 ms | mixed | 1.02 ms | 1.38 ms | 1.74 ms | -1.14 ms | 81.00 us | -30.00 us | -737.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 3.86 ms | roi_bound | 1.00 ms | 1.17 ms | 1.69 ms | -857.00 us | 100.00 us | 180.00 us | -686.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 121 | 4.12 ms | mixed | 1.01 ms | 1.45 ms | 1.66 ms | -1.12 ms | 90.00 us | -100.00 us | -657.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 4.09 ms | mixed | 1.00 ms | 1.47 ms | 1.62 ms | -1.09 ms | 98.00 us | -116.00 us | -616.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 117 | 3.96 ms | mixed | 1.00 ms | 1.35 ms | 1.60 ms | -960.00 us | 95.00 us | -4.00 us | -600.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 3.90 ms | roi_bound | 1.01 ms | 1.34 ms | 1.55 ms | -899.00 us | 90.00 us | 12.00 us | -549.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 4.14 ms | mixed | 1.00 ms | 1.59 ms | 1.55 ms | -1.14 ms | 97.00 us | -236.00 us | -547.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 3.60 ms | roi_bound | 1.01 ms | 1.12 ms | 1.47 ms | -595.00 us | 93.00 us | 229.00 us | -466.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 116 | 3.79 ms | mixed | 1.00 ms | 1.38 ms | 1.41 ms | -792.00 us | 95.00 us | -31.00 us | -406.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 3.78 ms | mixed | 1.01 ms | 1.37 ms | 1.40 ms | -777.00 us | 91.00 us | -18.00 us | -399.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 163 | 3.65 ms | roi_bound | 1.02 ms | 1.23 ms | 1.39 ms | -647.00 us | 78.00 us | 120.00 us | -394.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 77 | 3.50 ms | roi_bound | 1.00 ms | 1.10 ms | 1.39 ms | -496.00 us | 96.00 us | 249.00 us | -390.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 157 | 3.63 ms | roi_bound | 1.00 ms | 1.25 ms | 1.38 ms | -632.00 us | 98.00 us | 103.00 us | -382.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 124 | 4.01 ms | mixed | 1.06 ms | 1.58 ms | 1.37 ms | -1.01 ms | 39.00 us | -234.00 us | -367.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.90 ms | mixed | 1.02 ms | 1.51 ms | 1.36 ms | -899.00 us | 78.00 us | -161.00 us | -365.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 130 | 3.56 ms | roi_bound | 1.01 ms | 1.19 ms | 1.35 ms | -556.00 us | 91.00 us | 156.00 us | -351.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 4.12 ms | mixed | 1.01 ms | 1.45 ms | 1.66 ms | -1.12 ms | 90.00 us | -100.00 us | -657.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 4.68 ms | roi_bound | 1.02 ms | 1.22 ms | 2.45 ms | -1.68 ms | 84.00 us | 135.00 us | -1.45 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.96 ms | mixed | 1.00 ms | 1.35 ms | 1.60 ms | -960.00 us | 95.00 us | -4.00 us | -600.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 4.01 ms | mixed | 1.06 ms | 1.58 ms | 1.37 ms | -1.01 ms | 39.00 us | -234.00 us | -367.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 3.56 ms | roi_bound | 1.01 ms | 1.19 ms | 1.35 ms | -556.00 us | 91.00 us | 156.00 us | -351.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 3.53 ms | roi_bound | 1.02 ms | 1.31 ms | 1.21 ms | -534.00 us | 83.00 us | 44.00 us | -209.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.79 ms | mixed | 1.00 ms | 1.38 ms | 1.41 ms | -792.00 us | 95.00 us | -31.00 us | -406.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 4.15 ms | roi_bound | 1.01 ms | 1.31 ms | 1.82 ms | -1.15 ms | 85.00 us | 38.00 us | -819.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 3.32 ms | roi_bound | 1.01 ms | 1.14 ms | 1.17 ms | -324.00 us | 88.00 us | 214.00 us | -174.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.98 ms | roi_bound | 1.00 ms | 1.15 ms | 1.82 ms | -978.00 us | 99.00 us | 197.00 us | -823.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.90 ms | roi_bound | 1.01 ms | 1.34 ms | 1.55 ms | -899.00 us | 90.00 us | 12.00 us | -549.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.86 ms | roi_bound | 1.00 ms | 1.17 ms | 1.69 ms | -857.00 us | 100.00 us | 180.00 us | -686.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.63 ms | roi_bound | 1.00 ms | 1.25 ms | 1.38 ms | -632.00 us | 98.00 us | 103.00 us | -382.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 4.14 ms | mixed | 1.02 ms | 1.38 ms | 1.74 ms | -1.14 ms | 81.00 us | -30.00 us | -737.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 4.09 ms | mixed | 1.00 ms | 1.47 ms | 1.62 ms | -1.09 ms | 98.00 us | -116.00 us | -616.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 4.67 ms | mixed | 1.02 ms | 1.89 ms | 1.76 ms | -1.67 ms | 82.00 us | -539.00 us | -761.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 3.46 ms | roi_bound | 1.00 ms | 1.16 ms | 1.30 ms | -459.00 us | 98.00 us | 192.00 us | -298.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 3.60 ms | roi_bound | 1.01 ms | 1.12 ms | 1.47 ms | -595.00 us | 93.00 us | 229.00 us | -466.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 3.63 ms | mixed | 1.38 ms | 1.17 ms | 1.09 ms | -634.00 us | -281.00 us | 185.00 us | -87.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.90 ms | mixed | 1.02 ms | 1.51 ms | 1.36 ms | -899.00 us | 78.00 us | -161.00 us | -365.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 4.67 ms | mixed | 1.02 ms | 1.89 ms | 1.76 ms | -1.67 ms | 82.00 us | -539.00 us | -761.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 3.35 ms | ccl_bound | 1.06 ms | 1.68 ms | 608.00 us | -353.00 us | 39.00 us | -334.00 us | 392.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.84 ms | mixed | 1.02 ms | 1.67 ms | 1.15 ms | -838.00 us | 83.00 us | -316.00 us | -153.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 3.34 ms | ccl_bound | 1.01 ms | 1.61 ms | 718.00 us | -340.00 us | 94.00 us | -264.00 us | 282.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.64 ms | ccl_bound | 1.04 ms | 1.66 ms | 938.00 us | -637.00 us | 59.00 us | -307.00 us | 62.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 3.39 ms | ccl_bound | 1.00 ms | 1.61 ms | 774.00 us | -389.00 us | 98.00 us | -262.00 us | 226.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.90 ms | mixed | 1.02 ms | 1.51 ms | 1.36 ms | -899.00 us | 78.00 us | -161.00 us | -365.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.63 ms | mixed | 1.00 ms | 1.58 ms | 1.05 ms | -635.00 us | 96.00 us | -231.00 us | -49.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 3.43 ms | ccl_bound | 1.02 ms | 1.56 ms | 852.00 us | -432.00 us | 78.00 us | -208.00 us | 148.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 4.01 ms | mixed | 1.06 ms | 1.58 ms | 1.37 ms | -1.01 ms | 39.00 us | -234.00 us | -367.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.71 ms | mixed | 1.02 ms | 1.48 ms | 1.21 ms | -708.00 us | 78.00 us | -126.00 us | -209.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 3.06 ms | ccl_bound | 1.00 ms | 1.57 ms | 494.00 us | -65.00 us | 97.00 us | -216.00 us | 506.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 3.44 ms | ccl_bound | 1.06 ms | 1.53 ms | 852.00 us | -445.00 us | 42.00 us | -184.00 us | 148.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 3.37 ms | ccl_bound | 1.01 ms | 1.46 ms | 897.00 us | -366.00 us | 88.00 us | -106.00 us | 103.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 4.14 ms | mixed | 1.00 ms | 1.59 ms | 1.55 ms | -1.14 ms | 97.00 us | -236.00 us | -547.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.73 ms | mixed | 1.03 ms | 1.57 ms | 1.13 ms | -726.00 us | 73.00 us | -218.00 us | -129.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.67 ms | mixed | 1.03 ms | 1.43 ms | 1.21 ms | -667.00 us | 68.00 us | -78.00 us | -206.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 3.39 ms | ccl_bound | 1.01 ms | 1.48 ms | 891.00 us | -386.00 us | 89.00 us | -133.00 us | 109.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.70 ms | mixed | 1.05 ms | 1.59 ms | 1.06 ms | -703.00 us | 52.00 us | -245.00 us | -58.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 3.33 ms | ccl_bound | 1.02 ms | 1.53 ms | 783.00 us | -334.00 us | 80.00 us | -180.00 us | 217.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 4.67 ms | mixed | 1.02 ms | 1.89 ms | 1.76 ms | -1.67 ms | 82.00 us | -539.00 us | -761.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 3.35 ms | ccl_bound | 1.06 ms | 1.68 ms | 608.00 us | -353.00 us | 39.00 us | -334.00 us | 392.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.84 ms | mixed | 1.02 ms | 1.67 ms | 1.15 ms | -838.00 us | 83.00 us | -316.00 us | -153.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.64 ms | ccl_bound | 1.04 ms | 1.66 ms | 938.00 us | -637.00 us | 59.00 us | -307.00 us | 62.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 3.34 ms | ccl_bound | 1.01 ms | 1.61 ms | 718.00 us | -340.00 us | 94.00 us | -264.00 us | 282.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 3.39 ms | ccl_bound | 1.00 ms | 1.61 ms | 774.00 us | -389.00 us | 98.00 us | -262.00 us | 226.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.63 ms | mixed | 1.00 ms | 1.58 ms | 1.05 ms | -635.00 us | 96.00 us | -231.00 us | -49.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 4.14 ms | mixed | 1.00 ms | 1.59 ms | 1.55 ms | -1.14 ms | 97.00 us | -236.00 us | -547.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.70 ms | mixed | 1.05 ms | 1.59 ms | 1.06 ms | -703.00 us | 52.00 us | -245.00 us | -58.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 3.06 ms | ccl_bound | 1.00 ms | 1.57 ms | 494.00 us | -65.00 us | 97.00 us | -216.00 us | 506.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.73 ms | mixed | 1.03 ms | 1.57 ms | 1.13 ms | -726.00 us | 73.00 us | -218.00 us | -129.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.78 ms | mixed | 1.01 ms | 1.54 ms | 1.22 ms | -776.00 us | 85.00 us | -189.00 us | -221.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 3.33 ms | ccl_bound | 1.02 ms | 1.53 ms | 783.00 us | -334.00 us | 80.00 us | -180.00 us | 217.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 3.43 ms | ccl_bound | 1.02 ms | 1.56 ms | 852.00 us | -432.00 us | 78.00 us | -208.00 us | 148.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 4.01 ms | mixed | 1.06 ms | 1.58 ms | 1.37 ms | -1.01 ms | 39.00 us | -234.00 us | -367.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.90 ms | mixed | 1.02 ms | 1.51 ms | 1.36 ms | -899.00 us | 78.00 us | -161.00 us | -365.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 3.44 ms | ccl_bound | 1.06 ms | 1.53 ms | 852.00 us | -445.00 us | 42.00 us | -184.00 us | 148.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 3.60 ms | ccl_bound | 1.00 ms | 1.82 ms | 778.00 us | -598.00 us | 98.00 us | -467.00 us | 222.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 3.39 ms | ccl_bound | 1.01 ms | 1.48 ms | 891.00 us | -386.00 us | 89.00 us | -133.00 us | 109.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 3.39 ms | ccl_bound | 1.01 ms | 1.46 ms | 915.00 us | -387.00 us | 92.00 us | -114.00 us | 85.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

