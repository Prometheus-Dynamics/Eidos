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
| estimated_total | 2.82 ms | 2.79 ms | 3.37 ms | 5.14 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.03 ms | 1.01 ms | 1.14 ms | 1.47 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.16 ms | 1.13 ms | 1.42 ms | 3.34 ms |
| run_length_ccl_scan | 1.13 ms | 1.10 ms | 1.39 ms | 3.31 ms |
| run_length_ccl_finalize | 26.90 us | 26.00 us | 37.09 us | 47.55 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.90 us | 26.00 us | 37.09 us | 47.55 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 634.29 us | 614.52 us | 1.07 ms | 1.60 ms |
| roi_decode | 10.37 us | 9.33 us | 20.48 us | 37.50 us |
| roi_prefilter_candidate_decode_total | 645.23 us | 621.82 us | 1.08 ms | 1.61 ms |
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
| > 2.50 ms | 166 |
| > 3.00 ms | 45 |
| > 3.50 ms | 7 |
| > 4.00 ms | 1 |
| real max | 5.14 ms |
| diagnostic max without single slowest frame | 3.99 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 5 |
| ccl_bound | 7 |
| roi_bound | 10 |
| mixed | 5 |
| aggregate_under_stage_targets | 18 |
| total | 45 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 5 |
| ccl | 7 |
| roi | 10 |
| mask+ccl | 2 |
| mask+roi | 0 |
| ccl+roi | 1 |
| mask+ccl+roi | 2 |
| aggregate_under_stage_targets | 18 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 45 |
| avg_zero_quad_area_share | 74.97% |
| avg_zero_quad_time_share | 69.88% |
| frames_zero_quad_area_ge_75pct | 27 |
| frames_zero_quad_time_ge_75pct | 21 |
| avg_zero_quad_rois | 7.29 |

| Cause | Frames | Avg ROIs | Avg Merged Area | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 5 | 8.20 | 21559.20 | 6.60 | 76.59% | 73.21% | 1 |
| ccl_bound | 7 | 8.57 | 17772.86 | 7.29 | 89.79% | 78.83% | 6 |
| roi_bound | 10 | 10.30 | 39008.40 | 7.90 | 72.48% | 66.13% | 4 |
| mixed | 5 | 10.60 | 25937.00 | 8.60 | 83.87% | 76.98% | 4 |
| aggregate_under_stage_targets | 18 | 9.83 | 27591.22 | 6.78 | 67.68% | 65.60% | 6 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 15 | 5.14 ms | 1.14 ms | 3.34 ms | 666.00 us | 16978 | 21.42% | 76.15% | 2.41% | 7 | 22012 | 7 | 22012 | 5832 | 5 | 59.04% | 59.75% | 3161 |
| ccl | 15 | 5.14 ms | 1.14 ms | 3.34 ms | 666.00 us | 16978 | 21.42% | 76.15% | 2.41% | 7 | 22012 | 7 | 22012 | 5832 | 5 | 59.04% | 59.75% | 3161 |
| roi | 3 | 3.74 ms | 1.05 ms | 1.08 ms | 1.60 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.34% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 15 | 5.14 ms | 3.34 ms | 666.00 us | 16978 | 3638 | 12930 | 410 | 21.42% | 76.15% | 2.41% | 7 | 22012 | 7 | 22012 | 5832 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 15 | 5.14 ms | 3.34 ms | 666.00 us | 16978 | 3638 | 12930 | 410 | 21.42% | 76.15% | 2.41% | 7 | 22012 | 7 | 22012 | 5832 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.74 ms | 1.08 ms | 1.60 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.74 ms | 1.05 ms | 1.08 ms | 1.60 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.34% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 70 | 3.76 ms | 999.00 us | 1.30 ms | 1.46 ms | 10 | 25338 | 10 | 25338 | 2533 | 3900 | 9 | 91.28% | 87.55% | 1 | 4667 | 17116 | 29.84% | 67.72% | 2.43% |
| 20 | 3.51 ms | 1.04 ms | 1.21 ms | 1.26 ms | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 67.35% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 161 | 3.37 ms | 1.01 ms | 1.14 ms | 1.22 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 41.52% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.23 ms | 999.00 us | 1.02 ms | 1.20 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 75.83% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.17 ms | 1.02 ms | 1.04 ms | 1.11 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 66.90% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 77 | 3.03 ms | 1.00 ms | 986.00 us | 1.04 ms | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 68.80% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.60 ms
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
- roi_time: 1.60 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 392.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.43% | 31.60% |
| 2 | 337.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.00% | 25.59% |
| 3 | 114.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.10% | 7.12% |
| 4 | 90.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.61% | 5.47% |
| 5 | 87.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.42% | 5.21% |
| 6 | 65.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.05% | 4.01% |
| 7 | 61.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.80% | 4.05% |
| 8 | 60.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.74% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 72.79 ms | 81.66% | 367 | 16.34 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 89.13 ms | 65.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.04 ms | 62.87% | 72 | 5.93 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 15.96 ms | 119.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.34 ms | 70.99% | 2 | 956.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.30 ms | 412.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 630.00 us | 3440 | 706 | 20.52% | 132 | 677 | 1 | 39 | 0.73% | 0.73% |
| 2 | 487.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 1.31% |
| 3 | 431.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 1.81% |
| 4 | 429.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.50% | 2.32% |
| 5 | 392.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.78% |
| 6 | 366.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 3.21% |
| 7 | 341.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.61% |
| 8 | 337.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.39% | 4.00% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.74 ms | 1.60 ms | 1.37 ms | 85.34% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 70 | 3.76 ms | 1.46 ms | 1.28 ms | 87.55% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |
| 3 | 38 | 3.99 ms | 1.18 ms | 992.00 us | 84.35% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 199 | 3.23 ms | 1.20 ms | 913.00 us | 75.83% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 5 | 49 | 3.46 ms | 1.06 ms | 881.00 us | 83.27% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 6 | 27 | 3.85 ms | 1.07 ms | 861.00 us | 80.61% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 20 | 3.51 ms | 1.26 ms | 846.00 us | 67.35% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 8 | 121 | 3.42 ms | 1.14 ms | 837.00 us | 73.16% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 117 | 3.29 ms | 1.07 ms | 818.00 us | 76.16% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 10 | 116 | 3.26 ms | 951.00 us | 800.00 us | 84.12% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 163 | 3.05 ms | 938.00 us | 768.00 us | 81.87% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 9 | 2.96 ms | 877.00 us | 750.00 us | 85.51% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.37 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 70 | 1.28 ms | 9 | 23129 | 9 | 0 | 0 | small |
| 3 | 38 | 992.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 199 | 913.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 5 | 49 | 881.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 6 | 27 | 861.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 20 | 846.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 8 | 121 | 837.00 us | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.67 ms | 214.00 us | 84.00 us | 497.00 us |
| 4-7 | 125 | 672 | 1751330 | 53.86 ms | 430.00 us | 80.00 us | 837.00 us |
| 8-11 | 29 | 259 | 639834 | 20.77 ms | 716.00 us | 80.00 us | 1.37 ms |
| 12+ | 1 | 12 | 26041 | 861.00 us | 861.00 us | 71.00 us | 861.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 40.40 us | 36.00 us | 69.00 us | 246.00 us | 42.74 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 40.08 us | 36.00 us | 69.00 us | 245.00 us | 42.40 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 32.80 us | 30.00 us | 54.00 us | 226.00 us | 34.71 ms |
| quad_filter | 3.53 us | 3.00 us | 5.00 us | 516.00 us | 3.73 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2736 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 3.32 ms | 316.00 us | 1.04 ms | 1.33 ms | 938.00 us | 58.00 us | 16.00 us | 62.00 us | 20882 | 8 | 44015 |
| 169 | 3.26 ms | 264.00 us | 1.00 ms | 1.33 ms | 930.00 us | 100.00 us | 17.00 us | 70.00 us | 20835 | 12 | 29067 |
| 116 | 3.26 ms | 256.00 us | 1.08 ms | 1.23 ms | 951.00 us | 24.00 us | 122.00 us | 49.00 us | 18987 | 6 | 40701 |
| 153 | 3.23 ms | 227.00 us | 1.03 ms | 1.23 ms | 960.00 us | 66.00 us | 117.00 us | 40.00 us | 18634 | 11 | 28666 |
| 155 | 3.13 ms | 133.00 us | 1.02 ms | 1.25 ms | 863.00 us | 79.00 us | 102.00 us | 137.00 us | 18632 | 10 | 27279 |
| 168 | 3.12 ms | 119.00 us | 996.00 us | 1.30 ms | 822.00 us | 104.00 us | 50.00 us | 178.00 us | 20310 | 10 | 25278 |
| 56 | 3.11 ms | 110.00 us | 1.01 ms | 1.24 ms | 858.00 us | 92.00 us | 107.00 us | 142.00 us | 19243 | 10 | 20519 |
| 45 | 3.10 ms | 99.00 us | 1.00 ms | 1.24 ms | 853.00 us | 99.00 us | 107.00 us | 147.00 us | 19890 | 11 | 24303 |
| 173 | 3.08 ms | 76.00 us | 1.05 ms | 1.15 ms | 874.00 us | 51.00 us | 198.00 us | 126.00 us | 17435 | 12 | 27959 |
| 157 | 3.06 ms | 65.00 us | 1.00 ms | 1.11 ms | 956.00 us | 98.00 us | 243.00 us | 44.00 us | 16723 | 12 | 34474 |
| 159 | 3.06 ms | 60.00 us | 1.00 ms | 1.14 ms | 915.00 us | 97.00 us | 209.00 us | 85.00 us | 17262 | 12 | 26828 |
| 68 | 3.06 ms | 58.00 us | 1.03 ms | 1.33 ms | 699.00 us | 74.00 us | 18.00 us | 301.00 us | 18358 | 9 | 19327 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 13 | 289.49 | 2143 |
| mask_excess_over_stage_target_us | 0 | 28.93 | 365 |
| ccl_excess_over_stage_target_us | 0 | 81.13 | 1988 |
| roi_excess_over_stage_target_us | 0 | 54.87 | 604 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 16 |
| ccl | 14 |
| roi | 15 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 15 | 5.14 ms | mixed | 1.14 ms | 3.34 ms | 666.00 us | -2.14 ms | -37.00 us | -1.99 ms | 334.00 us | 3161 | 7 | 7 | 22012 | 5 | 59.04% | 59.75% | 2 | 0 | 16978 | 3638 | 12930 | 410 | 16158 | 13859 | 13859 | 0 | 0 | 519 | 477 |
| 38 | 3.99 ms | mixed | 1.15 ms | 1.66 ms | 1.18 ms | -988.00 us | -49.00 us | -311.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.35% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 27 | 3.85 ms | mixed | 1.23 ms | 1.56 ms | 1.07 ms | -851.00 us | -127.00 us | -206.00 us | -68.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.61% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 70 | 3.76 ms | roi_bound | 999.00 us | 1.30 ms | 1.46 ms | -764.00 us | 101.00 us | 49.00 us | -463.00 us | 4667 | 10 | 10 | 25338 | 9 | 91.28% | 87.55% | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 3 | 3.74 ms | roi_bound | 1.05 ms | 1.08 ms | 1.60 ms | -740.00 us | 48.00 us | 267.00 us | -604.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.34% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 51 | 3.56 ms | mixed | 1.47 ms | 1.42 ms | 673.00 us | -563.00 us | -365.00 us | -74.00 us | 327.00 us | 5086 | 8 | 8 | 18143 | 6 | 84.70% | 76.96% | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 20 | 3.51 ms | roi_bound | 1.04 ms | 1.21 ms | 1.26 ms | -507.00 us | 60.00 us | 141.00 us | -256.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 67.35% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.46 ms | mixed | 1.04 ms | 1.36 ms | 1.06 ms | -462.00 us | 57.00 us | -10.00 us | -58.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.27% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 121 | 3.42 ms | roi_bound | 998.00 us | 1.28 ms | 1.14 ms | -422.00 us | 102.00 us | 71.00 us | -144.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.16% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 161 | 3.37 ms | roi_bound | 1.01 ms | 1.14 ms | 1.22 ms | -367.00 us | 91.00 us | 209.00 us | -216.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.52% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 124 | 3.32 ms | aggregate_under_stage_targets | 1.04 ms | 1.33 ms | 938.00 us | -316.00 us | 58.00 us | 16.00 us | 62.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.08% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 34 | 3.30 ms | ccl_bound | 1.05 ms | 1.41 ms | 833.00 us | -297.00 us | 49.00 us | -62.00 us | 167.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.66% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 117 | 3.29 ms | roi_bound | 1.02 ms | 1.20 ms | 1.07 ms | -295.00 us | 80.00 us | 149.00 us | -74.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.16% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 154 | 3.29 ms | mask_bound | 1.33 ms | 1.31 ms | 651.00 us | -289.00 us | -230.00 us | 43.00 us | 349.00 us | 5414 | 7 | 7 | 20709 | 5 | 59.69% | 61.75% | 2 | 1 | 19032 | 5978 | 12498 | 556 | 18213 | 13692 | 13692 | 0 | 0 | 638 | 564 |
| 30 | 3.28 ms | ccl_bound | 1.00 ms | 1.53 ms | 748.00 us | -284.00 us | 97.00 us | -181.00 us | 252.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 86.22% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 0 | 3.28 ms | mask_bound | 1.29 ms | 1.19 ms | 793.00 us | -276.00 us | -194.00 us | 162.00 us | 207.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 72.76% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 28 | 3.27 ms | ccl_bound | 1.02 ms | 1.49 ms | 765.00 us | -268.00 us | 83.00 us | -135.00 us | 235.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 79.60% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 32 | 3.27 ms | ccl_bound | 1.01 ms | 1.90 ms | 353.00 us | -265.00 us | 85.00 us | -546.00 us | 647.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.13% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 1.00 ms | 1.33 ms | 930.00 us | -264.00 us | 100.00 us | 17.00 us | 70.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.55% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 116 | 3.26 ms | aggregate_under_stage_targets | 1.08 ms | 1.23 ms | 951.00 us | -256.00 us | 24.00 us | 122.00 us | 49.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.12% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 51 | 3.56 ms | mixed | 1.47 ms | 1.42 ms | 673.00 us | -563.00 us | -365.00 us | -74.00 us | 327.00 us | 5086 | 8 | 8 | 18143 | 6 | 84.70% | 76.96% | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 16 | 3.03 ms | mask_bound | 1.36 ms | 1.07 ms | 594.00 us | -34.00 us | -264.00 us | 275.00 us | 406.00 us | 3090 | 8 | 8 | 17698 | 8 | 100.00% | 87.71% | 0 | 0 | 16747 | 3600 | 12711 | 436 | 15931 | 13683 | 13683 | 0 | 0 | 536 | 510 |
| 175 | 2.96 ms | on_target | 1.34 ms | 1.06 ms | 551.00 us | 45.00 us | -245.00 us | 292.00 us | 449.00 us | 3682 | 8 | 8 | 18684 | 5 | 47.97% | 53.72% | 3 | 1 | 16171 | 4265 | 11367 | 539 | 15332 | 12571 | 12571 | 0 | 0 | 665 | 583 |
| 154 | 3.29 ms | mask_bound | 1.33 ms | 1.31 ms | 651.00 us | -289.00 us | -230.00 us | 43.00 us | 349.00 us | 5414 | 7 | 7 | 20709 | 5 | 59.69% | 61.75% | 2 | 1 | 19032 | 5978 | 12498 | 556 | 18213 | 13692 | 13692 | 0 | 0 | 638 | 564 |
| 102 | 2.48 ms | on_target | 1.30 ms | 950.00 us | 229.00 us | 521.00 us | -199.00 us | 400.00 us | 771.00 us | 3167 | 3 | 3 | 8758 | 1 | 29.02% | 35.37% | 2 | 2 | 14286 | 3561 | 10354 | 371 | 13454 | 11150 | 11150 | 0 | 0 | 425 | 394 |
| 0 | 3.28 ms | mask_bound | 1.29 ms | 1.19 ms | 793.00 us | -276.00 us | -194.00 us | 162.00 us | 207.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 72.76% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 193 | 2.99 ms | on_target | 1.28 ms | 1.13 ms | 587.00 us | 6.00 us | -178.00 us | 221.00 us | 413.00 us | 3805 | 7 | 7 | 19508 | 3 | 30.17% | 33.73% | 4 | 2 | 16845 | 4370 | 11924 | 551 | 16014 | 13125 | 13125 | 0 | 0 | 650 | 565 |
| 27 | 3.85 ms | mixed | 1.23 ms | 1.56 ms | 1.07 ms | -851.00 us | -127.00 us | -206.00 us | -68.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.61% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 38 | 3.99 ms | mixed | 1.15 ms | 1.66 ms | 1.18 ms | -988.00 us | -49.00 us | -311.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.35% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 15 | 5.14 ms | mixed | 1.14 ms | 3.34 ms | 666.00 us | -2.14 ms | -37.00 us | -1.99 ms | 334.00 us | 3161 | 7 | 7 | 22012 | 5 | 59.04% | 59.75% | 2 | 0 | 16978 | 3638 | 12930 | 410 | 16158 | 13859 | 13859 | 0 | 0 | 519 | 477 |
| 171 | 3.24 ms | mask_bound | 1.13 ms | 1.27 ms | 837.00 us | -240.00 us | -31.00 us | 80.00 us | 163.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.41% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 8 | 2.48 ms | on_target | 1.13 ms | 1.03 ms | 319.00 us | 523.00 us | -26.00 us | 318.00 us | 681.00 us | 2813 | 5 | 5 | 8815 | 4 | 88.39% | 78.05% | 1 | 0 | 16706 | 3285 | 12986 | 435 | 15878 | 13938 | 13938 | 0 | 0 | 517 | 472 |
| 92 | 3.07 ms | mask_bound | 1.10 ms | 1.16 ms | 798.00 us | -67.00 us | -5.00 us | 187.00 us | 202.00 us | 5019 | 8 | 8 | 23545 | 6 | 76.14% | 74.43% | 2 | 2 | 17707 | 5469 | 11817 | 421 | 16897 | 12728 | 12728 | 0 | 0 | 490 | 450 |
| 172 | 3.02 ms | aggregate_under_stage_targets | 1.09 ms | 1.24 ms | 685.00 us | -16.00 us | 14.00 us | 107.00 us | 315.00 us | 5044 | 7 | 7 | 19249 | 4 | 43.21% | 46.42% | 3 | 1 | 18059 | 5558 | 11969 | 532 | 17264 | 13101 | 13101 | 0 | 0 | 600 | 514 |
| 132 | 2.44 ms | on_target | 1.08 ms | 965.00 us | 388.00 us | 562.00 us | 16.00 us | 385.00 us | 612.00 us | 3074 | 5 | 5 | 13836 | 3 | 51.28% | 57.21% | 2 | 2 | 13915 | 3556 | 9893 | 466 | 13109 | 10893 | 10893 | 0 | 0 | 534 | 482 |
| 116 | 3.26 ms | aggregate_under_stage_targets | 1.08 ms | 1.23 ms | 951.00 us | -256.00 us | 24.00 us | 122.00 us | 49.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.12% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 93 | 2.54 ms | on_target | 1.07 ms | 1.19 ms | 277.00 us | 460.00 us | 26.00 us | 162.00 us | 723.00 us | 5188 | 4 | 4 | 10258 | 1 | 18.16% | 19.85% | 3 | 2 | 18169 | 5662 | 12065 | 442 | 17343 | 13012 | 13012 | 0 | 0 | 505 | 474 |
| 115 | 2.97 ms | on_target | 1.06 ms | 1.24 ms | 667.00 us | 30.00 us | 36.00 us | 113.00 us | 333.00 us | 5110 | 6 | 6 | 24125 | 4 | 73.28% | 71.06% | 2 | 2 | 19216 | 5677 | 13005 | 534 | 18392 | 14145 | 14145 | 0 | 0 | 606 | 567 |
| 71 | 2.82 ms | on_target | 1.06 ms | 1.10 ms | 663.00 us | 180.00 us | 41.00 us | 253.00 us | 337.00 us | 4170 | 8 | 8 | 18936 | 7 | 88.08% | 78.73% | 1 | 0 | 15944 | 4591 | 10960 | 393 | 15120 | 11809 | 11809 | 0 | 0 | 456 | 421 |
| 88 | 2.60 ms | on_target | 1.06 ms | 948.00 us | 594.00 us | 399.00 us | 41.00 us | 402.00 us | 406.00 us | 3313 | 7 | 7 | 18019 | 5 | 71.14% | 72.72% | 2 | 1 | 14476 | 3749 | 10331 | 396 | 13683 | 11207 | 11207 | 0 | 0 | 480 | 436 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 15 | 5.14 ms | mixed | 1.14 ms | 3.34 ms | 666.00 us | -2.14 ms | -37.00 us | -1.99 ms | 334.00 us | 3161 | 7 | 7 | 22012 | 5 | 59.04% | 59.75% | 2 | 0 | 16978 | 3638 | 12930 | 410 | 16158 | 13859 | 13859 | 0 | 0 | 519 | 477 |
| 32 | 3.27 ms | ccl_bound | 1.01 ms | 1.90 ms | 353.00 us | -265.00 us | 85.00 us | -546.00 us | 647.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.13% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 38 | 3.99 ms | mixed | 1.15 ms | 1.66 ms | 1.18 ms | -988.00 us | -49.00 us | -311.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.35% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 27 | 3.85 ms | mixed | 1.23 ms | 1.56 ms | 1.07 ms | -851.00 us | -127.00 us | -206.00 us | -68.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.61% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 30 | 3.28 ms | ccl_bound | 1.00 ms | 1.53 ms | 748.00 us | -284.00 us | 97.00 us | -181.00 us | 252.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 86.22% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 28 | 3.27 ms | ccl_bound | 1.02 ms | 1.49 ms | 765.00 us | -268.00 us | 83.00 us | -135.00 us | 235.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 79.60% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 39 | 2.90 ms | on_target | 1.01 ms | 1.48 ms | 412.00 us | 99.00 us | 93.00 us | -132.00 us | 588.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.99% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 37 | 3.08 ms | ccl_bound | 1.01 ms | 1.44 ms | 629.00 us | -85.00 us | 89.00 us | -94.00 us | 371.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.62% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.93 ms | on_target | 1.00 ms | 1.43 ms | 495.00 us | 73.00 us | 96.00 us | -77.00 us | 505.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.98% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 51 | 3.56 ms | mixed | 1.47 ms | 1.42 ms | 673.00 us | -563.00 us | -365.00 us | -74.00 us | 327.00 us | 5086 | 8 | 8 | 18143 | 6 | 84.70% | 76.96% | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 31 | 2.95 ms | on_target | 1.01 ms | 1.42 ms | 523.00 us | 47.00 us | 93.00 us | -72.00 us | 477.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.11% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 34 | 3.30 ms | ccl_bound | 1.05 ms | 1.41 ms | 833.00 us | -297.00 us | 49.00 us | -62.00 us | 167.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.66% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 35 | 3.03 ms | ccl_bound | 1.02 ms | 1.38 ms | 634.00 us | -33.00 us | 80.00 us | -28.00 us | 366.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 77.91% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 40 | 2.97 ms | on_target | 1.02 ms | 1.37 ms | 572.00 us | 30.00 us | 77.00 us | -24.00 us | 428.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.10% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 36 | 3.16 ms | ccl_bound | 1.03 ms | 1.37 ms | 765.00 us | -160.00 us | 73.00 us | -16.00 us | 235.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.69% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 33 | 2.96 ms | on_target | 1.05 ms | 1.36 ms | 553.00 us | 35.00 us | 51.00 us | -12.00 us | 447.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.35% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 49 | 3.46 ms | mixed | 1.04 ms | 1.36 ms | 1.06 ms | -462.00 us | 57.00 us | -10.00 us | -58.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.27% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 52 | 2.89 ms | on_target | 1.04 ms | 1.35 ms | 496.00 us | 109.00 us | 62.00 us | -5.00 us | 504.00 us | 5111 | 6 | 6 | 10659 | 3 | 57.51% | 46.16% | 3 | 0 | 19970 | 5638 | 13860 | 472 | 19176 | 14902 | 14902 | 0 | 0 | 570 | 527 |
| 53 | 2.97 ms | on_target | 1.03 ms | 1.33 ms | 612.00 us | 26.00 us | 74.00 us | 15.00 us | 388.00 us | 5421 | 8 | 8 | 16169 | 7 | 90.36% | 81.20% | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 124 | 3.32 ms | aggregate_under_stage_targets | 1.04 ms | 1.33 ms | 938.00 us | -316.00 us | 58.00 us | 16.00 us | 62.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.08% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.74 ms | roi_bound | 1.05 ms | 1.08 ms | 1.60 ms | -740.00 us | 48.00 us | 267.00 us | -604.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.34% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 70 | 3.76 ms | roi_bound | 999.00 us | 1.30 ms | 1.46 ms | -764.00 us | 101.00 us | 49.00 us | -463.00 us | 4667 | 10 | 10 | 25338 | 9 | 91.28% | 87.55% | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 20 | 3.51 ms | roi_bound | 1.04 ms | 1.21 ms | 1.26 ms | -507.00 us | 60.00 us | 141.00 us | -256.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 67.35% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 161 | 3.37 ms | roi_bound | 1.01 ms | 1.14 ms | 1.22 ms | -367.00 us | 91.00 us | 209.00 us | -216.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.52% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.23 ms | roi_bound | 999.00 us | 1.02 ms | 1.20 ms | -227.00 us | 101.00 us | 327.00 us | -204.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 75.83% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.99 ms | mixed | 1.15 ms | 1.66 ms | 1.18 ms | -988.00 us | -49.00 us | -311.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.35% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 3.42 ms | roi_bound | 998.00 us | 1.28 ms | 1.14 ms | -422.00 us | 102.00 us | 71.00 us | -144.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.16% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 3.17 ms | roi_bound | 1.02 ms | 1.04 ms | 1.11 ms | -170.00 us | 83.00 us | 313.00 us | -115.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.90% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.29 ms | roi_bound | 1.02 ms | 1.20 ms | 1.07 ms | -295.00 us | 80.00 us | 149.00 us | -74.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.16% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 27 | 3.85 ms | mixed | 1.23 ms | 1.56 ms | 1.07 ms | -851.00 us | -127.00 us | -206.00 us | -68.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.61% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 49 | 3.46 ms | mixed | 1.04 ms | 1.36 ms | 1.06 ms | -462.00 us | 57.00 us | -10.00 us | -58.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.27% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 3.21 ms | roi_bound | 1.00 ms | 1.16 ms | 1.05 ms | -205.00 us | 99.00 us | 192.00 us | -46.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.73% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 77 | 3.03 ms | roi_bound | 1.00 ms | 986.00 us | 1.04 ms | -32.00 us | 100.00 us | 364.00 us | -45.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 68.80% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 150 | 2.99 ms | on_target | 1.01 ms | 998.00 us | 977.00 us | 13.00 us | 90.00 us | 352.00 us | 23.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.56% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 3.23 ms | aggregate_under_stage_targets | 1.03 ms | 1.23 ms | 960.00 us | -227.00 us | 66.00 us | 117.00 us | 40.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.33% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 157 | 3.06 ms | aggregate_under_stage_targets | 1.00 ms | 1.11 ms | 956.00 us | -65.00 us | 98.00 us | 243.00 us | 44.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 58.57% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 116 | 3.26 ms | aggregate_under_stage_targets | 1.08 ms | 1.23 ms | 951.00 us | -256.00 us | 24.00 us | 122.00 us | 49.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.12% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 124 | 3.32 ms | aggregate_under_stage_targets | 1.04 ms | 1.33 ms | 938.00 us | -316.00 us | 58.00 us | 16.00 us | 62.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.08% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 163 | 3.05 ms | aggregate_under_stage_targets | 1.03 ms | 1.08 ms | 938.00 us | -54.00 us | 71.00 us | 265.00 us | 62.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 81.87% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 1.00 ms | 1.33 ms | 930.00 us | -264.00 us | 100.00 us | 17.00 us | 70.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.55% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.42 ms | roi_bound | 998.00 us | 1.28 ms | 1.14 ms | -422.00 us | 102.00 us | 71.00 us | -144.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.16% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.74 ms | roi_bound | 1.05 ms | 1.08 ms | 1.60 ms | -740.00 us | 48.00 us | 267.00 us | -604.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.34% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.29 ms | roi_bound | 1.02 ms | 1.20 ms | 1.07 ms | -295.00 us | 80.00 us | 149.00 us | -74.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.16% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.32 ms | aggregate_under_stage_targets | 1.04 ms | 1.33 ms | 938.00 us | -316.00 us | 58.00 us | 16.00 us | 62.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.08% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 3.00 ms | on_target | 1.02 ms | 1.06 ms | 916.00 us | 2.00 us | 83.00 us | 286.00 us | 84.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 64.73% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.97 ms | on_target | 993.00 us | 1.14 ms | 835.00 us | 30.00 us | 107.00 us | 209.00 us | 165.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 57.24% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.26 ms | aggregate_under_stage_targets | 1.08 ms | 1.23 ms | 951.00 us | -256.00 us | 24.00 us | 122.00 us | 49.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.12% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.37 ms | roi_bound | 1.01 ms | 1.14 ms | 1.22 ms | -367.00 us | 91.00 us | 209.00 us | -216.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.52% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.83 ms | on_target | 995.00 us | 1.03 ms | 805.00 us | 172.00 us | 105.00 us | 322.00 us | 195.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 61.73% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.23 ms | roi_bound | 999.00 us | 1.02 ms | 1.20 ms | -227.00 us | 101.00 us | 327.00 us | -204.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 75.83% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.21 ms | roi_bound | 1.00 ms | 1.16 ms | 1.05 ms | -205.00 us | 99.00 us | 192.00 us | -46.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.73% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.17 ms | roi_bound | 1.02 ms | 1.04 ms | 1.11 ms | -170.00 us | 83.00 us | 313.00 us | -115.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.90% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.06 ms | aggregate_under_stage_targets | 1.00 ms | 1.11 ms | 956.00 us | -65.00 us | 98.00 us | 243.00 us | 44.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 58.57% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.51 ms | roi_bound | 1.04 ms | 1.21 ms | 1.26 ms | -507.00 us | 60.00 us | 141.00 us | -256.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 67.35% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.46 ms | mixed | 1.04 ms | 1.36 ms | 1.06 ms | -462.00 us | 57.00 us | -10.00 us | -58.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.27% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.99 ms | mixed | 1.15 ms | 1.66 ms | 1.18 ms | -988.00 us | -49.00 us | -311.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.35% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.89 ms | on_target | 997.00 us | 1.03 ms | 868.00 us | 106.00 us | 103.00 us | 323.00 us | 132.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 86.05% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.99 ms | on_target | 1.01 ms | 998.00 us | 977.00 us | 13.00 us | 90.00 us | 352.00 us | 23.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.56% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.80 ms | on_target | 1.01 ms | 1.05 ms | 740.00 us | 199.00 us | 88.00 us | 302.00 us | 260.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 52.29% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 1.00 ms | 1.33 ms | 930.00 us | -264.00 us | 100.00 us | 17.00 us | 70.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.55% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.99 ms | mixed | 1.15 ms | 1.66 ms | 1.18 ms | -988.00 us | -49.00 us | -311.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.35% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.90 ms | on_target | 1.01 ms | 1.48 ms | 412.00 us | 99.00 us | 93.00 us | -132.00 us | 588.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.99% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.27 ms | ccl_bound | 1.02 ms | 1.49 ms | 765.00 us | -268.00 us | 83.00 us | -135.00 us | 235.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 79.60% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.93 ms | on_target | 1.00 ms | 1.43 ms | 495.00 us | 73.00 us | 96.00 us | -77.00 us | 505.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.98% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.08 ms | ccl_bound | 1.01 ms | 1.44 ms | 629.00 us | -85.00 us | 89.00 us | -94.00 us | 371.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.62% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.95 ms | on_target | 1.01 ms | 1.42 ms | 523.00 us | 47.00 us | 93.00 us | -72.00 us | 477.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.11% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 1.00 ms | 1.33 ms | 930.00 us | -264.00 us | 100.00 us | 17.00 us | 70.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.55% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.28 ms | ccl_bound | 1.00 ms | 1.53 ms | 748.00 us | -284.00 us | 97.00 us | -181.00 us | 252.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 86.22% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.97 ms | on_target | 1.02 ms | 1.37 ms | 572.00 us | 30.00 us | 77.00 us | -24.00 us | 428.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.10% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.32 ms | aggregate_under_stage_targets | 1.04 ms | 1.33 ms | 938.00 us | -316.00 us | 58.00 us | 16.00 us | 62.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.08% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.12 ms | aggregate_under_stage_targets | 996.00 us | 1.30 ms | 822.00 us | -119.00 us | 104.00 us | 50.00 us | 178.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.42% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 3.27 ms | ccl_bound | 1.01 ms | 1.90 ms | 353.00 us | -265.00 us | 85.00 us | -546.00 us | 647.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.13% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.90 ms | on_target | 999.00 us | 1.32 ms | 571.00 us | 105.00 us | 101.00 us | 26.00 us | 429.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.19% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.90 ms | on_target | 1.01 ms | 1.28 ms | 616.00 us | 95.00 us | 93.00 us | 68.00 us | 384.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 54.70% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.85 ms | mixed | 1.23 ms | 1.56 ms | 1.07 ms | -851.00 us | -127.00 us | -206.00 us | -68.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.61% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.16 ms | ccl_bound | 1.03 ms | 1.37 ms | 765.00 us | -160.00 us | 73.00 us | -16.00 us | 235.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.69% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.24 ms | mask_bound | 1.13 ms | 1.27 ms | 837.00 us | -240.00 us | -31.00 us | 80.00 us | 163.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.41% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.92 ms | on_target | 999.00 us | 1.31 ms | 615.00 us | 75.00 us | 101.00 us | 40.00 us | 385.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.66% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.03 ms | ccl_bound | 1.02 ms | 1.38 ms | 634.00 us | -33.00 us | 80.00 us | -28.00 us | 366.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 77.91% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.96 ms | on_target | 1.05 ms | 1.36 ms | 553.00 us | 35.00 us | 51.00 us | -12.00 us | 447.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.35% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.99 ms | mixed | 1.15 ms | 1.66 ms | 1.18 ms | -988.00 us | -49.00 us | -311.00 us | -176.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.35% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.90 ms | on_target | 1.01 ms | 1.48 ms | 412.00 us | 99.00 us | 93.00 us | -132.00 us | 588.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.99% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.27 ms | ccl_bound | 1.02 ms | 1.49 ms | 765.00 us | -268.00 us | 83.00 us | -135.00 us | 235.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 79.60% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.08 ms | ccl_bound | 1.01 ms | 1.44 ms | 629.00 us | -85.00 us | 89.00 us | -94.00 us | 371.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.62% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.93 ms | on_target | 1.00 ms | 1.43 ms | 495.00 us | 73.00 us | 96.00 us | -77.00 us | 505.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.98% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.95 ms | on_target | 1.01 ms | 1.42 ms | 523.00 us | 47.00 us | 93.00 us | -72.00 us | 477.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.11% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.28 ms | ccl_bound | 1.00 ms | 1.53 ms | 748.00 us | -284.00 us | 97.00 us | -181.00 us | 252.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 86.22% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.85 ms | mixed | 1.23 ms | 1.56 ms | 1.07 ms | -851.00 us | -127.00 us | -206.00 us | -68.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 80.61% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.03 ms | ccl_bound | 1.02 ms | 1.38 ms | 634.00 us | -33.00 us | 80.00 us | -28.00 us | 366.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 77.91% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 3.27 ms | ccl_bound | 1.01 ms | 1.90 ms | 353.00 us | -265.00 us | 85.00 us | -546.00 us | 647.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.13% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.16 ms | ccl_bound | 1.03 ms | 1.37 ms | 765.00 us | -160.00 us | 73.00 us | -16.00 us | 235.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.69% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.30 ms | ccl_bound | 1.05 ms | 1.41 ms | 833.00 us | -297.00 us | 49.00 us | -62.00 us | 167.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.66% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.96 ms | on_target | 1.05 ms | 1.36 ms | 553.00 us | 35.00 us | 51.00 us | -12.00 us | 447.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.35% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.97 ms | on_target | 1.02 ms | 1.37 ms | 572.00 us | 30.00 us | 77.00 us | -24.00 us | 428.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.10% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.32 ms | aggregate_under_stage_targets | 1.04 ms | 1.33 ms | 938.00 us | -316.00 us | 58.00 us | 16.00 us | 62.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.08% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.26 ms | aggregate_under_stage_targets | 1.00 ms | 1.33 ms | 930.00 us | -264.00 us | 100.00 us | 17.00 us | 70.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.55% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.90 ms | on_target | 999.00 us | 1.32 ms | 571.00 us | 105.00 us | 101.00 us | 26.00 us | 429.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.19% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.82 ms | on_target | 1.00 ms | 1.31 ms | 501.00 us | 182.00 us | 96.00 us | 39.00 us | 499.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.25% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.92 ms | on_target | 999.00 us | 1.31 ms | 615.00 us | 75.00 us | 101.00 us | 40.00 us | 385.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.66% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.89 ms | on_target | 999.00 us | 1.29 ms | 598.00 us | 113.00 us | 101.00 us | 62.00 us | 402.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 70.56% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

