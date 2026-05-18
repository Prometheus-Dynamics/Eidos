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
| estimated_total | 929.58 us | 917.06 us | 1.15 ms | 1.51 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 259.89 us | 254.73 us | 285.79 us | 703.71 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 416.83 us | 407.22 us | 517.94 us | 633.45 us |
| run_length_ccl_scan | 400.81 us | 391.36 us | 497.74 us | 611.73 us |
| run_length_ccl_finalize | 15.64 us | 15.25 us | 21.62 us | 25.40 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 15.64 us | 15.25 us | 21.62 us | 25.40 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 252.85 us | 243.42 us | 411.38 us | 767.00 us |
| roi_decode | 3.84 us | 3.45 us | 7.35 us | 11.55 us |
| roi_prefilter_candidate_decode_total | 256.81 us | 248.10 us | 420.79 us | 775.02 us |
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
| diagnostic max without single slowest frame | 1.46 ms |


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
| total | 0 | 1.51 ms | 703.00 us | 461.00 us | 343.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 65.59% | 3389 |
| ccl | 33 | 1.25 ms | 372.00 us | 633.00 us | 246.00 us | 21711 | 28.81% | 68.77% | 2.40% | 8 | 15495 | 8 | 15495 | 3248 | 5 | 73.74% | 64.22% | 5677 |
| roi | 3 | 1.46 ms | 296.00 us | 392.00 us | 767.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 81.22% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.51 ms | 461.00 us | 343.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 33 | 1.25 ms | 633.00 us | 246.00 us | 21711 | 6256 | 14932 | 523 | 28.81% | 68.77% | 2.40% | 8 | 15495 | 8 | 15495 | 3248 | 3 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.46 ms | 392.00 us | 767.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.46 ms | 296.00 us | 392.00 us | 767.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 81.22% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 1.14 ms | 245.00 us | 405.00 us | 491.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 39.30% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 1.15 ms | 288.00 us | 372.00 us | 484.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 72.93% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 20 | 1.17 ms | 258.00 us | 448.00 us | 466.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 71.45% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 13 | 1.08 ms | 253.00 us | 377.00 us | 453.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 63.79% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 117 | 1.13 ms | 254.00 us | 436.00 us | 443.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 73.13% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 150 | 985.00 us | 249.00 us | 351.00 us | 384.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 73.17% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 77 | 998.00 us | 257.00 us | 362.00 us | 378.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 75.13% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 767.00 us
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
- roi_time: 767.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 159.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 20.73% | 31.60% |
| 2 | 141.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 18.38% | 25.59% |
| 3 | 57.00 us | 1974 | 415 | 21.02% | 92 | 372 | 2 | 40 | 0 | 7.43% | 3.81% |
| 4 | 57.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.43% | 7.12% |
| 5 | 48.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 6.25% | 5.47% |
| 6 | 45.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.86% | 5.21% |
| 7 | 26.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.38% | 4.01% |
| 8 | 24.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.12% | 4.05% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 27.93 ms | 82.22% | 367 | 6.04 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 33.96 ms | 25.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.83 ms | 64.33% | 72 | 2.12 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 5.95 ms | 44.00 us | 7 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 882.00 us | 70.72% | 2 | 365.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.25 ms | 155.00 us | 5 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 195.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.59% | 0.59% |
| 2 | 160.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.49% | 1.08% |
| 3 | 159.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.48% | 1.57% |
| 4 | 156.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.47% | 2.05% |
| 5 | 141.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.43% | 2.48% |
| 6 | 138.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.90% |
| 7 | 126.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.38% | 3.29% |
| 8 | 117.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.35% | 3.65% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.46 ms | 767.00 us | 623.00 us | 81.22% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 1.32 ms | 468.00 us | 381.00 us | 81.41% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 1.15 ms | 484.00 us | 353.00 us | 72.93% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 20 | 1.17 ms | 466.00 us | 333.00 us | 71.45% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 5 | 27 | 1.20 ms | 423.00 us | 330.00 us | 78.01% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 6 | 49 | 1.11 ms | 408.00 us | 325.00 us | 79.65% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 7 | 117 | 1.13 ms | 443.00 us | 324.00 us | 73.13% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 8 | 121 | 1.24 ms | 466.00 us | 317.00 us | 68.02% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 116 | 1.09 ms | 383.00 us | 304.00 us | 79.37% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 7 | 1.01 ms | 369.00 us | 302.00 us | 81.84% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |
| 11 | 70 | 1.05 ms | 371.00 us | 295.00 us | 79.51% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |
| 12 | 9 | 1.01 ms | 357.00 us | 290.00 us | 81.23% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 623.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 381.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 353.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 20 | 333.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 5 | 27 | 330.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 6 | 49 | 325.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 7 | 117 | 324.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 8 | 121 | 317.00 us | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.70 ms | 82.00 us | 32.00 us | 191.00 us |
| 4-7 | 125 | 672 | 1751330 | 20.78 ms | 166.00 us | 30.00 us | 324.00 us |
| 8-11 | 29 | 259 | 639834 | 7.83 ms | 269.00 us | 30.00 us | 623.00 us |
| 12+ | 1 | 12 | 26041 | 330.00 us | 330.00 us | 27.00 us | 330.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 13.32 us | 12.00 us | 24.00 us | 85.00 us | 14.09 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 13.18 us | 12.00 us | 24.00 us | 85.00 us | 13.95 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.84 us | 12.00 us | 23.00 us | 98.00 us | 14.64 ms |
| quad_filter | 1.77 us | 2.00 us | 3.00 us | 11.00 us | 1.88 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.3117 |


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
| 0 | 1.51 ms | on_target | 703.00 us | 461.00 us | 343.00 us | 1.49 ms | 397.00 us | 889.00 us | 657.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 65.59% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 3 | 1.46 ms | on_target | 296.00 us | 392.00 us | 767.00 us | 1.54 ms | 804.00 us | 958.00 us | 233.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.22% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 38 | 1.32 ms | on_target | 248.00 us | 603.00 us | 468.00 us | 1.68 ms | 852.00 us | 747.00 us | 532.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.41% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 33 | 1.25 ms | on_target | 372.00 us | 633.00 us | 246.00 us | 1.75 ms | 728.00 us | 717.00 us | 754.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 64.22% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 121 | 1.24 ms | on_target | 260.00 us | 517.00 us | 466.00 us | 1.76 ms | 840.00 us | 833.00 us | 534.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.02% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 2 | 1.21 ms | on_target | 378.00 us | 597.00 us | 233.00 us | 1.79 ms | 722.00 us | 753.00 us | 767.00 us | 2968 | 6 | 6 | 12247 | 4 | 85.60% | 75.10% | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |
| 27 | 1.20 ms | on_target | 255.00 us | 525.00 us | 423.00 us | 1.80 ms | 845.00 us | 825.00 us | 577.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.01% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 20 | 1.17 ms | on_target | 258.00 us | 448.00 us | 466.00 us | 1.83 ms | 842.00 us | 902.00 us | 534.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.45% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 37 | 1.17 ms | on_target | 318.00 us | 592.00 us | 254.00 us | 1.83 ms | 782.00 us | 758.00 us | 746.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.01% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 124 | 1.15 ms | on_target | 260.00 us | 492.00 us | 392.00 us | 1.85 ms | 840.00 us | 858.00 us | 608.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.36% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 199 | 1.15 ms | on_target | 288.00 us | 372.00 us | 484.00 us | 1.85 ms | 812.00 us | 978.00 us | 516.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 72.93% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 161 | 1.14 ms | on_target | 245.00 us | 405.00 us | 491.00 us | 1.86 ms | 855.00 us | 945.00 us | 509.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.30% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 117 | 1.13 ms | on_target | 254.00 us | 436.00 us | 443.00 us | 1.87 ms | 846.00 us | 914.00 us | 557.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 73.13% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 169 | 1.12 ms | on_target | 254.00 us | 488.00 us | 377.00 us | 1.88 ms | 846.00 us | 862.00 us | 623.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.37% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 28 | 1.12 ms | on_target | 258.00 us | 545.00 us | 312.00 us | 1.88 ms | 842.00 us | 805.00 us | 688.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.92% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 49 | 1.11 ms | on_target | 244.00 us | 460.00 us | 408.00 us | 1.89 ms | 856.00 us | 890.00 us | 592.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.65% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 1.11 ms | on_target | 280.00 us | 418.00 us | 411.00 us | 1.89 ms | 820.00 us | 932.00 us | 589.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.00% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 153 | 1.09 ms | on_target | 257.00 us | 442.00 us | 392.00 us | 1.91 ms | 843.00 us | 908.00 us | 608.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 65.81% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 1.09 ms | on_target | 254.00 us | 449.00 us | 383.00 us | 1.91 ms | 846.00 us | 901.00 us | 617.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.37% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 13 | 1.08 ms | on_target | 253.00 us | 377.00 us | 453.00 us | 1.92 ms | 847.00 us | 973.00 us | 547.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.79% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.51 ms | on_target | 703.00 us | 461.00 us | 343.00 us | 1.49 ms | 397.00 us | 889.00 us | 657.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 65.59% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 2 | 1.21 ms | on_target | 378.00 us | 597.00 us | 233.00 us | 1.79 ms | 722.00 us | 753.00 us | 767.00 us | 2968 | 6 | 6 | 12247 | 4 | 85.60% | 75.10% | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |
| 33 | 1.25 ms | on_target | 372.00 us | 633.00 us | 246.00 us | 1.75 ms | 728.00 us | 717.00 us | 754.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 64.22% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 4 | 1.00 ms | on_target | 333.00 us | 413.00 us | 253.00 us | 2.00 ms | 767.00 us | 937.00 us | 747.00 us | 2664 | 8 | 8 | 15958 | 6 | 88.60% | 74.30% | 2 | 0 | 17673 | 3174 | 14009 | 490 | 16826 | 15081 | 15081 | 0 | 0 | 582 | 510 |
| 37 | 1.17 ms | on_target | 318.00 us | 592.00 us | 254.00 us | 1.83 ms | 782.00 us | 758.00 us | 746.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.01% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 11 | 1.07 ms | on_target | 316.00 us | 411.00 us | 346.00 us | 1.93 ms | 784.00 us | 939.00 us | 654.00 us | 3123 | 9 | 9 | 25207 | 7 | 69.29% | 67.34% | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 3 | 1.46 ms | on_target | 296.00 us | 392.00 us | 767.00 us | 1.54 ms | 804.00 us | 958.00 us | 233.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.22% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 43 | 889.00 us | on_target | 294.00 us | 420.00 us | 175.00 us | 2.11 ms | 806.00 us | 930.00 us | 825.00 us | 4305 | 5 | 5 | 11738 | 4 | 91.05% | 78.28% | 1 | 0 | 18528 | 4837 | 13210 | 481 | 17697 | 14269 | 14269 | 0 | 0 | 578 | 532 |
| 199 | 1.15 ms | on_target | 288.00 us | 372.00 us | 484.00 us | 1.85 ms | 812.00 us | 978.00 us | 516.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 72.93% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 98 | 783.00 us | on_target | 285.00 us | 336.00 us | 161.00 us | 2.22 ms | 815.00 us | 1.01 ms | 839.00 us | 3295 | 6 | 6 | 14131 | 4 | 59.50% | 57.76% | 2 | 2 | 13814 | 3707 | 9708 | 399 | 12999 | 10563 | 10563 | 0 | 0 | 456 | 412 |
| 128 | 851.00 us | on_target | 285.00 us | 386.00 us | 178.00 us | 2.15 ms | 815.00 us | 964.00 us | 822.00 us | 4123 | 5 | 5 | 14079 | 4 | 73.15% | 70.22% | 1 | 1 | 16119 | 4606 | 11055 | 458 | 15301 | 12055 | 12055 | 0 | 0 | 542 | 483 |
| 191 | 961.00 us | on_target | 284.00 us | 351.00 us | 325.00 us | 2.04 ms | 816.00 us | 999.00 us | 675.00 us | 3270 | 7 | 7 | 26530 | 5 | 66.61% | 69.23% | 2 | 2 | 15570 | 3835 | 11184 | 551 | 14733 | 12383 | 12383 | 0 | 0 | 648 | 565 |
| 90 | 913.00 us | on_target | 283.00 us | 358.00 us | 271.00 us | 2.09 ms | 817.00 us | 992.00 us | 729.00 us | 3868 | 6 | 6 | 21176 | 4 | 74.22% | 71.21% | 2 | 1 | 15696 | 4295 | 10975 | 426 | 14894 | 11883 | 11883 | 0 | 0 | 482 | 427 |
| 129 | 990.00 us | on_target | 281.00 us | 458.00 us | 251.00 us | 2.01 ms | 819.00 us | 892.00 us | 749.00 us | 3975 | 8 | 8 | 19659 | 5 | 58.85% | 61.75% | 3 | 2 | 16175 | 4483 | 11198 | 494 | 15348 | 12265 | 12265 | 0 | 0 | 573 | 508 |
| 160 | 1.11 ms | on_target | 280.00 us | 418.00 us | 411.00 us | 1.89 ms | 820.00 us | 932.00 us | 589.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.00% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 114 | 951.00 us | on_target | 272.00 us | 487.00 us | 191.00 us | 2.05 ms | 828.00 us | 863.00 us | 809.00 us | 5362 | 6 | 6 | 15559 | 4 | 58.94% | 62.82% | 2 | 0 | 19517 | 5919 | 13072 | 526 | 18687 | 14197 | 14197 | 0 | 0 | 599 | 557 |
| 71 | 920.00 us | on_target | 269.00 us | 392.00 us | 259.00 us | 2.08 ms | 831.00 us | 958.00 us | 741.00 us | 4170 | 8 | 8 | 18936 | 7 | 88.08% | 76.83% | 1 | 0 | 15944 | 4591 | 10960 | 393 | 15120 | 11809 | 11809 | 0 | 0 | 456 | 421 |
| 6 | 833.00 us | on_target | 268.00 us | 374.00 us | 191.00 us | 2.17 ms | 832.00 us | 976.00 us | 809.00 us | 2692 | 5 | 5 | 16160 | 4 | 55.81% | 56.02% | 1 | 0 | 16975 | 3163 | 13370 | 442 | 16154 | 14339 | 14339 | 0 | 0 | 527 | 471 |
| 58 | 863.00 us | on_target | 264.00 us | 423.00 us | 175.00 us | 2.14 ms | 836.00 us | 927.00 us | 825.00 us | 4394 | 6 | 6 | 11564 | 4 | 71.28% | 67.42% | 2 | 1 | 17710 | 4902 | 12327 | 481 | 16913 | 13370 | 13370 | 0 | 0 | 562 | 508 |
| 62 | 1.00 ms | on_target | 264.00 us | 423.00 us | 315.00 us | 2.00 ms | 836.00 us | 927.00 us | 685.00 us | 4471 | 10 | 10 | 21487 | 8 | 83.77% | 74.92% | 2 | 2 | 17764 | 4928 | 12400 | 436 | 16959 | 13341 | 13341 | 0 | 0 | 505 | 457 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 33 | 1.25 ms | on_target | 372.00 us | 633.00 us | 246.00 us | 1.75 ms | 728.00 us | 717.00 us | 754.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 64.22% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 38 | 1.32 ms | on_target | 248.00 us | 603.00 us | 468.00 us | 1.68 ms | 852.00 us | 747.00 us | 532.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.41% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 2 | 1.21 ms | on_target | 378.00 us | 597.00 us | 233.00 us | 1.79 ms | 722.00 us | 753.00 us | 767.00 us | 2968 | 6 | 6 | 12247 | 4 | 85.60% | 75.10% | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |
| 37 | 1.17 ms | on_target | 318.00 us | 592.00 us | 254.00 us | 1.83 ms | 782.00 us | 758.00 us | 746.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.01% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 28 | 1.12 ms | on_target | 258.00 us | 545.00 us | 312.00 us | 1.88 ms | 842.00 us | 805.00 us | 688.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.92% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 39 | 946.00 us | on_target | 240.00 us | 539.00 us | 166.00 us | 2.05 ms | 860.00 us | 811.00 us | 834.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.04% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 31 | 1.00 ms | on_target | 254.00 us | 531.00 us | 215.00 us | 2.00 ms | 846.00 us | 819.00 us | 785.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.27% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 979.00 us | on_target | 255.00 us | 530.00 us | 193.00 us | 2.02 ms | 845.00 us | 820.00 us | 807.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.20% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 27 | 1.20 ms | on_target | 255.00 us | 525.00 us | 423.00 us | 1.80 ms | 845.00 us | 825.00 us | 577.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.01% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 30 | 1.06 ms | on_target | 259.00 us | 517.00 us | 286.00 us | 1.94 ms | 841.00 us | 833.00 us | 714.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.26% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 121 | 1.24 ms | on_target | 260.00 us | 517.00 us | 466.00 us | 1.76 ms | 840.00 us | 833.00 us | 534.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.02% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 32 | 902.00 us | on_target | 255.00 us | 516.00 us | 129.00 us | 2.10 ms | 845.00 us | 834.00 us | 871.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 83.72% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 96 | 998.00 us | on_target | 247.00 us | 507.00 us | 243.00 us | 2.00 ms | 853.00 us | 843.00 us | 757.00 us | 3979 | 6 | 6 | 13733 | 4 | 58.71% | 57.61% | 2 | 2 | 15176 | 4444 | 10295 | 437 | 14361 | 11246 | 11246 | 0 | 0 | 514 | 465 |
| 36 | 1.06 ms | on_target | 246.00 us | 504.00 us | 311.00 us | 1.94 ms | 854.00 us | 846.00 us | 689.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 77.81% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 50 | 945.00 us | on_target | 243.00 us | 494.00 us | 207.00 us | 2.06 ms | 857.00 us | 856.00 us | 793.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 70.53% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 123 | 983.00 us | on_target | 254.00 us | 493.00 us | 235.00 us | 2.02 ms | 846.00 us | 857.00 us | 765.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.17% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 124 | 1.15 ms | on_target | 260.00 us | 492.00 us | 392.00 us | 1.85 ms | 840.00 us | 858.00 us | 608.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.36% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 35 | 986.00 us | on_target | 244.00 us | 489.00 us | 251.00 us | 2.01 ms | 856.00 us | 861.00 us | 749.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.29% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 120 | 990.00 us | on_target | 258.00 us | 488.00 us | 242.00 us | 2.01 ms | 842.00 us | 862.00 us | 758.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 81.40% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 169 | 1.12 ms | on_target | 254.00 us | 488.00 us | 377.00 us | 1.88 ms | 846.00 us | 862.00 us | 623.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.37% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.46 ms | on_target | 296.00 us | 392.00 us | 767.00 us | 1.54 ms | 804.00 us | 958.00 us | 233.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.22% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 1.14 ms | on_target | 245.00 us | 405.00 us | 491.00 us | 1.86 ms | 855.00 us | 945.00 us | 509.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.30% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 1.15 ms | on_target | 288.00 us | 372.00 us | 484.00 us | 1.85 ms | 812.00 us | 978.00 us | 516.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 72.93% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 1.32 ms | on_target | 248.00 us | 603.00 us | 468.00 us | 1.68 ms | 852.00 us | 747.00 us | 532.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.41% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 1.17 ms | on_target | 258.00 us | 448.00 us | 466.00 us | 1.83 ms | 842.00 us | 902.00 us | 534.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.45% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 1.24 ms | on_target | 260.00 us | 517.00 us | 466.00 us | 1.76 ms | 840.00 us | 833.00 us | 534.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.02% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 1.08 ms | on_target | 253.00 us | 377.00 us | 453.00 us | 1.92 ms | 847.00 us | 973.00 us | 547.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.79% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 1.13 ms | on_target | 254.00 us | 436.00 us | 443.00 us | 1.87 ms | 846.00 us | 914.00 us | 557.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 73.13% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 27 | 1.20 ms | on_target | 255.00 us | 525.00 us | 423.00 us | 1.80 ms | 845.00 us | 825.00 us | 577.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.01% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 160 | 1.11 ms | on_target | 280.00 us | 418.00 us | 411.00 us | 1.89 ms | 820.00 us | 932.00 us | 589.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.00% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 49 | 1.11 ms | on_target | 244.00 us | 460.00 us | 408.00 us | 1.89 ms | 856.00 us | 890.00 us | 592.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.65% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 124 | 1.15 ms | on_target | 260.00 us | 492.00 us | 392.00 us | 1.85 ms | 840.00 us | 858.00 us | 608.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.36% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 153 | 1.09 ms | on_target | 257.00 us | 442.00 us | 392.00 us | 1.91 ms | 843.00 us | 908.00 us | 608.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 65.81% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 150 | 985.00 us | on_target | 249.00 us | 351.00 us | 384.00 us | 2.02 ms | 851.00 us | 999.00 us | 616.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.17% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 10 | 1.05 ms | on_target | 259.00 us | 408.00 us | 383.00 us | 1.95 ms | 841.00 us | 942.00 us | 617.00 us | 3236 | 9 | 9 | 24033 | 7 | 67.44% | 69.71% | 2 | 0 | 17833 | 3834 | 13444 | 555 | 17012 | 14665 | 14665 | 0 | 0 | 666 | 598 |
| 116 | 1.09 ms | on_target | 254.00 us | 449.00 us | 383.00 us | 1.91 ms | 846.00 us | 901.00 us | 617.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.37% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 130 | 1.02 ms | on_target | 254.00 us | 388.00 us | 380.00 us | 1.98 ms | 846.00 us | 962.00 us | 620.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.10% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 77 | 998.00 us | on_target | 257.00 us | 362.00 us | 378.00 us | 2.00 ms | 843.00 us | 988.00 us | 622.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 75.13% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 169 | 1.12 ms | on_target | 254.00 us | 488.00 us | 377.00 us | 1.88 ms | 846.00 us | 862.00 us | 623.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.37% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 70 | 1.05 ms | on_target | 259.00 us | 419.00 us | 371.00 us | 1.95 ms | 841.00 us | 931.00 us | 629.00 us | 4667 | 10 | 10 | 25338 | 9 | 91.28% | 79.51% | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.24 ms | on_target | 260.00 us | 517.00 us | 466.00 us | 1.76 ms | 840.00 us | 833.00 us | 534.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.02% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.46 ms | on_target | 296.00 us | 392.00 us | 767.00 us | 1.54 ms | 804.00 us | 958.00 us | 233.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.22% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.13 ms | on_target | 254.00 us | 436.00 us | 443.00 us | 1.87 ms | 846.00 us | 914.00 us | 557.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 73.13% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.15 ms | on_target | 260.00 us | 492.00 us | 392.00 us | 1.85 ms | 840.00 us | 858.00 us | 608.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.36% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 1.02 ms | on_target | 254.00 us | 388.00 us | 380.00 us | 1.98 ms | 846.00 us | 962.00 us | 620.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.10% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 983.00 us | on_target | 251.00 us | 401.00 us | 330.00 us | 2.02 ms | 849.00 us | 949.00 us | 670.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 54.54% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.09 ms | on_target | 254.00 us | 449.00 us | 383.00 us | 1.91 ms | 846.00 us | 901.00 us | 617.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.37% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.14 ms | on_target | 245.00 us | 405.00 us | 491.00 us | 1.86 ms | 855.00 us | 945.00 us | 509.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.30% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 951.00 us | on_target | 255.00 us | 376.00 us | 320.00 us | 2.05 ms | 845.00 us | 974.00 us | 680.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 59.68% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.15 ms | on_target | 288.00 us | 372.00 us | 484.00 us | 1.85 ms | 812.00 us | 978.00 us | 516.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 72.93% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.11 ms | on_target | 280.00 us | 418.00 us | 411.00 us | 1.89 ms | 820.00 us | 932.00 us | 589.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.00% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.08 ms | on_target | 253.00 us | 377.00 us | 453.00 us | 1.92 ms | 847.00 us | 973.00 us | 547.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.79% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.02 ms | on_target | 254.00 us | 402.00 us | 366.00 us | 1.98 ms | 846.00 us | 948.00 us | 634.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 55.46% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.17 ms | on_target | 258.00 us | 448.00 us | 466.00 us | 1.83 ms | 842.00 us | 902.00 us | 534.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.45% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.11 ms | on_target | 244.00 us | 460.00 us | 408.00 us | 1.89 ms | 856.00 us | 890.00 us | 592.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.65% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.32 ms | on_target | 248.00 us | 603.00 us | 468.00 us | 1.68 ms | 852.00 us | 747.00 us | 532.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.41% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 1.01 ms | on_target | 262.00 us | 377.00 us | 369.00 us | 1.99 ms | 838.00 us | 973.00 us | 631.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 81.84% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 985.00 us | on_target | 249.00 us | 351.00 us | 384.00 us | 2.02 ms | 851.00 us | 999.00 us | 616.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.17% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 936.00 us | on_target | 254.00 us | 379.00 us | 302.00 us | 2.06 ms | 846.00 us | 971.00 us | 698.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 50.66% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.12 ms | on_target | 254.00 us | 488.00 us | 377.00 us | 1.88 ms | 846.00 us | 862.00 us | 623.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.37% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 248.00 us | 603.00 us | 468.00 us | 1.68 ms | 852.00 us | 747.00 us | 532.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.41% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 946.00 us | on_target | 240.00 us | 539.00 us | 166.00 us | 2.05 ms | 860.00 us | 811.00 us | 834.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.04% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.12 ms | on_target | 258.00 us | 545.00 us | 312.00 us | 1.88 ms | 842.00 us | 805.00 us | 688.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.92% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 979.00 us | on_target | 255.00 us | 530.00 us | 193.00 us | 2.02 ms | 845.00 us | 820.00 us | 807.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.20% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.17 ms | on_target | 318.00 us | 592.00 us | 254.00 us | 1.83 ms | 782.00 us | 758.00 us | 746.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.01% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 1.00 ms | on_target | 254.00 us | 531.00 us | 215.00 us | 2.00 ms | 846.00 us | 819.00 us | 785.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.27% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.12 ms | on_target | 254.00 us | 488.00 us | 377.00 us | 1.88 ms | 846.00 us | 862.00 us | 623.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.37% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.06 ms | on_target | 259.00 us | 517.00 us | 286.00 us | 1.94 ms | 841.00 us | 833.00 us | 714.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.26% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 960.00 us | on_target | 262.00 us | 478.00 us | 220.00 us | 2.04 ms | 838.00 us | 872.00 us | 780.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.18% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.15 ms | on_target | 260.00 us | 492.00 us | 392.00 us | 1.85 ms | 840.00 us | 858.00 us | 608.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.36% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.04 ms | on_target | 245.00 us | 469.00 us | 329.00 us | 1.96 ms | 855.00 us | 881.00 us | 671.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 62.91% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 902.00 us | on_target | 255.00 us | 516.00 us | 129.00 us | 2.10 ms | 845.00 us | 834.00 us | 871.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 83.72% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 983.00 us | on_target | 254.00 us | 493.00 us | 235.00 us | 2.02 ms | 846.00 us | 857.00 us | 765.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.17% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 948.00 us | on_target | 245.00 us | 459.00 us | 243.00 us | 2.05 ms | 855.00 us | 891.00 us | 757.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 53.49% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.20 ms | on_target | 255.00 us | 525.00 us | 423.00 us | 1.80 ms | 845.00 us | 825.00 us | 577.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.01% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.06 ms | on_target | 246.00 us | 504.00 us | 311.00 us | 1.94 ms | 854.00 us | 846.00 us | 689.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 77.81% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.06 ms | on_target | 258.00 us | 464.00 us | 336.00 us | 1.94 ms | 842.00 us | 886.00 us | 664.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 66.66% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 990.00 us | on_target | 258.00 us | 488.00 us | 242.00 us | 2.01 ms | 842.00 us | 862.00 us | 758.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 81.40% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 986.00 us | on_target | 244.00 us | 489.00 us | 251.00 us | 2.01 ms | 856.00 us | 861.00 us | 749.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.29% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 1.25 ms | on_target | 372.00 us | 633.00 us | 246.00 us | 1.75 ms | 728.00 us | 717.00 us | 754.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 64.22% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 248.00 us | 603.00 us | 468.00 us | 1.68 ms | 852.00 us | 747.00 us | 532.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.41% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 946.00 us | on_target | 240.00 us | 539.00 us | 166.00 us | 2.05 ms | 860.00 us | 811.00 us | 834.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.04% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.12 ms | on_target | 258.00 us | 545.00 us | 312.00 us | 1.88 ms | 842.00 us | 805.00 us | 688.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.92% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.17 ms | on_target | 318.00 us | 592.00 us | 254.00 us | 1.83 ms | 782.00 us | 758.00 us | 746.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.01% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 979.00 us | on_target | 255.00 us | 530.00 us | 193.00 us | 2.02 ms | 845.00 us | 820.00 us | 807.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.20% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 1.00 ms | on_target | 254.00 us | 531.00 us | 215.00 us | 2.00 ms | 846.00 us | 819.00 us | 785.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.27% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.06 ms | on_target | 259.00 us | 517.00 us | 286.00 us | 1.94 ms | 841.00 us | 833.00 us | 714.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.26% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.20 ms | on_target | 255.00 us | 525.00 us | 423.00 us | 1.80 ms | 845.00 us | 825.00 us | 577.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.01% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 986.00 us | on_target | 244.00 us | 489.00 us | 251.00 us | 2.01 ms | 856.00 us | 861.00 us | 749.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.29% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 902.00 us | on_target | 255.00 us | 516.00 us | 129.00 us | 2.10 ms | 845.00 us | 834.00 us | 871.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 83.72% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.06 ms | on_target | 246.00 us | 504.00 us | 311.00 us | 1.94 ms | 854.00 us | 846.00 us | 689.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 77.81% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.05 ms | on_target | 257.00 us | 476.00 us | 319.00 us | 1.95 ms | 843.00 us | 874.00 us | 681.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 61.75% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 1.25 ms | on_target | 372.00 us | 633.00 us | 246.00 us | 1.75 ms | 728.00 us | 717.00 us | 754.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 64.22% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 960.00 us | on_target | 262.00 us | 478.00 us | 220.00 us | 2.04 ms | 838.00 us | 872.00 us | 780.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.18% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.15 ms | on_target | 260.00 us | 492.00 us | 392.00 us | 1.85 ms | 840.00 us | 858.00 us | 608.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.36% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.12 ms | on_target | 254.00 us | 488.00 us | 377.00 us | 1.88 ms | 846.00 us | 862.00 us | 623.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.37% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 983.00 us | on_target | 254.00 us | 493.00 us | 235.00 us | 2.02 ms | 846.00 us | 857.00 us | 765.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.17% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 945.00 us | on_target | 243.00 us | 494.00 us | 207.00 us | 2.06 ms | 857.00 us | 856.00 us | 793.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 70.53% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 990.00 us | on_target | 258.00 us | 488.00 us | 242.00 us | 2.01 ms | 842.00 us | 862.00 us | 758.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 81.40% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 964.00 us | on_target | 258.00 us | 467.00 us | 238.00 us | 2.04 ms | 842.00 us | 883.00 us | 762.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 67.64% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

