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
| estimated_total | 903.88 us | 897.03 us | 1.10 ms | 1.49 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 249.58 us | 245.46 us | 257.28 us | 675.40 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 405.89 us | 398.04 us | 503.85 us | 631.02 us |
| run_length_ccl_scan | 390.41 us | 383.12 us | 482.38 us | 604.83 us |
| run_length_ccl_finalize | 15.15 us | 14.84 us | 20.47 us | 25.91 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 15.15 us | 14.84 us | 20.47 us | 25.91 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 248.41 us | 242.10 us | 411.77 us | 669.57 us |
| roi_decode | 3.71 us | 3.34 us | 7.18 us | 16.42 us |
| roi_prefilter_candidate_decode_total | 252.23 us | 246.50 us | 420.80 us | 673.46 us |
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
| total | 0 | 1.49 ms | 675.00 us | 459.00 us | 350.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 66.28% | 3389 |
| ccl | 38 | 1.37 ms | 253.00 us | 631.00 us | 485.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 81.44% | 7905 |
| roi | 3 | 1.43 ms | 306.00 us | 454.00 us | 669.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 81.91% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.49 ms | 459.00 us | 350.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.37 ms | 631.00 us | 485.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.43 ms | 454.00 us | 669.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.43 ms | 306.00 us | 454.00 us | 669.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 81.91% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 1.14 ms | 248.00 us | 404.00 us | 486.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 40.12% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 1.08 ms | 246.00 us | 361.00 us | 474.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 72.99% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 20 | 1.12 ms | 240.00 us | 425.00 us | 451.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 71.39% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 13 | 1.04 ms | 240.00 us | 359.00 us | 438.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 64.38% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 117 | 1.10 ms | 244.00 us | 420.00 us | 431.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 72.62% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 150 | 986.00 us | 246.00 us | 352.00 us | 388.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 72.93% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 77 | 953.00 us | 242.00 us | 347.00 us | 363.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 75.48% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 669.00 us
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
- roi_time: 669.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 163.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.36% | 31.60% |
| 2 | 137.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 20.47% | 25.59% |
| 3 | 44.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.57% | 7.12% |
| 4 | 34.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.08% | 5.47% |
| 5 | 33.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 4.93% | 5.21% |
| 6 | 25.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.73% | 4.01% |
| 7 | 24.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.58% | 4.05% |
| 8 | 23.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.43% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 27.37 ms | 81.98% | 367 | 6.01 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 33.39 ms | 24.00 us | 10 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.79 ms | 64.38% | 72 | 2.10 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 5.89 ms | 43.00 us | 7 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 882.00 us | 70.95% | 2 | 361.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.24 ms | 155.00 us | 5 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 184.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 163.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.50% | 1.08% |
| 3 | 158.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.49% | 1.57% |
| 4 | 157.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.48% | 2.06% |
| 5 | 141.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.43% | 2.50% |
| 6 | 137.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.42% | 2.93% |
| 7 | 134.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.41% | 3.35% |
| 8 | 113.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.35% | 3.70% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.43 ms | 669.00 us | 548.00 us | 81.91% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 1.37 ms | 485.00 us | 395.00 us | 81.44% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 1.08 ms | 474.00 us | 346.00 us | 72.99% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 1.16 ms | 427.00 us | 342.00 us | 80.09% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 20 | 1.12 ms | 451.00 us | 322.00 us | 71.39% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 6 | 27 | 1.15 ms | 411.00 us | 321.00 us | 78.10% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 117 | 1.10 ms | 431.00 us | 313.00 us | 72.62% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 8 | 121 | 1.16 ms | 454.00 us | 311.00 us | 68.50% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 116 | 1.05 ms | 373.00 us | 298.00 us | 79.89% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 163 | 1.00 ms | 371.00 us | 290.00 us | 78.16% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 11 | 150 | 986.00 us | 388.00 us | 283.00 us | 72.93% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |
| 12 | 13 | 1.04 ms | 438.00 us | 282.00 us | 64.38% | 27412 | 77.38% | 7 | 9 | 35425 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 548.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 395.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 346.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 342.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 20 | 322.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 6 | 27 | 321.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 117 | 313.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 8 | 121 | 311.00 us | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.66 ms | 81.00 us | 31.00 us | 192.00 us |
| 4-7 | 125 | 672 | 1751330 | 20.43 ms | 163.00 us | 30.00 us | 313.00 us |
| 8-11 | 29 | 259 | 639834 | 7.64 ms | 263.00 us | 29.00 us | 548.00 us |
| 12+ | 1 | 12 | 26041 | 321.00 us | 321.00 us | 26.00 us | 321.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 12.93 us | 12.00 us | 23.00 us | 77.00 us | 13.68 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 12.81 us | 12.00 us | 23.00 us | 77.00 us | 13.55 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.70 us | 12.00 us | 22.00 us | 96.00 us | 14.50 ms |
| quad_filter | 1.71 us | 2.00 us | 3.00 us | 14.00 us | 1.81 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.3041 |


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
| 0 | 1.49 ms | on_target | 675.00 us | 459.00 us | 350.00 us | 1.51 ms | 425.00 us | 891.00 us | 650.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 66.28% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 3 | 1.43 ms | on_target | 306.00 us | 454.00 us | 669.00 us | 1.57 ms | 794.00 us | 896.00 us | 331.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.91% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 38 | 1.37 ms | on_target | 253.00 us | 631.00 us | 485.00 us | 1.63 ms | 847.00 us | 719.00 us | 515.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.44% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 128 | 1.16 ms | on_target | 373.00 us | 521.00 us | 266.00 us | 1.84 ms | 727.00 us | 829.00 us | 734.00 us | 4123 | 5 | 5 | 14079 | 4 | 73.15% | 69.54% | 1 | 1 | 16119 | 4606 | 11055 | 458 | 15301 | 12055 | 12055 | 0 | 0 | 542 | 483 |
| 49 | 1.16 ms | on_target | 252.00 us | 479.00 us | 427.00 us | 1.84 ms | 848.00 us | 871.00 us | 573.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.09% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 121 | 1.16 ms | on_target | 243.00 us | 458.00 us | 454.00 us | 1.84 ms | 857.00 us | 892.00 us | 546.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.50% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 27 | 1.15 ms | on_target | 240.00 us | 494.00 us | 411.00 us | 1.85 ms | 860.00 us | 856.00 us | 589.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.10% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 161 | 1.14 ms | on_target | 248.00 us | 404.00 us | 486.00 us | 1.86 ms | 852.00 us | 946.00 us | 514.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 40.12% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 1.12 ms | on_target | 240.00 us | 425.00 us | 451.00 us | 1.88 ms | 860.00 us | 925.00 us | 549.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.39% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 124 | 1.10 ms | on_target | 243.00 us | 476.00 us | 378.00 us | 1.90 ms | 857.00 us | 874.00 us | 622.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.51% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 117 | 1.10 ms | on_target | 244.00 us | 420.00 us | 431.00 us | 1.90 ms | 856.00 us | 930.00 us | 569.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.62% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 169 | 1.09 ms | on_target | 247.00 us | 468.00 us | 372.00 us | 1.91 ms | 853.00 us | 882.00 us | 628.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.03% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 199 | 1.08 ms | on_target | 246.00 us | 361.00 us | 474.00 us | 1.92 ms | 854.00 us | 989.00 us | 526.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 72.99% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 45 | 1.07 ms | on_target | 252.00 us | 460.00 us | 360.00 us | 1.93 ms | 848.00 us | 890.00 us | 640.00 us | 4728 | 11 | 11 | 24303 | 8 | 84.24% | 73.88% | 3 | 1 | 19890 | 5250 | 14131 | 509 | 19074 | 15215 | 15215 | 0 | 0 | 575 | 522 |
| 160 | 1.07 ms | on_target | 244.00 us | 416.00 us | 410.00 us | 1.93 ms | 856.00 us | 934.00 us | 590.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.80% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 28 | 1.07 ms | on_target | 242.00 us | 533.00 us | 294.00 us | 1.93 ms | 858.00 us | 817.00 us | 706.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.19% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 34 | 1.06 ms | on_target | 253.00 us | 491.00 us | 319.00 us | 1.94 ms | 847.00 us | 859.00 us | 681.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.26% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 36 | 1.06 ms | on_target | 251.00 us | 501.00 us | 310.00 us | 1.94 ms | 849.00 us | 849.00 us | 690.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.70% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 116 | 1.05 ms | on_target | 242.00 us | 434.00 us | 373.00 us | 1.95 ms | 858.00 us | 916.00 us | 627.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.89% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 1.05 ms | on_target | 244.00 us | 424.00 us | 378.00 us | 1.95 ms | 856.00 us | 926.00 us | 622.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 65.07% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.49 ms | on_target | 675.00 us | 459.00 us | 350.00 us | 1.51 ms | 425.00 us | 891.00 us | 650.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 66.28% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 128 | 1.16 ms | on_target | 373.00 us | 521.00 us | 266.00 us | 1.84 ms | 727.00 us | 829.00 us | 734.00 us | 4123 | 5 | 5 | 14079 | 4 | 73.15% | 69.54% | 1 | 1 | 16119 | 4606 | 11055 | 458 | 15301 | 12055 | 12055 | 0 | 0 | 542 | 483 |
| 3 | 1.43 ms | on_target | 306.00 us | 454.00 us | 669.00 us | 1.57 ms | 794.00 us | 896.00 us | 331.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.91% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 103 | 880.00 us | on_target | 269.00 us | 352.00 us | 259.00 us | 2.12 ms | 831.00 us | 998.00 us | 741.00 us | 3525 | 8 | 8 | 21622 | 5 | 57.77% | 59.07% | 3 | 2 | 14604 | 3918 | 10300 | 386 | 13771 | 11119 | 11119 | 0 | 0 | 433 | 393 |
| 2 | 829.00 us | on_target | 262.00 us | 389.00 us | 176.00 us | 2.17 ms | 838.00 us | 961.00 us | 824.00 us | 2968 | 6 | 6 | 12247 | 4 | 85.60% | 75.56% | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |
| 106 | 882.00 us | on_target | 260.00 us | 380.00 us | 241.00 us | 2.12 ms | 840.00 us | 970.00 us | 759.00 us | 3997 | 8 | 8 | 20583 | 4 | 47.12% | 48.96% | 4 | 0 | 15893 | 4487 | 10938 | 468 | 15056 | 11943 | 11943 | 0 | 0 | 537 | 490 |
| 44 | 969.00 us | on_target | 259.00 us | 434.00 us | 274.00 us | 2.03 ms | 841.00 us | 916.00 us | 726.00 us | 4328 | 7 | 7 | 18036 | 7 | 100.00% | 85.76% | 0 | 0 | 18720 | 4818 | 13443 | 459 | 17903 | 14431 | 14431 | 0 | 0 | 529 | 490 |
| 102 | 681.00 us | on_target | 258.00 us | 336.00 us | 86.00 us | 2.32 ms | 842.00 us | 1.01 ms | 914.00 us | 3167 | 3 | 3 | 8758 | 1 | 29.02% | 36.04% | 2 | 2 | 14286 | 3561 | 10354 | 371 | 13454 | 11150 | 11150 | 0 | 0 | 425 | 394 |
| 1 | 939.00 us | on_target | 257.00 us | 428.00 us | 253.00 us | 2.06 ms | 843.00 us | 922.00 us | 747.00 us | 3159 | 8 | 8 | 17073 | 5 | 72.22% | 66.00% | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |
| 101 | 698.00 us | on_target | 257.00 us | 323.00 us | 117.00 us | 2.30 ms | 843.00 us | 1.03 ms | 883.00 us | 2858 | 4 | 4 | 11372 | 1 | 25.33% | 32.47% | 3 | 1 | 13334 | 3243 | 9727 | 364 | 12490 | 10511 | 10511 | 0 | 0 | 420 | 385 |
| 111 | 962.00 us | on_target | 257.00 us | 465.00 us | 240.00 us | 2.04 ms | 843.00 us | 885.00 us | 760.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 67.50% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |
| 52 | 873.00 us | on_target | 255.00 us | 466.00 us | 151.00 us | 2.13 ms | 845.00 us | 884.00 us | 849.00 us | 5111 | 6 | 6 | 10659 | 3 | 57.51% | 55.62% | 3 | 0 | 19970 | 5638 | 13860 | 472 | 19176 | 14902 | 14902 | 0 | 0 | 570 | 527 |
| 97 | 879.00 us | on_target | 255.00 us | 348.00 us | 275.00 us | 2.12 ms | 845.00 us | 1.00 ms | 725.00 us | 3542 | 9 | 9 | 21375 | 7 | 72.72% | 69.45% | 2 | 1 | 14285 | 3991 | 9871 | 423 | 13473 | 10786 | 10786 | 0 | 0 | 492 | 449 |
| 43 | 873.00 us | on_target | 254.00 us | 439.00 us | 179.00 us | 2.13 ms | 846.00 us | 911.00 us | 821.00 us | 4305 | 5 | 5 | 11738 | 4 | 91.05% | 78.77% | 1 | 0 | 18528 | 4837 | 13210 | 481 | 17697 | 14269 | 14269 | 0 | 0 | 578 | 532 |
| 96 | 777.00 us | on_target | 254.00 us | 365.00 us | 156.00 us | 2.22 ms | 846.00 us | 985.00 us | 844.00 us | 3979 | 6 | 6 | 13733 | 4 | 58.71% | 58.33% | 2 | 2 | 15176 | 4444 | 10295 | 437 | 14361 | 11246 | 11246 | 0 | 0 | 514 | 465 |
| 34 | 1.06 ms | on_target | 253.00 us | 491.00 us | 319.00 us | 1.94 ms | 847.00 us | 859.00 us | 681.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.26% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 38 | 1.37 ms | on_target | 253.00 us | 631.00 us | 485.00 us | 1.63 ms | 847.00 us | 719.00 us | 515.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.44% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 47 | 976.00 us | on_target | 253.00 us | 450.00 us | 272.00 us | 2.02 ms | 847.00 us | 900.00 us | 728.00 us | 4780 | 8 | 8 | 20622 | 6 | 88.32% | 76.10% | 2 | 1 | 19770 | 5274 | 14038 | 458 | 18978 | 15042 | 15042 | 0 | 0 | 546 | 494 |
| 107 | 739.00 us | on_target | 253.00 us | 376.00 us | 109.00 us | 2.26 ms | 847.00 us | 974.00 us | 891.00 us | 3742 | 3 | 3 | 9519 | 2 | 62.81% | 60.55% | 1 | 1 | 15932 | 4191 | 11324 | 417 | 15082 | 12216 | 12216 | 0 | 0 | 475 | 449 |
| 184 | 805.00 us | on_target | 253.00 us | 387.00 us | 164.00 us | 2.19 ms | 847.00 us | 963.00 us | 836.00 us | 4119 | 5 | 5 | 14137 | 3 | 54.58% | 54.26% | 2 | 1 | 16974 | 4631 | 11844 | 499 | 16148 | 12923 | 12923 | 0 | 0 | 580 | 512 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.37 ms | on_target | 253.00 us | 631.00 us | 485.00 us | 1.63 ms | 847.00 us | 719.00 us | 515.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.44% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 976.00 us | on_target | 252.00 us | 557.00 us | 166.00 us | 2.02 ms | 848.00 us | 793.00 us | 834.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.25% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.07 ms | on_target | 242.00 us | 533.00 us | 294.00 us | 1.93 ms | 858.00 us | 817.00 us | 706.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.19% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.04 ms | on_target | 251.00 us | 529.00 us | 260.00 us | 1.96 ms | 849.00 us | 821.00 us | 740.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.76% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 128 | 1.16 ms | on_target | 373.00 us | 521.00 us | 266.00 us | 1.84 ms | 727.00 us | 829.00 us | 734.00 us | 4123 | 5 | 5 | 14079 | 4 | 73.15% | 69.54% | 1 | 1 | 16119 | 4606 | 11055 | 458 | 15301 | 12055 | 12055 | 0 | 0 | 542 | 483 |
| 40 | 998.00 us | on_target | 251.00 us | 512.00 us | 233.00 us | 2.00 ms | 849.00 us | 838.00 us | 767.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.24% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 31 | 965.00 us | on_target | 248.00 us | 507.00 us | 208.00 us | 2.04 ms | 852.00 us | 843.00 us | 792.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.44% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.02 ms | on_target | 240.00 us | 504.00 us | 276.00 us | 1.98 ms | 860.00 us | 846.00 us | 724.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.78% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 35 | 1.01 ms | on_target | 250.00 us | 504.00 us | 257.00 us | 1.99 ms | 850.00 us | 846.00 us | 743.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.31% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 29 | 936.00 us | on_target | 241.00 us | 503.00 us | 191.00 us | 2.06 ms | 859.00 us | 847.00 us | 809.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.01% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 32 | 887.00 us | on_target | 248.00 us | 503.00 us | 135.00 us | 2.11 ms | 852.00 us | 847.00 us | 865.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.18% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.06 ms | on_target | 251.00 us | 501.00 us | 310.00 us | 1.94 ms | 849.00 us | 849.00 us | 690.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.70% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 33 | 972.00 us | on_target | 251.00 us | 500.00 us | 219.00 us | 2.03 ms | 849.00 us | 850.00 us | 781.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.29% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 27 | 1.15 ms | on_target | 240.00 us | 494.00 us | 411.00 us | 1.85 ms | 860.00 us | 856.00 us | 589.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.10% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 34 | 1.06 ms | on_target | 253.00 us | 491.00 us | 319.00 us | 1.94 ms | 847.00 us | 859.00 us | 681.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.26% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 49 | 1.16 ms | on_target | 252.00 us | 479.00 us | 427.00 us | 1.84 ms | 848.00 us | 871.00 us | 573.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.09% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 50 | 934.00 us | on_target | 250.00 us | 476.00 us | 207.00 us | 2.07 ms | 850.00 us | 874.00 us | 793.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.98% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 53 | 977.00 us | on_target | 250.00 us | 476.00 us | 250.00 us | 2.02 ms | 850.00 us | 874.00 us | 750.00 us | 5421 | 8 | 8 | 16169 | 7 | 90.36% | 79.60% | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 124 | 1.10 ms | on_target | 243.00 us | 476.00 us | 378.00 us | 1.90 ms | 857.00 us | 874.00 us | 622.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.51% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 41 | 861.00 us | on_target | 252.00 us | 475.00 us | 133.00 us | 2.14 ms | 848.00 us | 875.00 us | 867.00 us | 5428 | 5 | 5 | 8385 | 5 | 100.00% | 82.70% | 0 | 0 | 20105 | 5976 | 13624 | 505 | 19281 | 14713 | 14713 | 0 | 0 | 584 | 548 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.43 ms | on_target | 306.00 us | 454.00 us | 669.00 us | 1.57 ms | 794.00 us | 896.00 us | 331.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.91% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 1.14 ms | on_target | 248.00 us | 404.00 us | 486.00 us | 1.86 ms | 852.00 us | 946.00 us | 514.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 40.12% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 1.37 ms | on_target | 253.00 us | 631.00 us | 485.00 us | 1.63 ms | 847.00 us | 719.00 us | 515.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.44% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 199 | 1.08 ms | on_target | 246.00 us | 361.00 us | 474.00 us | 1.92 ms | 854.00 us | 989.00 us | 526.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 72.99% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 121 | 1.16 ms | on_target | 243.00 us | 458.00 us | 454.00 us | 1.84 ms | 857.00 us | 892.00 us | 546.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.50% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 1.12 ms | on_target | 240.00 us | 425.00 us | 451.00 us | 1.88 ms | 860.00 us | 925.00 us | 549.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.39% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 1.04 ms | on_target | 240.00 us | 359.00 us | 438.00 us | 1.96 ms | 860.00 us | 991.00 us | 562.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 64.38% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 1.10 ms | on_target | 244.00 us | 420.00 us | 431.00 us | 1.90 ms | 856.00 us | 930.00 us | 569.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.62% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 1.16 ms | on_target | 252.00 us | 479.00 us | 427.00 us | 1.84 ms | 848.00 us | 871.00 us | 573.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.09% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 1.15 ms | on_target | 240.00 us | 494.00 us | 411.00 us | 1.85 ms | 860.00 us | 856.00 us | 589.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.10% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 160 | 1.07 ms | on_target | 244.00 us | 416.00 us | 410.00 us | 1.93 ms | 856.00 us | 934.00 us | 590.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.80% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 150 | 986.00 us | on_target | 246.00 us | 352.00 us | 388.00 us | 2.01 ms | 854.00 us | 998.00 us | 612.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 72.93% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 124 | 1.10 ms | on_target | 243.00 us | 476.00 us | 378.00 us | 1.90 ms | 857.00 us | 874.00 us | 622.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.51% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 153 | 1.05 ms | on_target | 244.00 us | 424.00 us | 378.00 us | 1.95 ms | 856.00 us | 926.00 us | 622.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 65.07% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 157 | 1.01 ms | on_target | 243.00 us | 388.00 us | 374.00 us | 1.99 ms | 857.00 us | 962.00 us | 626.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 55.34% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 116 | 1.05 ms | on_target | 242.00 us | 434.00 us | 373.00 us | 1.95 ms | 858.00 us | 916.00 us | 627.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.89% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 169 | 1.09 ms | on_target | 247.00 us | 468.00 us | 372.00 us | 1.91 ms | 853.00 us | 882.00 us | 628.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.03% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 163 | 1.00 ms | on_target | 242.00 us | 391.00 us | 371.00 us | 2.00 ms | 858.00 us | 959.00 us | 629.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 78.16% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 130 | 991.00 us | on_target | 249.00 us | 375.00 us | 366.00 us | 2.01 ms | 851.00 us | 975.00 us | 634.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.29% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 164 | 983.00 us | on_target | 243.00 us | 374.00 us | 365.00 us | 2.02 ms | 857.00 us | 976.00 us | 635.00 us | 4197 | 11 | 11 | 28866 | 9 | 81.06% | 71.78% | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.16 ms | on_target | 243.00 us | 458.00 us | 454.00 us | 1.84 ms | 857.00 us | 892.00 us | 546.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.50% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.43 ms | on_target | 306.00 us | 454.00 us | 669.00 us | 1.57 ms | 794.00 us | 896.00 us | 331.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 81.91% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.10 ms | on_target | 244.00 us | 420.00 us | 431.00 us | 1.90 ms | 856.00 us | 930.00 us | 569.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.62% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.10 ms | on_target | 243.00 us | 476.00 us | 378.00 us | 1.90 ms | 857.00 us | 874.00 us | 622.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.51% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 991.00 us | on_target | 249.00 us | 375.00 us | 366.00 us | 2.01 ms | 851.00 us | 975.00 us | 634.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.29% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 983.00 us | on_target | 243.00 us | 400.00 us | 339.00 us | 2.02 ms | 857.00 us | 950.00 us | 661.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 55.45% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.05 ms | on_target | 242.00 us | 434.00 us | 373.00 us | 1.95 ms | 858.00 us | 916.00 us | 627.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.89% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.14 ms | on_target | 248.00 us | 404.00 us | 486.00 us | 1.86 ms | 852.00 us | 946.00 us | 514.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 40.12% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 933.00 us | on_target | 249.00 us | 365.00 us | 318.00 us | 2.07 ms | 851.00 us | 985.00 us | 682.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 60.37% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.08 ms | on_target | 246.00 us | 361.00 us | 474.00 us | 1.92 ms | 854.00 us | 989.00 us | 526.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 72.99% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.07 ms | on_target | 244.00 us | 416.00 us | 410.00 us | 1.93 ms | 856.00 us | 934.00 us | 590.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.80% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.04 ms | on_target | 240.00 us | 359.00 us | 438.00 us | 1.96 ms | 860.00 us | 991.00 us | 562.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 64.38% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.01 ms | on_target | 243.00 us | 388.00 us | 374.00 us | 1.99 ms | 857.00 us | 962.00 us | 626.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 55.34% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.12 ms | on_target | 240.00 us | 425.00 us | 451.00 us | 1.88 ms | 860.00 us | 925.00 us | 549.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.39% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.16 ms | on_target | 252.00 us | 479.00 us | 427.00 us | 1.84 ms | 848.00 us | 871.00 us | 573.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.09% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.37 ms | on_target | 253.00 us | 631.00 us | 485.00 us | 1.63 ms | 847.00 us | 719.00 us | 515.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.44% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 930.00 us | on_target | 237.00 us | 358.00 us | 334.00 us | 2.07 ms | 863.00 us | 992.00 us | 666.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 81.43% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 986.00 us | on_target | 246.00 us | 352.00 us | 388.00 us | 2.01 ms | 854.00 us | 998.00 us | 612.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 72.93% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 888.00 us | on_target | 241.00 us | 355.00 us | 290.00 us | 2.11 ms | 859.00 us | 995.00 us | 710.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 51.03% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.09 ms | on_target | 247.00 us | 468.00 us | 372.00 us | 1.91 ms | 853.00 us | 882.00 us | 628.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.03% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.37 ms | on_target | 253.00 us | 631.00 us | 485.00 us | 1.63 ms | 847.00 us | 719.00 us | 515.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.44% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 976.00 us | on_target | 252.00 us | 557.00 us | 166.00 us | 2.02 ms | 848.00 us | 793.00 us | 834.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.25% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.07 ms | on_target | 242.00 us | 533.00 us | 294.00 us | 1.93 ms | 858.00 us | 817.00 us | 706.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.19% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 936.00 us | on_target | 241.00 us | 503.00 us | 191.00 us | 2.06 ms | 859.00 us | 847.00 us | 809.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.01% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.04 ms | on_target | 251.00 us | 529.00 us | 260.00 us | 1.96 ms | 849.00 us | 821.00 us | 740.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.76% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 965.00 us | on_target | 248.00 us | 507.00 us | 208.00 us | 2.04 ms | 852.00 us | 843.00 us | 792.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.44% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.09 ms | on_target | 247.00 us | 468.00 us | 372.00 us | 1.91 ms | 853.00 us | 882.00 us | 628.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.03% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.02 ms | on_target | 240.00 us | 504.00 us | 276.00 us | 1.98 ms | 860.00 us | 846.00 us | 724.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.78% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 998.00 us | on_target | 251.00 us | 512.00 us | 233.00 us | 2.00 ms | 849.00 us | 838.00 us | 767.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.24% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.10 ms | on_target | 243.00 us | 476.00 us | 378.00 us | 1.90 ms | 857.00 us | 874.00 us | 622.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.51% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.04 ms | on_target | 242.00 us | 465.00 us | 329.00 us | 1.96 ms | 858.00 us | 885.00 us | 671.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 63.52% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 887.00 us | on_target | 248.00 us | 503.00 us | 135.00 us | 2.11 ms | 852.00 us | 847.00 us | 865.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.18% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 946.00 us | on_target | 243.00 us | 471.00 us | 231.00 us | 2.05 ms | 857.00 us | 879.00 us | 769.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 54.97% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 946.00 us | on_target | 244.00 us | 452.00 us | 249.00 us | 2.05 ms | 856.00 us | 898.00 us | 751.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 55.02% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.15 ms | on_target | 240.00 us | 494.00 us | 411.00 us | 1.85 ms | 860.00 us | 856.00 us | 589.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.10% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.06 ms | on_target | 251.00 us | 501.00 us | 310.00 us | 1.94 ms | 849.00 us | 849.00 us | 690.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.70% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.01 ms | on_target | 244.00 us | 447.00 us | 323.00 us | 1.99 ms | 856.00 us | 903.00 us | 677.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 66.56% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 944.00 us | on_target | 243.00 us | 465.00 us | 234.00 us | 2.06 ms | 857.00 us | 885.00 us | 766.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.05% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 1.01 ms | on_target | 250.00 us | 504.00 us | 257.00 us | 1.99 ms | 850.00 us | 846.00 us | 743.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.31% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 972.00 us | on_target | 251.00 us | 500.00 us | 219.00 us | 2.03 ms | 849.00 us | 850.00 us | 781.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.29% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.37 ms | on_target | 253.00 us | 631.00 us | 485.00 us | 1.63 ms | 847.00 us | 719.00 us | 515.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.44% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 976.00 us | on_target | 252.00 us | 557.00 us | 166.00 us | 2.02 ms | 848.00 us | 793.00 us | 834.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.25% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.07 ms | on_target | 242.00 us | 533.00 us | 294.00 us | 1.93 ms | 858.00 us | 817.00 us | 706.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.19% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.04 ms | on_target | 251.00 us | 529.00 us | 260.00 us | 1.96 ms | 849.00 us | 821.00 us | 740.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 75.76% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 936.00 us | on_target | 241.00 us | 503.00 us | 191.00 us | 2.06 ms | 859.00 us | 847.00 us | 809.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.01% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 965.00 us | on_target | 248.00 us | 507.00 us | 208.00 us | 2.04 ms | 852.00 us | 843.00 us | 792.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.44% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.02 ms | on_target | 240.00 us | 504.00 us | 276.00 us | 1.98 ms | 860.00 us | 846.00 us | 724.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.78% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.15 ms | on_target | 240.00 us | 494.00 us | 411.00 us | 1.85 ms | 860.00 us | 856.00 us | 589.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.10% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 1.01 ms | on_target | 250.00 us | 504.00 us | 257.00 us | 1.99 ms | 850.00 us | 846.00 us | 743.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.31% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 887.00 us | on_target | 248.00 us | 503.00 us | 135.00 us | 2.11 ms | 852.00 us | 847.00 us | 865.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.18% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.06 ms | on_target | 251.00 us | 501.00 us | 310.00 us | 1.94 ms | 849.00 us | 849.00 us | 690.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.70% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.06 ms | on_target | 253.00 us | 491.00 us | 319.00 us | 1.94 ms | 847.00 us | 859.00 us | 681.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.26% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 972.00 us | on_target | 251.00 us | 500.00 us | 219.00 us | 2.03 ms | 849.00 us | 850.00 us | 781.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 65.29% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 998.00 us | on_target | 251.00 us | 512.00 us | 233.00 us | 2.00 ms | 849.00 us | 838.00 us | 767.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.24% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.10 ms | on_target | 243.00 us | 476.00 us | 378.00 us | 1.90 ms | 857.00 us | 874.00 us | 622.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.51% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.09 ms | on_target | 247.00 us | 468.00 us | 372.00 us | 1.91 ms | 853.00 us | 882.00 us | 628.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.03% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 946.00 us | on_target | 243.00 us | 471.00 us | 231.00 us | 2.05 ms | 857.00 us | 879.00 us | 769.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 54.97% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 934.00 us | on_target | 250.00 us | 476.00 us | 207.00 us | 2.07 ms | 850.00 us | 874.00 us | 793.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.98% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 944.00 us | on_target | 243.00 us | 465.00 us | 234.00 us | 2.06 ms | 857.00 us | 885.00 us | 766.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.05% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 962.00 us | on_target | 257.00 us | 465.00 us | 240.00 us | 2.04 ms | 843.00 us | 885.00 us | 760.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 67.50% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

