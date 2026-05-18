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
| estimated_total | 939.97 us | 926.83 us | 1.22 ms | 1.43 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 276.32 us | 264.50 us | 398.44 us | 629.52 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 402.55 us | 390.67 us | 513.74 us | 663.35 us |
| run_length_ccl_scan | 387.51 us | 377.50 us | 492.46 us | 631.05 us |
| run_length_ccl_finalize | 14.71 us | 14.13 us | 20.17 us | 31.63 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 14.71 us | 14.13 us | 20.17 us | 31.63 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 261.09 us | 252.34 us | 447.04 us | 698.86 us |
| roi_decode | 3.79 us | 3.42 us | 7.52 us | 10.65 us |
| roi_prefilter_candidate_decode_total | 265.00 us | 256.71 us | 449.95 us | 702.28 us |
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
| diagnostic max without single slowest frame | 1.36 ms |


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

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 0 | 1.43 ms | 629.00 us | 453.00 us | 345.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 3389 |
| ccl | 140 | 1.33 ms | 424.00 us | 663.00 us | 244.00 us | 18954 | 32.58% | 64.51% | 2.89% | 4 | 11681 | 4 | 11681 | 4672 | 5605 |
| roi | 3 | 1.35 ms | 274.00 us | 380.00 us | 698.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.43 ms | 453.00 us | 345.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 140 | 1.33 ms | 663.00 us | 244.00 us | 18954 | 6177 | 12229 | 548 | 32.58% | 64.51% | 2.89% | 4 | 11681 | 4 | 11681 | 4672 | 1 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.35 ms | 380.00 us | 698.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.35 ms | 274.00 us | 380.00 us | 698.00 us | 13 | 51782 | 13 | 51782 | 16368 | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 1.17 ms | 268.00 us | 395.00 us | 501.00 us | 10 | 39430 | 10 | 39430 | 19153 | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 1.11 ms | 270.00 us | 348.00 us | 493.00 us | 12 | 38466 | 12 | 38466 | 7176 | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 121 | 1.22 ms | 279.00 us | 458.00 us | 479.00 us | 12 | 62970 | 8 | 57681 | 38640 | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 20 | 1.13 ms | 258.00 us | 412.00 us | 458.00 us | 13 | 34001 | 13 | 34001 | 5751 | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 117 | 1.15 ms | 270.00 us | 422.00 us | 456.00 us | 9 | 46587 | 8 | 45267 | 29041 | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 13 | 1.08 ms | 274.00 us | 356.00 us | 447.00 us | 9 | 35425 | 9 | 35425 | 11934 | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 160 | 1.10 ms | 264.00 us | 404.00 us | 427.00 us | 9 | 36760 | 8 | 35434 | 19440 | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 150 | 1.02 ms | 273.00 us | 350.00 us | 400.00 us | 12 | 29676 | 12 | 29676 | 3905 | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 130 | 1.04 ms | 271.00 us | 377.00 us | 395.00 us | 9 | 43921 | 9 | 43921 | 26565 | 3 | 3807 | 15991 | 27.62% | 68.76% | 3.61% |
| 157 | 1.03 ms | 263.00 us | 379.00 us | 390.00 us | 12 | 34474 | 12 | 34474 | 11520 | 5 | 4482 | 16723 | 29.73% | 67.46% | 2.79% |
| 163 | 1.02 ms | 262.00 us | 380.00 us | 382.00 us | 10 | 28709 | 10 | 28709 | 7242 | 1 | 4382 | 16354 | 30.24% | 66.46% | 3.28% |
| 77 | 961.00 us | 264.00 us | 331.00 us | 364.00 us | 12 | 27260 | 12 | 27260 | 3360 | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 698.00 us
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
- roi_time: 698.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 168.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.06% | 31.60% |
| 2 | 137.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 19.62% | 25.59% |
| 3 | 50.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 7.16% | 5.47% |
| 4 | 46.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.59% | 7.12% |
| 5 | 35.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.01% | 5.21% |
| 6 | 26.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.72% | 4.01% |
| 7 | 25.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.58% | 4.05% |
| 8 | 24.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.43% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 28.76 ms | 81.99% | 367 | 6.32 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 35.08 ms | 25.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 4.07 ms | 64.01% | 72 | 2.29 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 6.35 ms | 47.00 us | 8 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 928.00 us | 71.00% | 2 | 379.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.31 ms | 163.00 us | 6 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 196.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.58% | 0.58% |
| 2 | 168.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.49% | 1.07% |
| 3 | 167.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.49% | 1.57% |
| 4 | 166.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 2.06% |
| 5 | 145.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.49% |
| 6 | 139.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.41% | 2.90% |
| 7 | 137.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 3.31% |
| 8 | 122.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.36% | 3.67% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.35 ms | 698.00 us | 578.00 us | 82.80% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 1.32 ms | 475.00 us | 386.00 us | 81.26% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 1.11 ms | 493.00 us | 361.00 us | 73.22% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 1.19 ms | 447.00 us | 361.00 us | 80.76% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 47 | 1.20 ms | 448.00 us | 344.00 us | 76.78% | 18214 | 88.32% | 6 | 8 | 20622 | 2 |
| 6 | 121 | 1.22 ms | 479.00 us | 330.00 us | 68.89% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 7 | 27 | 1.15 ms | 418.00 us | 330.00 us | 78.94% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 8 | 20 | 1.13 ms | 458.00 us | 329.00 us | 71.83% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 9 | 117 | 1.15 ms | 456.00 us | 329.00 us | 72.14% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 10 | 116 | 1.10 ms | 394.00 us | 316.00 us | 80.20% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 163 | 1.02 ms | 382.00 us | 300.00 us | 78.53% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 9 | 1.02 ms | 364.00 us | 299.00 us | 82.14% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 578.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 386.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 361.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 361.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 47 | 344.00 us | 6 | 18214 | 4 | 2 | 0 | small |
| 6 | 121 | 330.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 7 | 27 | 330.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 8 | 20 | 329.00 us | 10 | 26715 | 9 | 1 | 0 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 4.02 ms | 89.00 us | 34.00 us | 199.00 us |
| 4-7 | 125 | 672 | 1751330 | 21.53 ms | 172.00 us | 32.00 us | 344.00 us |
| 8-11 | 29 | 259 | 639834 | 7.88 ms | 271.00 us | 30.00 us | 578.00 us |
| 12+ | 1 | 12 | 26041 | 330.00 us | 330.00 us | 27.00 us | 330.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 14.55 us | 13.00 us | 26.00 us | 89.00 us | 15.39 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 14.44 us | 13.00 us | 26.00 us | 89.00 us | 15.27 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.68 us | 12.00 us | 24.00 us | 95.00 us | 14.47 ms |
| quad_filter | 1.76 us | 2.00 us | 3.00 us | 10.00 us | 1.86 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2965 |


## Count Equality Against Baseline CSV

- baseline: `metrics/current/component_prefilter_ccl_direct_index_overlap_x86_1280x800_200f.csv`
- baseline_frames: 200
- compared_frames: 200
- mismatches: 0

Counts match for compared frames.


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.43 ms | on_target | 629.00 us | 453.00 us | 345.00 us | 1.57 ms | 471.00 us | 897.00 us | 655.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 138 | 1.36 ms | on_target | 425.00 us | 616.00 us | 322.00 us | 1.64 ms | 675.00 us | 734.00 us | 678.00 us | 5040 | 5 | 5 | 16328 | 2 | 1 | 18109 | 5517 | 12121 | 471 | 17305 | 13124 | 13124 | 0 | 0 | 532 | 477 |
| 3 | 1.35 ms | on_target | 274.00 us | 380.00 us | 698.00 us | 1.65 ms | 826.00 us | 970.00 us | 302.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 140 | 1.33 ms | on_target | 424.00 us | 663.00 us | 244.00 us | 1.67 ms | 676.00 us | 687.00 us | 756.00 us | 5605 | 4 | 4 | 11681 | 1 | 1 | 18954 | 6177 | 12229 | 548 | 18182 | 13405 | 13405 | 0 | 0 | 628 | 572 |
| 142 | 1.33 ms | on_target | 441.00 us | 567.00 us | 322.00 us | 1.67 ms | 659.00 us | 783.00 us | 678.00 us | 4494 | 6 | 6 | 17464 | 2 | 2 | 16394 | 4959 | 10954 | 481 | 15594 | 11970 | 11970 | 0 | 0 | 535 | 465 |
| 38 | 1.32 ms | on_target | 262.00 us | 587.00 us | 475.00 us | 1.68 ms | 838.00 us | 763.00 us | 525.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 139 | 1.30 ms | on_target | 445.00 us | 641.00 us | 213.00 us | 1.70 ms | 655.00 us | 709.00 us | 787.00 us | 5458 | 5 | 5 | 13406 | 3 | 1 | 18738 | 5967 | 12264 | 507 | 17936 | 13340 | 13340 | 0 | 0 | 569 | 509 |
| 48 | 1.28 ms | on_target | 450.00 us | 549.00 us | 276.00 us | 1.72 ms | 650.00 us | 801.00 us | 724.00 us | 5097 | 8 | 8 | 18476 | 2 | 1 | 20139 | 5620 | 14033 | 486 | 19331 | 15093 | 15093 | 0 | 0 | 574 | 523 |
| 141 | 1.25 ms | on_target | 453.00 us | 629.00 us | 170.00 us | 1.75 ms | 647.00 us | 721.00 us | 830.00 us | 4923 | 3 | 3 | 10019 | 2 | 2 | 17183 | 5419 | 11274 | 490 | 16391 | 12326 | 12326 | 0 | 0 | 562 | 496 |
| 137 | 1.22 ms | on_target | 398.00 us | 517.00 us | 308.00 us | 1.78 ms | 702.00 us | 833.00 us | 692.00 us | 3830 | 6 | 6 | 18881 | 2 | 2 | 15809 | 4286 | 11057 | 466 | 14996 | 12042 | 12042 | 0 | 0 | 519 | 456 |
| 121 | 1.22 ms | on_target | 279.00 us | 458.00 us | 479.00 us | 1.78 ms | 821.00 us | 892.00 us | 521.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 47 | 1.20 ms | on_target | 270.00 us | 483.00 us | 448.00 us | 1.80 ms | 830.00 us | 867.00 us | 552.00 us | 4780 | 8 | 8 | 20622 | 2 | 1 | 19770 | 5274 | 14038 | 458 | 18978 | 15042 | 15042 | 0 | 0 | 546 | 494 |
| 10 | 1.20 ms | on_target | 386.00 us | 444.00 us | 368.00 us | 1.80 ms | 714.00 us | 906.00 us | 632.00 us | 3236 | 9 | 9 | 24033 | 2 | 0 | 17833 | 3834 | 13444 | 555 | 17012 | 14665 | 14665 | 0 | 0 | 666 | 598 |
| 49 | 1.19 ms | on_target | 273.00 us | 466.00 us | 447.00 us | 1.81 ms | 827.00 us | 884.00 us | 553.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 135 | 1.17 ms | on_target | 403.00 us | 453.00 us | 316.00 us | 1.83 ms | 697.00 us | 897.00 us | 684.00 us | 2737 | 7 | 7 | 17825 | 2 | 2 | 13723 | 3263 | 9954 | 506 | 12925 | 11056 | 11056 | 0 | 0 | 596 | 526 |
| 161 | 1.17 ms | on_target | 268.00 us | 395.00 us | 501.00 us | 1.83 ms | 832.00 us | 955.00 us | 499.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 136 | 1.16 ms | on_target | 418.00 us | 442.00 us | 299.00 us | 1.84 ms | 682.00 us | 908.00 us | 701.00 us | 2593 | 6 | 6 | 15262 | 3 | 2 | 13254 | 3042 | 9760 | 452 | 12443 | 10722 | 10722 | 0 | 0 | 510 | 449 |
| 124 | 1.16 ms | on_target | 272.00 us | 477.00 us | 406.00 us | 1.84 ms | 828.00 us | 873.00 us | 594.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 27 | 1.15 ms | on_target | 259.00 us | 477.00 us | 418.00 us | 1.85 ms | 841.00 us | 873.00 us | 582.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 117 | 1.15 ms | on_target | 270.00 us | 422.00 us | 456.00 us | 1.85 ms | 830.00 us | 928.00 us | 544.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.43 ms | on_target | 629.00 us | 453.00 us | 345.00 us | 1.57 ms | 471.00 us | 897.00 us | 655.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 141 | 1.25 ms | on_target | 453.00 us | 629.00 us | 170.00 us | 1.75 ms | 647.00 us | 721.00 us | 830.00 us | 4923 | 3 | 3 | 10019 | 2 | 2 | 17183 | 5419 | 11274 | 490 | 16391 | 12326 | 12326 | 0 | 0 | 562 | 496 |
| 48 | 1.28 ms | on_target | 450.00 us | 549.00 us | 276.00 us | 1.72 ms | 650.00 us | 801.00 us | 724.00 us | 5097 | 8 | 8 | 18476 | 2 | 1 | 20139 | 5620 | 14033 | 486 | 19331 | 15093 | 15093 | 0 | 0 | 574 | 523 |
| 139 | 1.30 ms | on_target | 445.00 us | 641.00 us | 213.00 us | 1.70 ms | 655.00 us | 709.00 us | 787.00 us | 5458 | 5 | 5 | 13406 | 3 | 1 | 18738 | 5967 | 12264 | 507 | 17936 | 13340 | 13340 | 0 | 0 | 569 | 509 |
| 142 | 1.33 ms | on_target | 441.00 us | 567.00 us | 322.00 us | 1.67 ms | 659.00 us | 783.00 us | 678.00 us | 4494 | 6 | 6 | 17464 | 2 | 2 | 16394 | 4959 | 10954 | 481 | 15594 | 11970 | 11970 | 0 | 0 | 535 | 465 |
| 138 | 1.36 ms | on_target | 425.00 us | 616.00 us | 322.00 us | 1.64 ms | 675.00 us | 734.00 us | 678.00 us | 5040 | 5 | 5 | 16328 | 2 | 1 | 18109 | 5517 | 12121 | 471 | 17305 | 13124 | 13124 | 0 | 0 | 532 | 477 |
| 140 | 1.33 ms | on_target | 424.00 us | 663.00 us | 244.00 us | 1.67 ms | 676.00 us | 687.00 us | 756.00 us | 5605 | 4 | 4 | 11681 | 1 | 1 | 18954 | 6177 | 12229 | 548 | 18182 | 13405 | 13405 | 0 | 0 | 628 | 572 |
| 136 | 1.16 ms | on_target | 418.00 us | 442.00 us | 299.00 us | 1.84 ms | 682.00 us | 908.00 us | 701.00 us | 2593 | 6 | 6 | 15262 | 3 | 2 | 13254 | 3042 | 9760 | 452 | 12443 | 10722 | 10722 | 0 | 0 | 510 | 449 |
| 135 | 1.17 ms | on_target | 403.00 us | 453.00 us | 316.00 us | 1.83 ms | 697.00 us | 897.00 us | 684.00 us | 2737 | 7 | 7 | 17825 | 2 | 2 | 13723 | 3263 | 9954 | 506 | 12925 | 11056 | 11056 | 0 | 0 | 596 | 526 |
| 137 | 1.22 ms | on_target | 398.00 us | 517.00 us | 308.00 us | 1.78 ms | 702.00 us | 833.00 us | 692.00 us | 3830 | 6 | 6 | 18881 | 2 | 2 | 15809 | 4286 | 11057 | 466 | 14996 | 12042 | 12042 | 0 | 0 | 519 | 456 |
| 10 | 1.20 ms | on_target | 386.00 us | 444.00 us | 368.00 us | 1.80 ms | 714.00 us | 906.00 us | 632.00 us | 3236 | 9 | 9 | 24033 | 2 | 0 | 17833 | 3834 | 13444 | 555 | 17012 | 14665 | 14665 | 0 | 0 | 666 | 598 |
| 67 | 920.00 us | on_target | 335.00 us | 439.00 us | 144.00 us | 2.08 ms | 765.00 us | 911.00 us | 856.00 us | 5309 | 6 | 6 | 11115 | 3 | 1 | 18534 | 5748 | 12352 | 434 | 17720 | 13267 | 13267 | 0 | 0 | 481 | 439 |
| 95 | 1.04 ms | on_target | 326.00 us | 417.00 us | 297.00 us | 1.96 ms | 774.00 us | 933.00 us | 703.00 us | 4777 | 9 | 9 | 20419 | 3 | 2 | 16662 | 5227 | 11007 | 428 | 15841 | 11924 | 11924 | 0 | 0 | 489 | 450 |
| 96 | 816.00 us | on_target | 308.00 us | 352.00 us | 155.00 us | 2.18 ms | 792.00 us | 998.00 us | 845.00 us | 3979 | 6 | 6 | 13733 | 2 | 2 | 15176 | 4444 | 10295 | 437 | 14361 | 11246 | 11246 | 0 | 0 | 514 | 465 |
| 121 | 1.22 ms | on_target | 279.00 us | 458.00 us | 479.00 us | 1.78 ms | 821.00 us | 892.00 us | 521.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 133 | 811.00 us | on_target | 278.00 us | 327.00 us | 205.00 us | 2.19 ms | 822.00 us | 1.02 ms | 795.00 us | 2872 | 6 | 6 | 16734 | 2 | 2 | 13652 | 3371 | 9788 | 493 | 12862 | 10845 | 10845 | 0 | 0 | 564 | 499 |
| 5 | 965.00 us | on_target | 277.00 us | 382.00 us | 305.00 us | 2.04 ms | 823.00 us | 968.00 us | 695.00 us | 2901 | 9 | 9 | 23413 | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 45 | 1.08 ms | on_target | 277.00 us | 443.00 us | 362.00 us | 1.92 ms | 823.00 us | 907.00 us | 638.00 us | 4728 | 11 | 11 | 24303 | 3 | 1 | 19890 | 5250 | 14131 | 509 | 19074 | 15215 | 15215 | 0 | 0 | 575 | 522 |
| 50 | 959.00 us | on_target | 277.00 us | 473.00 us | 208.00 us | 2.04 ms | 823.00 us | 877.00 us | 792.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 56 | 1.02 ms | on_target | 276.00 us | 438.00 us | 305.00 us | 1.98 ms | 824.00 us | 912.00 us | 695.00 us | 5157 | 10 | 10 | 20519 | 1 | 0 | 19243 | 5694 | 13058 | 491 | 18412 | 14135 | 14135 | 0 | 0 | 586 | 537 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 140 | 1.33 ms | on_target | 424.00 us | 663.00 us | 244.00 us | 1.67 ms | 676.00 us | 687.00 us | 756.00 us | 5605 | 4 | 4 | 11681 | 1 | 1 | 18954 | 6177 | 12229 | 548 | 18182 | 13405 | 13405 | 0 | 0 | 628 | 572 |
| 139 | 1.30 ms | on_target | 445.00 us | 641.00 us | 213.00 us | 1.70 ms | 655.00 us | 709.00 us | 787.00 us | 5458 | 5 | 5 | 13406 | 3 | 1 | 18738 | 5967 | 12264 | 507 | 17936 | 13340 | 13340 | 0 | 0 | 569 | 509 |
| 141 | 1.25 ms | on_target | 453.00 us | 629.00 us | 170.00 us | 1.75 ms | 647.00 us | 721.00 us | 830.00 us | 4923 | 3 | 3 | 10019 | 2 | 2 | 17183 | 5419 | 11274 | 490 | 16391 | 12326 | 12326 | 0 | 0 | 562 | 496 |
| 138 | 1.36 ms | on_target | 425.00 us | 616.00 us | 322.00 us | 1.64 ms | 675.00 us | 734.00 us | 678.00 us | 5040 | 5 | 5 | 16328 | 2 | 1 | 18109 | 5517 | 12121 | 471 | 17305 | 13124 | 13124 | 0 | 0 | 532 | 477 |
| 38 | 1.32 ms | on_target | 262.00 us | 587.00 us | 475.00 us | 1.68 ms | 838.00 us | 763.00 us | 525.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 142 | 1.33 ms | on_target | 441.00 us | 567.00 us | 322.00 us | 1.67 ms | 659.00 us | 783.00 us | 678.00 us | 4494 | 6 | 6 | 17464 | 2 | 2 | 16394 | 4959 | 10954 | 481 | 15594 | 11970 | 11970 | 0 | 0 | 535 | 465 |
| 48 | 1.28 ms | on_target | 450.00 us | 549.00 us | 276.00 us | 1.72 ms | 650.00 us | 801.00 us | 724.00 us | 5097 | 8 | 8 | 18476 | 2 | 1 | 20139 | 5620 | 14033 | 486 | 19331 | 15093 | 15093 | 0 | 0 | 574 | 523 |
| 28 | 1.09 ms | on_target | 260.00 us | 521.00 us | 312.00 us | 1.91 ms | 840.00 us | 829.00 us | 688.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 137 | 1.22 ms | on_target | 398.00 us | 517.00 us | 308.00 us | 1.78 ms | 702.00 us | 833.00 us | 692.00 us | 3830 | 6 | 6 | 18881 | 2 | 2 | 15809 | 4286 | 11057 | 466 | 14996 | 12042 | 12042 | 0 | 0 | 519 | 456 |
| 39 | 942.00 us | on_target | 264.00 us | 513.00 us | 164.00 us | 2.06 ms | 836.00 us | 837.00 us | 836.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 37 | 1.02 ms | on_target | 265.00 us | 499.00 us | 252.00 us | 1.98 ms | 835.00 us | 851.00 us | 748.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 94 | 1.05 ms | on_target | 259.00 us | 496.00 us | 299.00 us | 1.95 ms | 841.00 us | 854.00 us | 701.00 us | 5112 | 7 | 7 | 17698 | 2 | 2 | 17680 | 5571 | 11674 | 435 | 16868 | 12616 | 12616 | 0 | 0 | 507 | 459 |
| 31 | 965.00 us | on_target | 263.00 us | 489.00 us | 212.00 us | 2.04 ms | 837.00 us | 861.00 us | 788.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 942.00 us | on_target | 259.00 us | 486.00 us | 195.00 us | 2.06 ms | 841.00 us | 864.00 us | 805.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 47 | 1.20 ms | on_target | 270.00 us | 483.00 us | 448.00 us | 1.80 ms | 830.00 us | 867.00 us | 552.00 us | 4780 | 8 | 8 | 20622 | 2 | 1 | 19770 | 5274 | 14038 | 458 | 18978 | 15042 | 15042 | 0 | 0 | 546 | 494 |
| 30 | 1.02 ms | on_target | 261.00 us | 482.00 us | 280.00 us | 1.98 ms | 839.00 us | 868.00 us | 720.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 123 | 992.00 us | on_target | 271.00 us | 478.00 us | 243.00 us | 2.01 ms | 829.00 us | 872.00 us | 757.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 27 | 1.15 ms | on_target | 259.00 us | 477.00 us | 418.00 us | 1.85 ms | 841.00 us | 873.00 us | 582.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 40 | 980.00 us | on_target | 260.00 us | 477.00 us | 242.00 us | 2.02 ms | 840.00 us | 873.00 us | 758.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.16 ms | on_target | 272.00 us | 477.00 us | 406.00 us | 1.84 ms | 828.00 us | 873.00 us | 594.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.35 ms | on_target | 274.00 us | 380.00 us | 698.00 us | 1.65 ms | 826.00 us | 970.00 us | 302.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 1.17 ms | on_target | 268.00 us | 395.00 us | 501.00 us | 1.83 ms | 832.00 us | 955.00 us | 499.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 1.11 ms | on_target | 270.00 us | 348.00 us | 493.00 us | 1.89 ms | 830.00 us | 1.00 ms | 507.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 121 | 1.22 ms | on_target | 279.00 us | 458.00 us | 479.00 us | 1.78 ms | 821.00 us | 892.00 us | 521.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 38 | 1.32 ms | on_target | 262.00 us | 587.00 us | 475.00 us | 1.68 ms | 838.00 us | 763.00 us | 525.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 1.13 ms | on_target | 258.00 us | 412.00 us | 458.00 us | 1.87 ms | 842.00 us | 938.00 us | 542.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 117 | 1.15 ms | on_target | 270.00 us | 422.00 us | 456.00 us | 1.85 ms | 830.00 us | 928.00 us | 544.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 47 | 1.20 ms | on_target | 270.00 us | 483.00 us | 448.00 us | 1.80 ms | 830.00 us | 867.00 us | 552.00 us | 4780 | 8 | 8 | 20622 | 2 | 1 | 19770 | 5274 | 14038 | 458 | 18978 | 15042 | 15042 | 0 | 0 | 546 | 494 |
| 13 | 1.08 ms | on_target | 274.00 us | 356.00 us | 447.00 us | 1.92 ms | 826.00 us | 994.00 us | 553.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 49 | 1.19 ms | on_target | 273.00 us | 466.00 us | 447.00 us | 1.81 ms | 827.00 us | 884.00 us | 553.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 1.10 ms | on_target | 264.00 us | 404.00 us | 427.00 us | 1.90 ms | 836.00 us | 946.00 us | 573.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 1.15 ms | on_target | 259.00 us | 477.00 us | 418.00 us | 1.85 ms | 841.00 us | 873.00 us | 582.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 124 | 1.16 ms | on_target | 272.00 us | 477.00 us | 406.00 us | 1.84 ms | 828.00 us | 873.00 us | 594.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 150 | 1.02 ms | on_target | 273.00 us | 350.00 us | 400.00 us | 1.98 ms | 827.00 us | 1.00 ms | 600.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 130 | 1.04 ms | on_target | 271.00 us | 377.00 us | 395.00 us | 1.96 ms | 829.00 us | 973.00 us | 605.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 116 | 1.10 ms | on_target | 276.00 us | 427.00 us | 394.00 us | 1.90 ms | 824.00 us | 923.00 us | 606.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 1.08 ms | on_target | 261.00 us | 424.00 us | 390.00 us | 1.92 ms | 839.00 us | 926.00 us | 610.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 157 | 1.03 ms | on_target | 263.00 us | 379.00 us | 390.00 us | 1.97 ms | 837.00 us | 971.00 us | 610.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 169 | 1.11 ms | on_target | 263.00 us | 463.00 us | 388.00 us | 1.89 ms | 837.00 us | 887.00 us | 612.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 163 | 1.02 ms | on_target | 262.00 us | 380.00 us | 382.00 us | 1.98 ms | 838.00 us | 970.00 us | 618.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.22 ms | on_target | 279.00 us | 458.00 us | 479.00 us | 1.78 ms | 821.00 us | 892.00 us | 521.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.35 ms | on_target | 274.00 us | 380.00 us | 698.00 us | 1.65 ms | 826.00 us | 970.00 us | 302.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.15 ms | on_target | 270.00 us | 422.00 us | 456.00 us | 1.85 ms | 830.00 us | 928.00 us | 544.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.16 ms | on_target | 272.00 us | 477.00 us | 406.00 us | 1.84 ms | 828.00 us | 873.00 us | 594.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 1.04 ms | on_target | 271.00 us | 377.00 us | 395.00 us | 1.96 ms | 829.00 us | 973.00 us | 605.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 1.04 ms | on_target | 276.00 us | 403.00 us | 357.00 us | 1.96 ms | 824.00 us | 947.00 us | 643.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.10 ms | on_target | 276.00 us | 427.00 us | 394.00 us | 1.90 ms | 824.00 us | 923.00 us | 606.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.17 ms | on_target | 268.00 us | 395.00 us | 501.00 us | 1.83 ms | 832.00 us | 955.00 us | 499.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 969.00 us | on_target | 272.00 us | 363.00 us | 334.00 us | 2.03 ms | 828.00 us | 987.00 us | 666.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.11 ms | on_target | 270.00 us | 348.00 us | 493.00 us | 1.89 ms | 830.00 us | 1.00 ms | 507.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.10 ms | on_target | 264.00 us | 404.00 us | 427.00 us | 1.90 ms | 836.00 us | 946.00 us | 573.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.08 ms | on_target | 274.00 us | 356.00 us | 447.00 us | 1.92 ms | 826.00 us | 994.00 us | 553.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.03 ms | on_target | 263.00 us | 379.00 us | 390.00 us | 1.97 ms | 837.00 us | 971.00 us | 610.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.13 ms | on_target | 258.00 us | 412.00 us | 458.00 us | 1.87 ms | 842.00 us | 938.00 us | 542.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.19 ms | on_target | 273.00 us | 466.00 us | 447.00 us | 1.81 ms | 827.00 us | 884.00 us | 553.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.32 ms | on_target | 262.00 us | 587.00 us | 475.00 us | 1.68 ms | 838.00 us | 763.00 us | 525.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 1.01 ms | on_target | 274.00 us | 368.00 us | 363.00 us | 1.99 ms | 826.00 us | 982.00 us | 637.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 1.02 ms | on_target | 273.00 us | 350.00 us | 400.00 us | 1.98 ms | 827.00 us | 1.00 ms | 600.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 920.00 us | on_target | 262.00 us | 357.00 us | 300.00 us | 2.08 ms | 838.00 us | 993.00 us | 700.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.11 ms | on_target | 263.00 us | 463.00 us | 388.00 us | 1.89 ms | 837.00 us | 887.00 us | 612.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 262.00 us | 587.00 us | 475.00 us | 1.68 ms | 838.00 us | 763.00 us | 525.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 942.00 us | on_target | 264.00 us | 513.00 us | 164.00 us | 2.06 ms | 836.00 us | 837.00 us | 836.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.09 ms | on_target | 260.00 us | 521.00 us | 312.00 us | 1.91 ms | 840.00 us | 829.00 us | 688.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 942.00 us | on_target | 259.00 us | 486.00 us | 195.00 us | 2.06 ms | 841.00 us | 864.00 us | 805.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.02 ms | on_target | 265.00 us | 499.00 us | 252.00 us | 1.98 ms | 835.00 us | 851.00 us | 748.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 965.00 us | on_target | 263.00 us | 489.00 us | 212.00 us | 2.04 ms | 837.00 us | 861.00 us | 788.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.11 ms | on_target | 263.00 us | 463.00 us | 388.00 us | 1.89 ms | 837.00 us | 887.00 us | 612.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.02 ms | on_target | 261.00 us | 482.00 us | 280.00 us | 1.98 ms | 839.00 us | 868.00 us | 720.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 980.00 us | on_target | 260.00 us | 477.00 us | 242.00 us | 2.02 ms | 840.00 us | 873.00 us | 758.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.16 ms | on_target | 272.00 us | 477.00 us | 406.00 us | 1.84 ms | 828.00 us | 873.00 us | 594.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.06 ms | on_target | 262.00 us | 456.00 us | 338.00 us | 1.94 ms | 838.00 us | 894.00 us | 662.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 858.00 us | on_target | 259.00 us | 470.00 us | 128.00 us | 2.14 ms | 841.00 us | 880.00 us | 872.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 992.00 us | on_target | 271.00 us | 478.00 us | 243.00 us | 2.01 ms | 829.00 us | 872.00 us | 757.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 959.00 us | on_target | 262.00 us | 445.00 us | 251.00 us | 2.04 ms | 838.00 us | 905.00 us | 749.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.15 ms | on_target | 259.00 us | 477.00 us | 418.00 us | 1.85 ms | 841.00 us | 873.00 us | 582.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.03 ms | on_target | 259.00 us | 469.00 us | 305.00 us | 1.97 ms | 841.00 us | 881.00 us | 695.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.04 ms | on_target | 266.00 us | 433.00 us | 337.00 us | 1.96 ms | 834.00 us | 917.00 us | 663.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 996.00 us | on_target | 272.00 us | 473.00 us | 250.00 us | 2.00 ms | 828.00 us | 877.00 us | 750.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 987.00 us | on_target | 261.00 us | 467.00 us | 258.00 us | 2.01 ms | 839.00 us | 883.00 us | 742.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 942.00 us | on_target | 260.00 us | 465.00 us | 216.00 us | 2.06 ms | 840.00 us | 885.00 us | 784.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 262.00 us | 587.00 us | 475.00 us | 1.68 ms | 838.00 us | 763.00 us | 525.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 942.00 us | on_target | 264.00 us | 513.00 us | 164.00 us | 2.06 ms | 836.00 us | 837.00 us | 836.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.09 ms | on_target | 260.00 us | 521.00 us | 312.00 us | 1.91 ms | 840.00 us | 829.00 us | 688.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.02 ms | on_target | 265.00 us | 499.00 us | 252.00 us | 1.98 ms | 835.00 us | 851.00 us | 748.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 942.00 us | on_target | 259.00 us | 486.00 us | 195.00 us | 2.06 ms | 841.00 us | 864.00 us | 805.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 965.00 us | on_target | 263.00 us | 489.00 us | 212.00 us | 2.04 ms | 837.00 us | 861.00 us | 788.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.02 ms | on_target | 261.00 us | 482.00 us | 280.00 us | 1.98 ms | 839.00 us | 868.00 us | 720.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.15 ms | on_target | 259.00 us | 477.00 us | 418.00 us | 1.85 ms | 841.00 us | 873.00 us | 582.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 987.00 us | on_target | 261.00 us | 467.00 us | 258.00 us | 2.01 ms | 839.00 us | 883.00 us | 742.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 858.00 us | on_target | 259.00 us | 470.00 us | 128.00 us | 2.14 ms | 841.00 us | 880.00 us | 872.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.03 ms | on_target | 259.00 us | 469.00 us | 305.00 us | 1.97 ms | 841.00 us | 881.00 us | 695.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.04 ms | on_target | 259.00 us | 464.00 us | 317.00 us | 1.96 ms | 841.00 us | 886.00 us | 683.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 942.00 us | on_target | 260.00 us | 465.00 us | 216.00 us | 2.06 ms | 840.00 us | 885.00 us | 784.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 980.00 us | on_target | 260.00 us | 477.00 us | 242.00 us | 2.02 ms | 840.00 us | 873.00 us | 758.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.16 ms | on_target | 272.00 us | 477.00 us | 406.00 us | 1.84 ms | 828.00 us | 873.00 us | 594.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.11 ms | on_target | 263.00 us | 463.00 us | 388.00 us | 1.89 ms | 837.00 us | 887.00 us | 612.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 992.00 us | on_target | 271.00 us | 478.00 us | 243.00 us | 2.01 ms | 829.00 us | 872.00 us | 757.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 959.00 us | on_target | 277.00 us | 473.00 us | 208.00 us | 2.04 ms | 823.00 us | 877.00 us | 792.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 996.00 us | on_target | 272.00 us | 473.00 us | 250.00 us | 2.00 ms | 828.00 us | 877.00 us | 750.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 940.00 us | on_target | 260.00 us | 435.00 us | 245.00 us | 2.06 ms | 840.00 us | 915.00 us | 755.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

