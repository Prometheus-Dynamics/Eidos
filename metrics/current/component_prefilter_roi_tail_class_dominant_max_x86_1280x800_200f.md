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
| estimated_total | 913.15 us | 908.55 us | 1.11 ms | 1.43 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 256.23 us | 251.94 us | 264.38 us | 622.29 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 405.70 us | 397.47 us | 496.21 us | 615.29 us |
| run_length_ccl_scan | 390.05 us | 382.98 us | 475.61 us | 590.38 us |
| run_length_ccl_finalize | 15.29 us | 14.85 us | 20.54 us | 25.32 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 15.29 us | 14.85 us | 20.54 us | 25.32 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 251.22 us | 243.73 us | 418.97 us | 673.14 us |
| roi_decode | 3.62 us | 3.28 us | 7.17 us | 10.31 us |
| roi_prefilter_candidate_decode_total | 254.96 us | 247.79 us | 422.32 us | 676.50 us |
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
| diagnostic max without single slowest frame | 1.35 ms |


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
| total | 0 | 1.43 ms | 622.00 us | 460.00 us | 346.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 68.78% | 3389 |
| ccl | 38 | 1.33 ms | 249.00 us | 615.00 us | 465.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 81.50% | 7905 |
| roi | 3 | 1.32 ms | 260.00 us | 387.00 us | 673.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 82.16% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.43 ms | 460.00 us | 346.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.33 ms | 615.00 us | 465.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.32 ms | 387.00 us | 673.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.32 ms | 260.00 us | 387.00 us | 673.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 82.16% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 20 | 1.35 ms | 258.00 us | 495.00 us | 601.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 64.89% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 161 | 1.14 ms | 249.00 us | 406.00 us | 488.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 39.54% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 1.09 ms | 251.00 us | 358.00 us | 478.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 73.43% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 121 | 1.17 ms | 257.00 us | 451.00 us | 458.00 us | 12 | 62970 | 8 | 57681 | 7210 | 38640 | 6 | 88.21% | 67.68% | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 13 | 1.10 ms | 261.00 us | 382.00 us | 454.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 63.65% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 117 | 1.11 ms | 250.00 us | 426.00 us | 434.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 71.88% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 150 | 1.01 ms | 257.00 us | 352.00 us | 400.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 73.00% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 77 | 956.00 us | 247.00 us | 342.00 us | 365.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 74.24% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 673.00 us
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
- roi_time: 673.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 164.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.36% | 31.60% |
| 2 | 133.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 19.76% | 25.59% |
| 3 | 45.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.68% | 7.12% |
| 4 | 35.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.20% | 5.47% |
| 5 | 34.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.05% | 5.21% |
| 6 | 26.00 us | 1364 | 532 | 39.00% | 101 | 472 | 0 | 31 | 0 | 3.86% | 2.63% |
| 7 | 25.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.71% | 4.01% |
| 8 | 24.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.56% | 4.05% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 27.67 ms | 81.99% | 367 | 6.08 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 33.74 ms | 24.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.90 ms | 64.53% | 72 | 2.14 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 6.04 ms | 45.00 us | 7 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 881.00 us | 70.53% | 2 | 368.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.25 ms | 156.00 us | 5 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 185.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 164.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.50% | 1.07% |
| 3 | 159.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.49% | 1.56% |
| 4 | 155.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.47% | 2.04% |
| 5 | 144.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.44% | 2.48% |
| 6 | 133.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 2.89% |
| 7 | 130.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.29% |
| 8 | 114.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.35% | 3.64% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.32 ms | 673.00 us | 553.00 us | 82.16% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 20 | 1.35 ms | 601.00 us | 390.00 us | 64.89% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 3 | 38 | 1.33 ms | 465.00 us | 379.00 us | 81.50% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 199 | 1.09 ms | 478.00 us | 351.00 us | 73.43% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 5 | 49 | 1.12 ms | 418.00 us | 337.00 us | 80.62% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 6 | 27 | 1.15 ms | 410.00 us | 322.00 us | 78.53% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 117 | 1.11 ms | 434.00 us | 312.00 us | 71.88% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 8 | 121 | 1.17 ms | 458.00 us | 310.00 us | 67.68% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 116 | 1.06 ms | 380.00 us | 307.00 us | 80.78% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 9 | 1.01 ms | 360.00 us | 296.00 us | 82.22% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |
| 11 | 163 | 1.01 ms | 372.00 us | 293.00 us | 78.76% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 7 | 995.00 us | 356.00 us | 293.00 us | 82.30% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 553.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 20 | 390.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 3 | 38 | 379.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 199 | 351.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 5 | 49 | 337.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 6 | 27 | 322.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 117 | 312.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 8 | 121 | 310.00 us | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.70 ms | 82.00 us | 32.00 us | 195.00 us |
| 4-7 | 125 | 672 | 1751330 | 20.60 ms | 164.00 us | 30.00 us | 312.00 us |
| 8-11 | 29 | 259 | 639834 | 7.82 ms | 269.00 us | 30.00 us | 553.00 us |
| 12+ | 1 | 12 | 26041 | 322.00 us | 322.00 us | 26.00 us | 322.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 13.00 us | 12.00 us | 23.00 us | 77.00 us | 13.76 ms |
| background_clear | 1 ns | 0 ns | 0 ns | 1.00 us | 2.00 us |
| background_scan | 12.89 us | 12.00 us | 22.00 us | 76.00 us | 13.64 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.80 us | 12.00 us | 23.00 us | 96.00 us | 14.61 ms |
| quad_filter | 1.97 us | 2.00 us | 4.00 us | 11.00 us | 2.09 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.3028 |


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
| 0 | 1.43 ms | on_target | 622.00 us | 460.00 us | 346.00 us | 1.57 ms | 478.00 us | 890.00 us | 654.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 68.78% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 20 | 1.35 ms | on_target | 258.00 us | 495.00 us | 601.00 us | 1.65 ms | 842.00 us | 855.00 us | 399.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 64.89% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 38 | 1.33 ms | on_target | 249.00 us | 615.00 us | 465.00 us | 1.67 ms | 851.00 us | 735.00 us | 535.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.50% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 1.32 ms | on_target | 260.00 us | 387.00 us | 673.00 us | 1.68 ms | 840.00 us | 963.00 us | 327.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.16% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 121 | 1.17 ms | on_target | 257.00 us | 451.00 us | 458.00 us | 1.83 ms | 843.00 us | 899.00 us | 542.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 67.68% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 27 | 1.15 ms | on_target | 249.00 us | 485.00 us | 410.00 us | 1.85 ms | 851.00 us | 865.00 us | 590.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.53% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 161 | 1.14 ms | on_target | 249.00 us | 406.00 us | 488.00 us | 1.86 ms | 851.00 us | 944.00 us | 512.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.54% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 49 | 1.12 ms | on_target | 250.00 us | 453.00 us | 418.00 us | 1.88 ms | 850.00 us | 897.00 us | 582.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.62% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 117 | 1.11 ms | on_target | 250.00 us | 426.00 us | 434.00 us | 1.89 ms | 850.00 us | 924.00 us | 566.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 71.88% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.10 ms | on_target | 250.00 us | 468.00 us | 386.00 us | 1.90 ms | 850.00 us | 882.00 us | 614.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.65% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 160 | 1.10 ms | on_target | 258.00 us | 423.00 us | 419.00 us | 1.90 ms | 842.00 us | 927.00 us | 581.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.89% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.10 ms | on_target | 261.00 us | 382.00 us | 454.00 us | 1.90 ms | 839.00 us | 968.00 us | 546.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.65% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 169 | 1.10 ms | on_target | 252.00 us | 465.00 us | 378.00 us | 1.90 ms | 848.00 us | 885.00 us | 622.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.96% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 199 | 1.09 ms | on_target | 251.00 us | 358.00 us | 478.00 us | 1.91 ms | 849.00 us | 992.00 us | 522.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.43% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 34 | 1.08 ms | on_target | 260.00 us | 498.00 us | 325.00 us | 1.92 ms | 840.00 us | 852.00 us | 675.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.69% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 112 | 1.08 ms | on_target | 250.00 us | 563.00 us | 262.00 us | 1.92 ms | 850.00 us | 787.00 us | 738.00 us | 5611 | 5 | 5 | 22176 | 3 | 70.93% | 68.32% | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 116 | 1.06 ms | on_target | 250.00 us | 429.00 us | 380.00 us | 1.94 ms | 850.00 us | 921.00 us | 620.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 80.78% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 1.06 ms | on_target | 255.00 us | 421.00 us | 383.00 us | 1.94 ms | 845.00 us | 929.00 us | 617.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 66.05% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 28 | 1.06 ms | on_target | 244.00 us | 521.00 us | 292.00 us | 1.94 ms | 856.00 us | 829.00 us | 708.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.02% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 168 | 1.05 ms | on_target | 250.00 us | 464.00 us | 332.00 us | 1.95 ms | 850.00 us | 886.00 us | 668.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 63.25% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.43 ms | on_target | 622.00 us | 460.00 us | 346.00 us | 1.57 ms | 478.00 us | 890.00 us | 654.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 68.78% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 21 | 995.00 us | on_target | 309.00 us | 400.00 us | 286.00 us | 2.00 ms | 791.00 us | 950.00 us | 714.00 us | 3923 | 9 | 9 | 20225 | 8 | 92.24% | 78.67% | 1 | 0 | 18320 | 4481 | 13335 | 504 | 17511 | 14438 | 14438 | 0 | 0 | 599 | 558 |
| 75 | 817.00 us | on_target | 267.00 us | 367.00 us | 182.00 us | 2.18 ms | 833.00 us | 983.00 us | 818.00 us | 3722 | 6 | 6 | 13668 | 5 | 83.15% | 75.27% | 1 | 1 | 15065 | 4224 | 10374 | 467 | 14243 | 11393 | 11393 | 0 | 0 | 552 | 502 |
| 16 | 887.00 us | on_target | 265.00 us | 382.00 us | 240.00 us | 2.11 ms | 835.00 us | 968.00 us | 760.00 us | 3090 | 8 | 8 | 17698 | 8 | 100.00% | 83.75% | 0 | 0 | 16747 | 3600 | 12711 | 436 | 15931 | 13683 | 13683 | 0 | 0 | 536 | 510 |
| 86 | 885.00 us | on_target | 265.00 us | 334.00 us | 285.00 us | 2.12 ms | 835.00 us | 1.02 ms | 715.00 us | 3141 | 10 | 10 | 21648 | 7 | 70.30% | 67.71% | 3 | 1 | 13689 | 3643 | 9592 | 454 | 12888 | 10598 | 10598 | 0 | 0 | 552 | 502 |
| 94 | 929.00 us | on_target | 265.00 us | 419.00 us | 244.00 us | 2.07 ms | 835.00 us | 931.00 us | 756.00 us | 5112 | 7 | 7 | 17698 | 5 | 67.66% | 65.98% | 2 | 2 | 17680 | 5571 | 11674 | 435 | 16868 | 12616 | 12616 | 0 | 0 | 507 | 459 |
| 2 | 836.00 us | on_target | 264.00 us | 395.00 us | 175.00 us | 2.16 ms | 836.00 us | 955.00 us | 825.00 us | 2968 | 6 | 6 | 12247 | 4 | 85.60% | 75.42% | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |
| 15 | 908.00 us | on_target | 264.00 us | 388.00 us | 255.00 us | 2.09 ms | 836.00 us | 962.00 us | 745.00 us | 3161 | 7 | 7 | 22012 | 5 | 59.04% | 58.43% | 2 | 0 | 16978 | 3638 | 12930 | 410 | 16158 | 13859 | 13859 | 0 | 0 | 519 | 477 |
| 19 | 1.03 ms | on_target | 264.00 us | 432.00 us | 334.00 us | 1.97 ms | 836.00 us | 918.00 us | 666.00 us | 4210 | 9 | 9 | 26825 | 7 | 93.10% | 77.24% | 2 | 1 | 19270 | 4697 | 14125 | 448 | 18451 | 15118 | 15118 | 0 | 0 | 545 | 487 |
| 64 | 774.00 us | on_target | 264.00 us | 400.00 us | 109.00 us | 2.23 ms | 836.00 us | 950.00 us | 891.00 us | 4211 | 4 | 4 | 7817 | 3 | 74.09% | 67.88% | 1 | 1 | 16941 | 4684 | 11801 | 456 | 16109 | 12772 | 12772 | 0 | 0 | 515 | 473 |
| 85 | 726.00 us | on_target | 264.00 us | 342.00 us | 118.00 us | 2.27 ms | 836.00 us | 1.01 ms | 882.00 us | 3379 | 4 | 4 | 9494 | 2 | 47.33% | 55.93% | 2 | 2 | 13842 | 3897 | 9493 | 452 | 13032 | 10497 | 10497 | 0 | 0 | 552 | 518 |
| 12 | 912.00 us | on_target | 263.00 us | 383.00 us | 265.00 us | 2.09 ms | 837.00 us | 967.00 us | 735.00 us | 2932 | 7 | 7 | 19821 | 5 | 62.36% | 64.52% | 2 | 1 | 17044 | 3429 | 13182 | 433 | 16206 | 14158 | 14158 | 0 | 0 | 543 | 497 |
| 14 | 992.00 us | on_target | 263.00 us | 373.00 us | 354.00 us | 2.01 ms | 837.00 us | 977.00 us | 646.00 us | 2919 | 9 | 9 | 26186 | 8 | 77.14% | 74.57% | 1 | 0 | 16538 | 3396 | 12706 | 436 | 15723 | 13676 | 13676 | 0 | 0 | 534 | 477 |
| 71 | 915.00 us | on_target | 263.00 us | 389.00 us | 262.00 us | 2.08 ms | 837.00 us | 961.00 us | 738.00 us | 4170 | 8 | 8 | 18936 | 7 | 88.08% | 77.48% | 1 | 0 | 15944 | 4591 | 10960 | 393 | 15120 | 11809 | 11809 | 0 | 0 | 456 | 421 |
| 89 | 814.00 us | on_target | 263.00 us | 362.00 us | 188.00 us | 2.19 ms | 837.00 us | 988.00 us | 812.00 us | 3515 | 6 | 6 | 15225 | 4 | 65.16% | 64.36% | 2 | 2 | 15013 | 3927 | 10704 | 382 | 14207 | 11537 | 11537 | 0 | 0 | 451 | 412 |
| 98 | 759.00 us | on_target | 263.00 us | 336.00 us | 159.00 us | 2.24 ms | 837.00 us | 1.01 ms | 841.00 us | 3295 | 6 | 6 | 14131 | 4 | 59.50% | 57.86% | 2 | 2 | 13814 | 3707 | 9708 | 399 | 12999 | 10563 | 10563 | 0 | 0 | 456 | 412 |
| 118 | 848.00 us | on_target | 263.00 us | 460.00 us | 124.00 us | 2.15 ms | 837.00 us | 890.00 us | 876.00 us | 5604 | 4 | 4 | 10818 | 3 | 67.82% | 66.12% | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 4 | 881.00 us | on_target | 262.00 us | 384.00 us | 234.00 us | 2.12 ms | 838.00 us | 966.00 us | 766.00 us | 2664 | 8 | 8 | 15958 | 6 | 88.60% | 76.49% | 2 | 0 | 17673 | 3174 | 14009 | 490 | 16826 | 15081 | 15081 | 0 | 0 | 582 | 510 |
| 7 | 995.00 us | on_target | 262.00 us | 376.00 us | 356.00 us | 2.00 ms | 838.00 us | 974.00 us | 644.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 82.30% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 17 | 1.01 ms | on_target | 262.00 us | 396.00 us | 348.00 us | 1.99 ms | 838.00 us | 954.00 us | 652.00 us | 3378 | 8 | 8 | 24167 | 6 | 79.76% | 75.86% | 2 | 0 | 17587 | 3849 | 13308 | 430 | 16765 | 14253 | 14253 | 0 | 0 | 515 | 471 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.33 ms | on_target | 249.00 us | 615.00 us | 465.00 us | 1.67 ms | 851.00 us | 735.00 us | 535.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.50% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 112 | 1.08 ms | on_target | 250.00 us | 563.00 us | 262.00 us | 1.92 ms | 850.00 us | 787.00 us | 738.00 us | 5611 | 5 | 5 | 22176 | 3 | 70.93% | 68.32% | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 26 | 950.00 us | on_target | 248.00 us | 532.00 us | 169.00 us | 2.05 ms | 852.00 us | 818.00 us | 831.00 us | 4563 | 5 | 5 | 11035 | 4 | 86.67% | 72.78% | 1 | 0 | 19289 | 5125 | 13663 | 501 | 18460 | 14776 | 14776 | 0 | 0 | 612 | 562 |
| 39 | 938.00 us | on_target | 252.00 us | 522.00 us | 163.00 us | 2.06 ms | 848.00 us | 828.00 us | 837.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.19% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.06 ms | on_target | 244.00 us | 521.00 us | 292.00 us | 1.94 ms | 856.00 us | 829.00 us | 708.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.02% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.01 ms | on_target | 254.00 us | 508.00 us | 246.00 us | 1.99 ms | 846.00 us | 842.00 us | 754.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.79% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 957.00 us | on_target | 246.00 us | 503.00 us | 208.00 us | 2.04 ms | 854.00 us | 847.00 us | 792.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.44% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 35 | 1.03 ms | on_target | 259.00 us | 503.00 us | 265.00 us | 1.97 ms | 841.00 us | 847.00 us | 735.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.47% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 34 | 1.08 ms | on_target | 260.00 us | 498.00 us | 325.00 us | 1.92 ms | 840.00 us | 852.00 us | 675.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.69% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 30 | 1.02 ms | on_target | 245.00 us | 496.00 us | 275.00 us | 1.98 ms | 855.00 us | 854.00 us | 725.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.72% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 20 | 1.35 ms | on_target | 258.00 us | 495.00 us | 601.00 us | 1.65 ms | 842.00 us | 855.00 us | 399.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 64.89% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 29 | 922.00 us | on_target | 243.00 us | 495.00 us | 183.00 us | 2.08 ms | 857.00 us | 855.00 us | 817.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.14% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 40 | 962.00 us | on_target | 248.00 us | 489.00 us | 224.00 us | 2.04 ms | 852.00 us | 861.00 us | 776.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.30% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 27 | 1.15 ms | on_target | 249.00 us | 485.00 us | 410.00 us | 1.85 ms | 851.00 us | 865.00 us | 590.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.53% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.04 ms | on_target | 251.00 us | 483.00 us | 303.00 us | 1.96 ms | 849.00 us | 867.00 us | 697.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.21% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 32 | 850.00 us | on_target | 247.00 us | 477.00 us | 125.00 us | 2.15 ms | 853.00 us | 873.00 us | 875.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.80% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 954.00 us | on_target | 248.00 us | 476.00 us | 229.00 us | 2.05 ms | 852.00 us | 874.00 us | 771.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.33% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 33 | 933.00 us | on_target | 246.00 us | 475.00 us | 211.00 us | 2.07 ms | 854.00 us | 875.00 us | 789.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.35% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 60 | 997.00 us | on_target | 249.00 us | 471.00 us | 275.00 us | 2.00 ms | 851.00 us | 879.00 us | 725.00 us | 4761 | 6 | 6 | 15492 | 4 | 78.01% | 70.54% | 2 | 0 | 18562 | 5319 | 12719 | 524 | 17750 | 13844 | 13844 | 0 | 0 | 601 | 558 |
| 120 | 957.00 us | on_target | 250.00 us | 471.00 us | 235.00 us | 2.04 ms | 850.00 us | 879.00 us | 765.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.55% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.32 ms | on_target | 260.00 us | 387.00 us | 673.00 us | 1.68 ms | 840.00 us | 963.00 us | 327.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.16% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 20 | 1.35 ms | on_target | 258.00 us | 495.00 us | 601.00 us | 1.65 ms | 842.00 us | 855.00 us | 399.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 64.89% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 161 | 1.14 ms | on_target | 249.00 us | 406.00 us | 488.00 us | 1.86 ms | 851.00 us | 944.00 us | 512.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.54% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 1.09 ms | on_target | 251.00 us | 358.00 us | 478.00 us | 1.91 ms | 849.00 us | 992.00 us | 522.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.43% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 1.33 ms | on_target | 249.00 us | 615.00 us | 465.00 us | 1.67 ms | 851.00 us | 735.00 us | 535.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.50% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 1.17 ms | on_target | 257.00 us | 451.00 us | 458.00 us | 1.83 ms | 843.00 us | 899.00 us | 542.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 67.68% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 1.10 ms | on_target | 261.00 us | 382.00 us | 454.00 us | 1.90 ms | 839.00 us | 968.00 us | 546.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.65% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 1.11 ms | on_target | 250.00 us | 426.00 us | 434.00 us | 1.89 ms | 850.00 us | 924.00 us | 566.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 71.88% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 1.10 ms | on_target | 258.00 us | 423.00 us | 419.00 us | 1.90 ms | 842.00 us | 927.00 us | 581.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.89% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 49 | 1.12 ms | on_target | 250.00 us | 453.00 us | 418.00 us | 1.88 ms | 850.00 us | 897.00 us | 582.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.62% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 1.15 ms | on_target | 249.00 us | 485.00 us | 410.00 us | 1.85 ms | 851.00 us | 865.00 us | 590.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.53% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 1.01 ms | on_target | 257.00 us | 352.00 us | 400.00 us | 1.99 ms | 843.00 us | 998.00 us | 600.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.00% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 124 | 1.10 ms | on_target | 250.00 us | 468.00 us | 386.00 us | 1.90 ms | 850.00 us | 882.00 us | 614.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.65% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 153 | 1.06 ms | on_target | 255.00 us | 421.00 us | 383.00 us | 1.94 ms | 845.00 us | 929.00 us | 617.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 66.05% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 1.06 ms | on_target | 250.00 us | 429.00 us | 380.00 us | 1.94 ms | 850.00 us | 921.00 us | 620.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 80.78% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 169 | 1.10 ms | on_target | 252.00 us | 465.00 us | 378.00 us | 1.90 ms | 848.00 us | 885.00 us | 622.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.96% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 157 | 1.02 ms | on_target | 251.00 us | 394.00 us | 374.00 us | 1.98 ms | 849.00 us | 956.00 us | 626.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 55.88% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 163 | 1.01 ms | on_target | 256.00 us | 382.00 us | 372.00 us | 1.99 ms | 844.00 us | 968.00 us | 628.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 78.76% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 70 | 1.04 ms | on_target | 259.00 us | 419.00 us | 367.00 us | 1.96 ms | 841.00 us | 931.00 us | 633.00 us | 4667 | 10 | 10 | 25338 | 9 | 91.28% | 79.56% | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 130 | 1.00 ms | on_target | 256.00 us | 376.00 us | 366.00 us | 2.00 ms | 844.00 us | 974.00 us | 634.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.02% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.17 ms | on_target | 257.00 us | 451.00 us | 458.00 us | 1.83 ms | 843.00 us | 899.00 us | 542.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 67.68% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.32 ms | on_target | 260.00 us | 387.00 us | 673.00 us | 1.68 ms | 840.00 us | 963.00 us | 327.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.16% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.11 ms | on_target | 250.00 us | 426.00 us | 434.00 us | 1.89 ms | 850.00 us | 924.00 us | 566.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 71.88% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.10 ms | on_target | 250.00 us | 468.00 us | 386.00 us | 1.90 ms | 850.00 us | 882.00 us | 614.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.65% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 1.00 ms | on_target | 256.00 us | 376.00 us | 366.00 us | 2.00 ms | 844.00 us | 974.00 us | 634.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.02% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 989.00 us | on_target | 255.00 us | 398.00 us | 335.00 us | 2.01 ms | 845.00 us | 952.00 us | 665.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 54.92% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.06 ms | on_target | 250.00 us | 429.00 us | 380.00 us | 1.94 ms | 850.00 us | 921.00 us | 620.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 80.78% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.14 ms | on_target | 249.00 us | 406.00 us | 488.00 us | 1.86 ms | 851.00 us | 944.00 us | 512.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.54% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 925.00 us | on_target | 249.00 us | 355.00 us | 321.00 us | 2.08 ms | 851.00 us | 995.00 us | 679.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 60.74% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.09 ms | on_target | 251.00 us | 358.00 us | 478.00 us | 1.91 ms | 849.00 us | 992.00 us | 522.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.43% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.10 ms | on_target | 258.00 us | 423.00 us | 419.00 us | 1.90 ms | 842.00 us | 927.00 us | 581.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.89% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.10 ms | on_target | 261.00 us | 382.00 us | 454.00 us | 1.90 ms | 839.00 us | 968.00 us | 546.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.65% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.02 ms | on_target | 251.00 us | 394.00 us | 374.00 us | 1.98 ms | 849.00 us | 956.00 us | 626.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 55.88% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.35 ms | on_target | 258.00 us | 495.00 us | 601.00 us | 1.65 ms | 842.00 us | 855.00 us | 399.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 64.89% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.12 ms | on_target | 250.00 us | 453.00 us | 418.00 us | 1.88 ms | 850.00 us | 897.00 us | 582.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.62% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.33 ms | on_target | 249.00 us | 615.00 us | 465.00 us | 1.67 ms | 851.00 us | 735.00 us | 535.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.50% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 995.00 us | on_target | 262.00 us | 376.00 us | 356.00 us | 2.00 ms | 838.00 us | 974.00 us | 644.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 82.30% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 1.01 ms | on_target | 257.00 us | 352.00 us | 400.00 us | 1.99 ms | 843.00 us | 998.00 us | 600.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.00% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 908.00 us | on_target | 250.00 us | 358.00 us | 300.00 us | 2.09 ms | 850.00 us | 992.00 us | 700.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 49.66% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.10 ms | on_target | 252.00 us | 465.00 us | 378.00 us | 1.90 ms | 848.00 us | 885.00 us | 622.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.96% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.33 ms | on_target | 249.00 us | 615.00 us | 465.00 us | 1.67 ms | 851.00 us | 735.00 us | 535.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.50% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 938.00 us | on_target | 252.00 us | 522.00 us | 163.00 us | 2.06 ms | 848.00 us | 828.00 us | 837.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.19% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.06 ms | on_target | 244.00 us | 521.00 us | 292.00 us | 1.94 ms | 856.00 us | 829.00 us | 708.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.02% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 922.00 us | on_target | 243.00 us | 495.00 us | 183.00 us | 2.08 ms | 857.00 us | 855.00 us | 817.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.14% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.01 ms | on_target | 254.00 us | 508.00 us | 246.00 us | 1.99 ms | 846.00 us | 842.00 us | 754.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.79% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 957.00 us | on_target | 246.00 us | 503.00 us | 208.00 us | 2.04 ms | 854.00 us | 847.00 us | 792.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.44% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.10 ms | on_target | 252.00 us | 465.00 us | 378.00 us | 1.90 ms | 848.00 us | 885.00 us | 622.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.96% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.02 ms | on_target | 245.00 us | 496.00 us | 275.00 us | 1.98 ms | 855.00 us | 854.00 us | 725.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.72% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 962.00 us | on_target | 248.00 us | 489.00 us | 224.00 us | 2.04 ms | 852.00 us | 861.00 us | 776.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.30% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.10 ms | on_target | 250.00 us | 468.00 us | 386.00 us | 1.90 ms | 850.00 us | 882.00 us | 614.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.65% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.05 ms | on_target | 250.00 us | 464.00 us | 332.00 us | 1.95 ms | 850.00 us | 886.00 us | 668.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 63.25% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 850.00 us | on_target | 247.00 us | 477.00 us | 125.00 us | 2.15 ms | 853.00 us | 873.00 us | 875.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.80% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 954.00 us | on_target | 248.00 us | 476.00 us | 229.00 us | 2.05 ms | 852.00 us | 874.00 us | 771.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.33% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 954.00 us | on_target | 251.00 us | 456.00 us | 246.00 us | 2.05 ms | 849.00 us | 894.00 us | 754.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 54.06% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.15 ms | on_target | 249.00 us | 485.00 us | 410.00 us | 1.85 ms | 851.00 us | 865.00 us | 590.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.53% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.04 ms | on_target | 251.00 us | 483.00 us | 303.00 us | 1.96 ms | 849.00 us | 867.00 us | 697.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.21% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.03 ms | on_target | 256.00 us | 445.00 us | 327.00 us | 1.97 ms | 844.00 us | 905.00 us | 673.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 66.66% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 957.00 us | on_target | 250.00 us | 471.00 us | 235.00 us | 2.04 ms | 850.00 us | 879.00 us | 765.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.55% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 1.03 ms | on_target | 259.00 us | 503.00 us | 265.00 us | 1.97 ms | 841.00 us | 847.00 us | 735.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.47% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 933.00 us | on_target | 246.00 us | 475.00 us | 211.00 us | 2.07 ms | 854.00 us | 875.00 us | 789.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.35% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.33 ms | on_target | 249.00 us | 615.00 us | 465.00 us | 1.67 ms | 851.00 us | 735.00 us | 535.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.50% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 938.00 us | on_target | 252.00 us | 522.00 us | 163.00 us | 2.06 ms | 848.00 us | 828.00 us | 837.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.19% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.06 ms | on_target | 244.00 us | 521.00 us | 292.00 us | 1.94 ms | 856.00 us | 829.00 us | 708.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 76.02% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.01 ms | on_target | 254.00 us | 508.00 us | 246.00 us | 1.99 ms | 846.00 us | 842.00 us | 754.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.79% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 922.00 us | on_target | 243.00 us | 495.00 us | 183.00 us | 2.08 ms | 857.00 us | 855.00 us | 817.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 78.14% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 957.00 us | on_target | 246.00 us | 503.00 us | 208.00 us | 2.04 ms | 854.00 us | 847.00 us | 792.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.44% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.02 ms | on_target | 245.00 us | 496.00 us | 275.00 us | 1.98 ms | 855.00 us | 854.00 us | 725.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.72% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.15 ms | on_target | 249.00 us | 485.00 us | 410.00 us | 1.85 ms | 851.00 us | 865.00 us | 590.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.53% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 1.03 ms | on_target | 259.00 us | 503.00 us | 265.00 us | 1.97 ms | 841.00 us | 847.00 us | 735.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 75.47% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 850.00 us | on_target | 247.00 us | 477.00 us | 125.00 us | 2.15 ms | 853.00 us | 873.00 us | 875.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.80% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.04 ms | on_target | 251.00 us | 483.00 us | 303.00 us | 1.96 ms | 849.00 us | 867.00 us | 697.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.21% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.08 ms | on_target | 260.00 us | 498.00 us | 325.00 us | 1.92 ms | 840.00 us | 852.00 us | 675.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.69% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 933.00 us | on_target | 246.00 us | 475.00 us | 211.00 us | 2.07 ms | 854.00 us | 875.00 us | 789.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.35% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 962.00 us | on_target | 248.00 us | 489.00 us | 224.00 us | 2.04 ms | 852.00 us | 861.00 us | 776.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.30% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.10 ms | on_target | 250.00 us | 468.00 us | 386.00 us | 1.90 ms | 850.00 us | 882.00 us | 614.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.65% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.10 ms | on_target | 252.00 us | 465.00 us | 378.00 us | 1.90 ms | 848.00 us | 885.00 us | 622.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 53.96% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 954.00 us | on_target | 248.00 us | 476.00 us | 229.00 us | 2.05 ms | 852.00 us | 874.00 us | 771.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.33% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 911.00 us | on_target | 249.00 us | 465.00 us | 197.00 us | 2.09 ms | 851.00 us | 885.00 us | 803.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 70.55% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 957.00 us | on_target | 250.00 us | 471.00 us | 235.00 us | 2.04 ms | 850.00 us | 879.00 us | 765.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 82.55% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 962.00 us | on_target | 249.00 us | 451.00 us | 261.00 us | 2.04 ms | 851.00 us | 899.00 us | 739.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 61.68% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

