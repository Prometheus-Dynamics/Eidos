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
| estimated_total | 920.03 us | 916.83 us | 1.11 ms | 1.48 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 259.49 us | 258.23 us | 266.27 us | 671.98 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 409.18 us | 399.29 us | 502.07 us | 628.70 us |
| run_length_ccl_scan | 393.44 us | 384.13 us | 480.59 us | 602.72 us |
| run_length_ccl_finalize | 15.40 us | 15.08 us | 20.71 us | 25.65 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 15.40 us | 15.08 us | 20.71 us | 25.65 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 251.36 us | 244.84 us | 422.14 us | 676.60 us |
| roi_decode | 3.68 us | 3.37 us | 7.25 us | 10.75 us |
| roi_prefilter_candidate_decode_total | 255.18 us | 248.07 us | 425.33 us | 680.12 us |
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
| real max | 1.48 ms |
| diagnostic max without single slowest frame | 1.37 ms |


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
| total | 0 | 1.48 ms | 671.00 us | 459.00 us | 350.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 67.71% | 3389 |
| ccl | 38 | 1.37 ms | 258.00 us | 628.00 us | 484.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 81.61% | 7905 |
| roi | 3 | 1.32 ms | 256.00 us | 384.00 us | 676.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 82.54% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.48 ms | 459.00 us | 350.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.37 ms | 628.00 us | 484.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.32 ms | 384.00 us | 676.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.32 ms | 256.00 us | 384.00 us | 676.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 82.54% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 1.14 ms | 256.00 us | 402.00 us | 481.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 39.50% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 1.09 ms | 250.00 us | 364.00 us | 475.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 73.26% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 1.11 ms | 258.00 us | 374.00 us | 474.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 66.03% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 20 | 1.17 ms | 267.00 us | 440.00 us | 466.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 71.67% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 117 | 1.11 ms | 256.00 us | 421.00 us | 429.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 72.96% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 150 | 1.02 ms | 250.00 us | 364.00 us | 403.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 72.95% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 130 | 994.00 us | 250.00 us | 371.00 us | 372.00 us | 9 | 43921 | 9 | 43921 | 4880 | 26565 | 6 | 81.18% | 63.17% | 3 | 3807 | 15991 | 27.62% | 68.76% | 3.61% |
| 77 | 992.00 us | 264.00 us | 357.00 us | 370.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 75.40% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 676.00 us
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
- roi_time: 676.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 174.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 25.73% | 31.60% |
| 2 | 133.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 19.67% | 25.59% |
| 3 | 45.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.65% | 7.12% |
| 4 | 35.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.17% | 5.47% |
| 5 | 34.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.02% | 5.21% |
| 6 | 25.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.69% | 4.01% |
| 7 | 24.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.55% | 4.05% |
| 8 | 24.00 us | 1974 | 415 | 21.02% | 92 | 372 | 2 | 40 | 0 | 3.55% | 3.81% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 27.80 ms | 82.02% | 367 | 6.09 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 33.89 ms | 24.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.89 ms | 64.52% | 72 | 2.14 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 6.03 ms | 44.00 us | 7 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 899.00 us | 71.34% | 2 | 361.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.26 ms | 157.00 us | 5 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 185.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.56% | 0.56% |
| 2 | 174.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.53% | 1.10% |
| 3 | 158.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.48% | 1.58% |
| 4 | 155.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.47% | 2.06% |
| 5 | 147.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.45% | 2.51% |
| 6 | 140.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.42% | 2.94% |
| 7 | 133.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 3.35% |
| 8 | 120.00 us | 11934 | 2990 | 25.05% | 644 | 2846 | 1 | 77 | 0.36% | 3.71% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.32 ms | 676.00 us | 558.00 us | 82.54% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 1.37 ms | 484.00 us | 395.00 us | 81.61% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 1.09 ms | 475.00 us | 348.00 us | 73.26% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 1.16 ms | 426.00 us | 342.00 us | 80.28% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 20 | 1.17 ms | 466.00 us | 334.00 us | 71.67% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 6 | 27 | 1.20 ms | 422.00 us | 331.00 us | 78.43% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 13 | 1.11 ms | 474.00 us | 313.00 us | 66.03% | 27412 | 77.38% | 7 | 9 | 35425 | 2 |
| 8 | 117 | 1.11 ms | 429.00 us | 313.00 us | 72.96% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 121 | 1.16 ms | 453.00 us | 310.00 us | 68.43% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 10 | 116 | 1.05 ms | 373.00 us | 299.00 us | 80.16% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 150 | 1.02 ms | 403.00 us | 294.00 us | 72.95% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |
| 12 | 70 | 1.05 ms | 373.00 us | 294.00 us | 78.82% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 558.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 395.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 348.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 342.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 20 | 334.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 6 | 27 | 331.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 13 | 313.00 us | 7 | 27412 | 6 | 1 | 0 | small |
| 8 | 117 | 313.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.71 ms | 82.00 us | 32.00 us | 200.00 us |
| 4-7 | 125 | 672 | 1751330 | 20.75 ms | 165.00 us | 30.00 us | 313.00 us |
| 8-11 | 29 | 259 | 639834 | 7.80 ms | 269.00 us | 30.00 us | 558.00 us |
| 12+ | 1 | 12 | 26041 | 331.00 us | 331.00 us | 27.00 us | 331.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 13.18 us | 12.00 us | 23.00 us | 77.00 us | 13.95 ms |
| background_clear | 1 ns | 0 ns | 0 ns | 2.00 us | 2.00 us |
| background_scan | 13.05 us | 12.00 us | 23.00 us | 76.00 us | 13.80 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.90 us | 13.00 us | 23.00 us | 96.00 us | 14.71 ms |
| quad_filter | 1.76 us | 2.00 us | 3.00 us | 13.00 us | 1.87 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.3052 |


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
| 0 | 1.48 ms | on_target | 671.00 us | 459.00 us | 350.00 us | 1.52 ms | 429.00 us | 891.00 us | 650.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 67.71% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 38 | 1.37 ms | on_target | 258.00 us | 628.00 us | 484.00 us | 1.63 ms | 842.00 us | 722.00 us | 516.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.61% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 1.32 ms | on_target | 256.00 us | 384.00 us | 676.00 us | 1.68 ms | 844.00 us | 966.00 us | 324.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.54% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 27 | 1.20 ms | on_target | 258.00 us | 515.00 us | 422.00 us | 1.80 ms | 842.00 us | 835.00 us | 578.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.43% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 20 | 1.17 ms | on_target | 267.00 us | 440.00 us | 466.00 us | 1.83 ms | 833.00 us | 910.00 us | 534.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.67% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 1.16 ms | on_target | 251.00 us | 455.00 us | 453.00 us | 1.84 ms | 849.00 us | 895.00 us | 547.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.43% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 1.16 ms | on_target | 258.00 us | 472.00 us | 426.00 us | 1.84 ms | 842.00 us | 878.00 us | 574.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.28% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 161 | 1.14 ms | on_target | 256.00 us | 402.00 us | 481.00 us | 1.86 ms | 844.00 us | 948.00 us | 519.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.50% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 124 | 1.13 ms | on_target | 261.00 us | 489.00 us | 376.00 us | 1.87 ms | 839.00 us | 861.00 us | 624.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.88% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 28 | 1.11 ms | on_target | 263.00 us | 541.00 us | 309.00 us | 1.89 ms | 837.00 us | 809.00 us | 691.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.05% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 117 | 1.11 ms | on_target | 256.00 us | 421.00 us | 429.00 us | 1.89 ms | 844.00 us | 929.00 us | 571.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.96% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 13 | 1.11 ms | on_target | 258.00 us | 374.00 us | 474.00 us | 1.89 ms | 842.00 us | 976.00 us | 526.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.03% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 169 | 1.10 ms | on_target | 254.00 us | 470.00 us | 374.00 us | 1.90 ms | 846.00 us | 880.00 us | 626.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.27% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 199 | 1.09 ms | on_target | 250.00 us | 364.00 us | 475.00 us | 1.91 ms | 850.00 us | 986.00 us | 525.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.26% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 34 | 1.08 ms | on_target | 259.00 us | 499.00 us | 321.00 us | 1.92 ms | 841.00 us | 851.00 us | 679.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.17% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 160 | 1.08 ms | on_target | 250.00 us | 416.00 us | 411.00 us | 1.92 ms | 850.00 us | 934.00 us | 589.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.00% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 45 | 1.07 ms | on_target | 264.00 us | 456.00 us | 351.00 us | 1.93 ms | 836.00 us | 894.00 us | 649.00 us | 4728 | 11 | 11 | 24303 | 8 | 84.24% | 73.50% | 3 | 1 | 19890 | 5250 | 14131 | 509 | 19074 | 15215 | 15215 | 0 | 0 | 575 | 522 |
| 36 | 1.06 ms | on_target | 258.00 us | 492.00 us | 314.00 us | 1.94 ms | 842.00 us | 858.00 us | 686.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.66% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 30 | 1.06 ms | on_target | 263.00 us | 513.00 us | 285.00 us | 1.94 ms | 837.00 us | 837.00 us | 715.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.91% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 153 | 1.06 ms | on_target | 250.00 us | 428.00 us | 380.00 us | 1.94 ms | 850.00 us | 922.00 us | 620.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 66.05% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.48 ms | on_target | 671.00 us | 459.00 us | 350.00 us | 1.52 ms | 429.00 us | 891.00 us | 650.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 67.71% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 108 | 891.00 us | on_target | 269.00 us | 393.00 us | 228.00 us | 2.11 ms | 831.00 us | 957.00 us | 772.00 us | 3930 | 7 | 7 | 18933 | 4 | 50.21% | 51.31% | 3 | 2 | 16881 | 4412 | 12018 | 451 | 16047 | 12990 | 12990 | 0 | 0 | 521 | 482 |
| 91 | 789.00 us | on_target | 268.00 us | 407.00 us | 113.00 us | 2.21 ms | 832.00 us | 943.00 us | 887.00 us | 4830 | 4 | 4 | 9908 | 2 | 55.65% | 50.44% | 2 | 1 | 17386 | 5258 | 11722 | 406 | 16554 | 12596 | 12596 | 0 | 0 | 468 | 428 |
| 20 | 1.17 ms | on_target | 267.00 us | 440.00 us | 466.00 us | 1.83 ms | 833.00 us | 910.00 us | 534.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.67% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 62 | 1.01 ms | on_target | 267.00 us | 422.00 us | 317.00 us | 1.99 ms | 833.00 us | 928.00 us | 683.00 us | 4471 | 10 | 10 | 21487 | 8 | 83.77% | 75.39% | 2 | 2 | 17764 | 4928 | 12400 | 436 | 16959 | 13341 | 13341 | 0 | 0 | 505 | 457 |
| 98 | 767.00 us | on_target | 267.00 us | 339.00 us | 160.00 us | 2.23 ms | 833.00 us | 1.01 ms | 840.00 us | 3295 | 6 | 6 | 14131 | 4 | 59.50% | 57.50% | 2 | 2 | 13814 | 3707 | 9708 | 399 | 12999 | 10563 | 10563 | 0 | 0 | 456 | 412 |
| 107 | 755.00 us | on_target | 267.00 us | 377.00 us | 110.00 us | 2.25 ms | 833.00 us | 973.00 us | 890.00 us | 3742 | 3 | 3 | 9519 | 2 | 62.81% | 61.81% | 1 | 1 | 15932 | 4191 | 11324 | 417 | 15082 | 12216 | 12216 | 0 | 0 | 475 | 449 |
| 65 | 823.00 us | on_target | 266.00 us | 414.00 us | 143.00 us | 2.18 ms | 834.00 us | 936.00 us | 857.00 us | 4632 | 6 | 6 | 10841 | 3 | 48.12% | 50.34% | 3 | 0 | 17702 | 5091 | 12146 | 465 | 16891 | 13121 | 13121 | 0 | 0 | 510 | 459 |
| 99 | 824.00 us | on_target | 266.00 us | 324.00 us | 233.00 us | 2.18 ms | 834.00 us | 1.03 ms | 767.00 us | 2946 | 8 | 8 | 17940 | 6 | 67.19% | 66.95% | 2 | 2 | 13195 | 3383 | 9398 | 414 | 12393 | 10290 | 10290 | 0 | 0 | 478 | 437 |
| 104 | 815.00 us | on_target | 266.00 us | 353.00 us | 195.00 us | 2.19 ms | 834.00 us | 997.00 us | 805.00 us | 3583 | 6 | 6 | 16331 | 3 | 43.04% | 49.74% | 3 | 1 | 14762 | 3981 | 10401 | 380 | 13942 | 11217 | 11217 | 0 | 0 | 436 | 398 |
| 197 | 970.00 us | on_target | 266.00 us | 380.00 us | 323.00 us | 2.03 ms | 834.00 us | 970.00 us | 677.00 us | 3736 | 9 | 9 | 27510 | 7 | 62.81% | 65.94% | 2 | 1 | 16301 | 4261 | 11526 | 514 | 15470 | 12653 | 12653 | 0 | 0 | 613 | 525 |
| 8 | 746.00 us | on_target | 265.00 us | 357.00 us | 123.00 us | 2.25 ms | 835.00 us | 993.00 us | 877.00 us | 2813 | 5 | 5 | 8815 | 4 | 88.39% | 75.60% | 1 | 0 | 16706 | 3285 | 12986 | 435 | 15878 | 13938 | 13938 | 0 | 0 | 517 | 472 |
| 53 | 992.00 us | on_target | 265.00 us | 480.00 us | 247.00 us | 2.01 ms | 835.00 us | 870.00 us | 753.00 us | 5421 | 8 | 8 | 16169 | 7 | 90.36% | 79.35% | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 95 | 924.00 us | on_target | 265.00 us | 408.00 us | 250.00 us | 2.08 ms | 835.00 us | 942.00 us | 750.00 us | 4777 | 9 | 9 | 20419 | 6 | 58.74% | 58.80% | 3 | 2 | 16662 | 5227 | 11007 | 428 | 15841 | 11924 | 11924 | 0 | 0 | 489 | 450 |
| 111 | 975.00 us | on_target | 265.00 us | 469.00 us | 240.00 us | 2.02 ms | 835.00 us | 881.00 us | 760.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 67.91% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |
| 143 | 808.00 us | on_target | 265.00 us | 389.00 us | 153.00 us | 2.19 ms | 835.00 us | 961.00 us | 847.00 us | 4167 | 5 | 5 | 15146 | 2 | 25.72% | 30.71% | 3 | 2 | 15924 | 4648 | 10788 | 488 | 15121 | 11837 | 11837 | 0 | 0 | 561 | 481 |
| 42 | 942.00 us | on_target | 264.00 us | 449.00 us | 228.00 us | 2.06 ms | 836.00 us | 901.00 us | 772.00 us | 4747 | 7 | 7 | 14681 | 7 | 100.00% | 85.08% | 0 | 0 | 19010 | 5262 | 13279 | 469 | 18174 | 14301 | 14301 | 0 | 0 | 553 | 515 |
| 45 | 1.07 ms | on_target | 264.00 us | 456.00 us | 351.00 us | 1.93 ms | 836.00 us | 894.00 us | 649.00 us | 4728 | 11 | 11 | 24303 | 8 | 84.24% | 73.50% | 3 | 1 | 19890 | 5250 | 14131 | 509 | 19074 | 15215 | 15215 | 0 | 0 | 575 | 522 |
| 48 | 978.00 us | on_target | 264.00 us | 465.00 us | 248.00 us | 2.02 ms | 836.00 us | 885.00 us | 752.00 us | 5097 | 8 | 8 | 18476 | 6 | 86.20% | 75.00% | 2 | 1 | 20139 | 5620 | 14033 | 486 | 19331 | 15093 | 15093 | 0 | 0 | 574 | 523 |
| 56 | 1.03 ms | on_target | 264.00 us | 457.00 us | 311.00 us | 1.97 ms | 836.00 us | 893.00 us | 689.00 us | 5157 | 10 | 10 | 20519 | 9 | 92.03% | 80.70% | 1 | 0 | 19243 | 5694 | 13058 | 491 | 18412 | 14135 | 14135 | 0 | 0 | 586 | 537 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.37 ms | on_target | 258.00 us | 628.00 us | 484.00 us | 1.63 ms | 842.00 us | 722.00 us | 516.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.61% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 972.00 us | on_target | 263.00 us | 542.00 us | 165.00 us | 2.03 ms | 837.00 us | 808.00 us | 835.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.03% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.11 ms | on_target | 263.00 us | 541.00 us | 309.00 us | 1.89 ms | 837.00 us | 809.00 us | 691.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.05% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.04 ms | on_target | 257.00 us | 532.00 us | 253.00 us | 1.96 ms | 843.00 us | 818.00 us | 747.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.70% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 979.00 us | on_target | 259.00 us | 527.00 us | 192.00 us | 2.02 ms | 841.00 us | 823.00 us | 808.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.60% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 1.00 ms | on_target | 259.00 us | 527.00 us | 214.00 us | 2.00 ms | 841.00 us | 823.00 us | 786.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.63% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 27 | 1.20 ms | on_target | 258.00 us | 515.00 us | 422.00 us | 1.80 ms | 842.00 us | 835.00 us | 578.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.43% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 30 | 1.06 ms | on_target | 263.00 us | 513.00 us | 285.00 us | 1.94 ms | 837.00 us | 837.00 us | 715.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.91% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 32 | 900.00 us | on_target | 258.00 us | 511.00 us | 129.00 us | 2.10 ms | 842.00 us | 839.00 us | 871.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.27% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 40 | 996.00 us | on_target | 258.00 us | 502.00 us | 236.00 us | 2.00 ms | 842.00 us | 848.00 us | 764.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.06% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 34 | 1.08 ms | on_target | 259.00 us | 499.00 us | 321.00 us | 1.92 ms | 841.00 us | 851.00 us | 679.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.17% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 35 | 1.02 ms | on_target | 262.00 us | 499.00 us | 256.00 us | 1.98 ms | 838.00 us | 851.00 us | 744.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.00% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 977.00 us | on_target | 263.00 us | 494.00 us | 219.00 us | 2.02 ms | 837.00 us | 856.00 us | 781.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.21% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 36 | 1.06 ms | on_target | 258.00 us | 492.00 us | 314.00 us | 1.94 ms | 842.00 us | 858.00 us | 686.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.66% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 124 | 1.13 ms | on_target | 261.00 us | 489.00 us | 376.00 us | 1.87 ms | 839.00 us | 861.00 us | 624.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.88% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 53 | 992.00 us | on_target | 265.00 us | 480.00 us | 247.00 us | 2.01 ms | 835.00 us | 870.00 us | 753.00 us | 5421 | 8 | 8 | 16169 | 7 | 90.36% | 79.35% | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 118 | 863.00 us | on_target | 261.00 us | 477.00 us | 124.00 us | 2.14 ms | 839.00 us | 873.00 us | 876.00 us | 5604 | 4 | 4 | 10818 | 3 | 67.82% | 66.12% | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 41 | 869.00 us | on_target | 261.00 us | 476.00 us | 131.00 us | 2.13 ms | 839.00 us | 874.00 us | 869.00 us | 5428 | 5 | 5 | 8385 | 5 | 100.00% | 83.20% | 0 | 0 | 20105 | 5976 | 13624 | 505 | 19281 | 14713 | 14713 | 0 | 0 | 584 | 548 |
| 55 | 991.00 us | on_target | 259.00 us | 475.00 us | 255.00 us | 2.01 ms | 841.00 us | 875.00 us | 745.00 us | 5482 | 9 | 9 | 18187 | 7 | 83.48% | 73.72% | 2 | 1 | 19908 | 6051 | 13352 | 505 | 19083 | 14469 | 14469 | 0 | 0 | 612 | 569 |
| 50 | 937.00 us | on_target | 262.00 us | 473.00 us | 201.00 us | 2.06 ms | 838.00 us | 877.00 us | 799.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.64% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.32 ms | on_target | 256.00 us | 384.00 us | 676.00 us | 1.68 ms | 844.00 us | 966.00 us | 324.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.54% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 38 | 1.37 ms | on_target | 258.00 us | 628.00 us | 484.00 us | 1.63 ms | 842.00 us | 722.00 us | 516.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.61% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 161 | 1.14 ms | on_target | 256.00 us | 402.00 us | 481.00 us | 1.86 ms | 844.00 us | 948.00 us | 519.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.50% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 1.09 ms | on_target | 250.00 us | 364.00 us | 475.00 us | 1.91 ms | 850.00 us | 986.00 us | 525.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.26% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 13 | 1.11 ms | on_target | 258.00 us | 374.00 us | 474.00 us | 1.89 ms | 842.00 us | 976.00 us | 526.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.03% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 20 | 1.17 ms | on_target | 267.00 us | 440.00 us | 466.00 us | 1.83 ms | 833.00 us | 910.00 us | 534.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.67% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 1.16 ms | on_target | 251.00 us | 455.00 us | 453.00 us | 1.84 ms | 849.00 us | 895.00 us | 547.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.43% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 117 | 1.11 ms | on_target | 256.00 us | 421.00 us | 429.00 us | 1.89 ms | 844.00 us | 929.00 us | 571.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.96% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 1.16 ms | on_target | 258.00 us | 472.00 us | 426.00 us | 1.84 ms | 842.00 us | 878.00 us | 574.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.28% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 1.20 ms | on_target | 258.00 us | 515.00 us | 422.00 us | 1.80 ms | 842.00 us | 835.00 us | 578.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.43% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 160 | 1.08 ms | on_target | 250.00 us | 416.00 us | 411.00 us | 1.92 ms | 850.00 us | 934.00 us | 589.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.00% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 150 | 1.02 ms | on_target | 250.00 us | 364.00 us | 403.00 us | 1.98 ms | 850.00 us | 986.00 us | 597.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 72.95% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 1.06 ms | on_target | 250.00 us | 428.00 us | 380.00 us | 1.94 ms | 850.00 us | 922.00 us | 620.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 66.05% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 124 | 1.13 ms | on_target | 261.00 us | 489.00 us | 376.00 us | 1.87 ms | 839.00 us | 861.00 us | 624.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.88% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 157 | 1.01 ms | on_target | 249.00 us | 385.00 us | 376.00 us | 1.99 ms | 851.00 us | 965.00 us | 624.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 56.64% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 169 | 1.10 ms | on_target | 254.00 us | 470.00 us | 374.00 us | 1.90 ms | 846.00 us | 880.00 us | 626.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.27% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 70 | 1.05 ms | on_target | 258.00 us | 417.00 us | 373.00 us | 1.95 ms | 842.00 us | 933.00 us | 627.00 us | 4667 | 10 | 10 | 25338 | 9 | 91.28% | 78.82% | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 116 | 1.05 ms | on_target | 250.00 us | 430.00 us | 373.00 us | 1.95 ms | 850.00 us | 920.00 us | 627.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 80.16% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 130 | 994.00 us | on_target | 250.00 us | 371.00 us | 372.00 us | 2.01 ms | 850.00 us | 979.00 us | 628.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 63.17% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 163 | 1.01 ms | on_target | 251.00 us | 389.00 us | 372.00 us | 1.99 ms | 849.00 us | 961.00 us | 628.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 78.22% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.16 ms | on_target | 251.00 us | 455.00 us | 453.00 us | 1.84 ms | 849.00 us | 895.00 us | 547.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.43% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.32 ms | on_target | 256.00 us | 384.00 us | 676.00 us | 1.68 ms | 844.00 us | 966.00 us | 324.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.54% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.11 ms | on_target | 256.00 us | 421.00 us | 429.00 us | 1.89 ms | 844.00 us | 929.00 us | 571.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.96% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.13 ms | on_target | 261.00 us | 489.00 us | 376.00 us | 1.87 ms | 839.00 us | 861.00 us | 624.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.88% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 994.00 us | on_target | 250.00 us | 371.00 us | 372.00 us | 2.01 ms | 850.00 us | 979.00 us | 628.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 63.17% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 1.02 ms | on_target | 257.00 us | 411.00 us | 349.00 us | 1.98 ms | 843.00 us | 939.00 us | 651.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 55.58% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.05 ms | on_target | 250.00 us | 430.00 us | 373.00 us | 1.95 ms | 850.00 us | 920.00 us | 627.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 80.16% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.14 ms | on_target | 256.00 us | 402.00 us | 481.00 us | 1.86 ms | 844.00 us | 948.00 us | 519.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.50% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 942.00 us | on_target | 251.00 us | 359.00 us | 330.00 us | 2.06 ms | 849.00 us | 991.00 us | 670.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 60.60% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.09 ms | on_target | 250.00 us | 364.00 us | 475.00 us | 1.91 ms | 850.00 us | 986.00 us | 525.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.26% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.08 ms | on_target | 250.00 us | 416.00 us | 411.00 us | 1.92 ms | 850.00 us | 934.00 us | 589.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.00% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.11 ms | on_target | 258.00 us | 374.00 us | 474.00 us | 1.89 ms | 842.00 us | 976.00 us | 526.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.03% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.01 ms | on_target | 249.00 us | 385.00 us | 376.00 us | 1.99 ms | 851.00 us | 965.00 us | 624.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 56.64% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.17 ms | on_target | 267.00 us | 440.00 us | 466.00 us | 1.83 ms | 833.00 us | 910.00 us | 534.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.67% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.16 ms | on_target | 258.00 us | 472.00 us | 426.00 us | 1.84 ms | 842.00 us | 878.00 us | 574.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.28% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.37 ms | on_target | 258.00 us | 628.00 us | 484.00 us | 1.63 ms | 842.00 us | 722.00 us | 516.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.61% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 1.00 ms | on_target | 258.00 us | 390.00 us | 352.00 us | 2.00 ms | 842.00 us | 960.00 us | 648.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 81.81% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 1.02 ms | on_target | 250.00 us | 364.00 us | 403.00 us | 1.98 ms | 850.00 us | 986.00 us | 597.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 72.95% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 910.00 us | on_target | 251.00 us | 360.00 us | 298.00 us | 2.09 ms | 849.00 us | 990.00 us | 702.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 52.01% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.10 ms | on_target | 254.00 us | 470.00 us | 374.00 us | 1.90 ms | 846.00 us | 880.00 us | 626.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.27% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.37 ms | on_target | 258.00 us | 628.00 us | 484.00 us | 1.63 ms | 842.00 us | 722.00 us | 516.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.61% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 972.00 us | on_target | 263.00 us | 542.00 us | 165.00 us | 2.03 ms | 837.00 us | 808.00 us | 835.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.03% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.11 ms | on_target | 263.00 us | 541.00 us | 309.00 us | 1.89 ms | 837.00 us | 809.00 us | 691.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.05% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 979.00 us | on_target | 259.00 us | 527.00 us | 192.00 us | 2.02 ms | 841.00 us | 823.00 us | 808.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.60% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.04 ms | on_target | 257.00 us | 532.00 us | 253.00 us | 1.96 ms | 843.00 us | 818.00 us | 747.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.70% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 1.00 ms | on_target | 259.00 us | 527.00 us | 214.00 us | 2.00 ms | 841.00 us | 823.00 us | 786.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.63% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.10 ms | on_target | 254.00 us | 470.00 us | 374.00 us | 1.90 ms | 846.00 us | 880.00 us | 626.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.27% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.06 ms | on_target | 263.00 us | 513.00 us | 285.00 us | 1.94 ms | 837.00 us | 837.00 us | 715.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.91% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 996.00 us | on_target | 258.00 us | 502.00 us | 236.00 us | 2.00 ms | 842.00 us | 848.00 us | 764.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.06% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.13 ms | on_target | 261.00 us | 489.00 us | 376.00 us | 1.87 ms | 839.00 us | 861.00 us | 624.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.88% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.04 ms | on_target | 250.00 us | 463.00 us | 330.00 us | 1.96 ms | 850.00 us | 887.00 us | 670.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 63.03% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 900.00 us | on_target | 258.00 us | 511.00 us | 129.00 us | 2.10 ms | 842.00 us | 839.00 us | 871.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.27% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 950.00 us | on_target | 250.00 us | 467.00 us | 232.00 us | 2.05 ms | 850.00 us | 883.00 us | 768.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 57.32% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 954.00 us | on_target | 251.00 us | 458.00 us | 244.00 us | 2.05 ms | 849.00 us | 892.00 us | 756.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 54.09% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.20 ms | on_target | 258.00 us | 515.00 us | 422.00 us | 1.80 ms | 842.00 us | 835.00 us | 578.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.43% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.06 ms | on_target | 258.00 us | 492.00 us | 314.00 us | 1.94 ms | 842.00 us | 858.00 us | 686.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.66% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.03 ms | on_target | 251.00 us | 452.00 us | 327.00 us | 1.97 ms | 849.00 us | 898.00 us | 673.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 66.36% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 957.00 us | on_target | 255.00 us | 467.00 us | 234.00 us | 2.04 ms | 845.00 us | 883.00 us | 766.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.47% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 1.02 ms | on_target | 262.00 us | 499.00 us | 256.00 us | 1.98 ms | 838.00 us | 851.00 us | 744.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.00% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 977.00 us | on_target | 263.00 us | 494.00 us | 219.00 us | 2.02 ms | 837.00 us | 856.00 us | 781.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.21% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.37 ms | on_target | 258.00 us | 628.00 us | 484.00 us | 1.63 ms | 842.00 us | 722.00 us | 516.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.61% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 972.00 us | on_target | 263.00 us | 542.00 us | 165.00 us | 2.03 ms | 837.00 us | 808.00 us | 835.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.03% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.11 ms | on_target | 263.00 us | 541.00 us | 309.00 us | 1.89 ms | 837.00 us | 809.00 us | 691.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.05% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.04 ms | on_target | 257.00 us | 532.00 us | 253.00 us | 1.96 ms | 843.00 us | 818.00 us | 747.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.70% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 979.00 us | on_target | 259.00 us | 527.00 us | 192.00 us | 2.02 ms | 841.00 us | 823.00 us | 808.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.60% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 1.00 ms | on_target | 259.00 us | 527.00 us | 214.00 us | 2.00 ms | 841.00 us | 823.00 us | 786.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.63% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.06 ms | on_target | 263.00 us | 513.00 us | 285.00 us | 1.94 ms | 837.00 us | 837.00 us | 715.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.91% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.20 ms | on_target | 258.00 us | 515.00 us | 422.00 us | 1.80 ms | 842.00 us | 835.00 us | 578.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.43% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 1.02 ms | on_target | 262.00 us | 499.00 us | 256.00 us | 1.98 ms | 838.00 us | 851.00 us | 744.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.00% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 900.00 us | on_target | 258.00 us | 511.00 us | 129.00 us | 2.10 ms | 842.00 us | 839.00 us | 871.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.27% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.06 ms | on_target | 258.00 us | 492.00 us | 314.00 us | 1.94 ms | 842.00 us | 858.00 us | 686.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.66% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.08 ms | on_target | 259.00 us | 499.00 us | 321.00 us | 1.92 ms | 841.00 us | 851.00 us | 679.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.17% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 977.00 us | on_target | 263.00 us | 494.00 us | 219.00 us | 2.02 ms | 837.00 us | 856.00 us | 781.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.21% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 996.00 us | on_target | 258.00 us | 502.00 us | 236.00 us | 2.00 ms | 842.00 us | 848.00 us | 764.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.06% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.13 ms | on_target | 261.00 us | 489.00 us | 376.00 us | 1.87 ms | 839.00 us | 861.00 us | 624.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.88% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.10 ms | on_target | 254.00 us | 470.00 us | 374.00 us | 1.90 ms | 846.00 us | 880.00 us | 626.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.27% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 950.00 us | on_target | 250.00 us | 467.00 us | 232.00 us | 2.05 ms | 850.00 us | 883.00 us | 768.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 57.32% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 937.00 us | on_target | 262.00 us | 473.00 us | 201.00 us | 2.06 ms | 838.00 us | 877.00 us | 799.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.64% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 957.00 us | on_target | 255.00 us | 467.00 us | 234.00 us | 2.04 ms | 845.00 us | 883.00 us | 766.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.47% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 975.00 us | on_target | 265.00 us | 469.00 us | 240.00 us | 2.02 ms | 835.00 us | 881.00 us | 760.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 67.91% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

