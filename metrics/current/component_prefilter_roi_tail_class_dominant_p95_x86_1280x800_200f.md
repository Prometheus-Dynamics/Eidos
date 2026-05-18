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
| estimated_total | 895.16 us | 894.81 us | 1.11 ms | 1.46 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 252.76 us | 248.69 us | 261.39 us | 674.65 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 395.07 us | 390.20 us | 480.08 us | 610.95 us |
| run_length_ccl_scan | 380.21 us | 374.60 us | 460.76 us | 586.46 us |
| run_length_ccl_finalize | 14.52 us | 14.03 us | 19.64 us | 29.64 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 14.52 us | 14.03 us | 19.64 us | 29.64 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 247.32 us | 239.99 us | 410.46 us | 735.11 us |
| roi_decode | 3.63 us | 3.34 us | 7.03 us | 10.38 us |
| roi_prefilter_candidate_decode_total | 251.07 us | 243.16 us | 414.37 us | 739.54 us |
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
| real max | 1.46 ms |
| diagnostic max without single slowest frame | 1.38 ms |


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
| total | 0 | 1.46 ms | 674.00 us | 451.00 us | 335.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 67.16% | 3389 |
| ccl | 38 | 1.34 ms | 251.00 us | 610.00 us | 482.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 80.08% | 7905 |
| roi | 3 | 1.38 ms | 261.00 us | 382.00 us | 735.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 82.99% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.46 ms | 451.00 us | 335.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.34 ms | 610.00 us | 482.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.38 ms | 382.00 us | 735.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.38 ms | 261.00 us | 382.00 us | 735.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 82.99% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 1.14 ms | 249.00 us | 396.00 us | 494.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 38.46% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 1.11 ms | 257.00 us | 361.00 us | 492.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 73.37% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 121 | 1.19 ms | 257.00 us | 464.00 us | 465.00 us | 12 | 62970 | 8 | 57681 | 7210 | 38640 | 6 | 88.21% | 68.38% | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 20 | 1.11 ms | 245.00 us | 419.00 us | 447.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 71.58% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 117 | 1.13 ms | 262.00 us | 429.00 us | 435.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 72.41% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 13 | 1.03 ms | 248.00 us | 355.00 us | 425.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 63.76% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 160 | 1.06 ms | 248.00 us | 407.00 us | 410.00 us | 9 | 36760 | 8 | 35434 | 4429 | 19440 | 3 | 14.62% | 18.04% | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 150 | 989.00 us | 249.00 us | 343.00 us | 397.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 73.80% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 130 | 986.00 us | 250.00 us | 367.00 us | 369.00 us | 9 | 43921 | 9 | 43921 | 4880 | 26565 | 6 | 81.18% | 62.05% | 3 | 3807 | 15991 | 27.62% | 68.76% | 3.61% |
| 77 | 949.00 us | 248.00 us | 336.00 us | 364.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 75.27% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 735.00 us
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
- roi_time: 735.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 185.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 25.17% | 31.60% |
| 2 | 132.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 17.95% | 25.59% |
| 3 | 55.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.48% | 7.12% |
| 4 | 46.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 6.25% | 5.47% |
| 5 | 43.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.85% | 5.21% |
| 6 | 34.00 us | 1974 | 415 | 21.02% | 92 | 372 | 2 | 40 | 0 | 4.62% | 3.81% |
| 7 | 26.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.53% | 4.01% |
| 8 | 24.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.26% | 4.05% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 27.28 ms | 82.14% | 367 | 5.93 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 33.21 ms | 24.00 us | 10 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.78 ms | 64.50% | 72 | 2.08 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 5.86 ms | 43.00 us | 7 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 879.00 us | 70.32% | 2 | 371.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.25 ms | 156.00 us | 5 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 187.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.58% | 0.58% |
| 2 | 185.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.57% | 1.16% |
| 3 | 160.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 1.66% |
| 4 | 156.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.48% | 2.15% |
| 5 | 134.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.41% | 2.57% |
| 6 | 132.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.41% | 2.98% |
| 7 | 132.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.41% | 3.40% |
| 8 | 115.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.36% | 3.76% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.38 ms | 735.00 us | 610.00 us | 82.99% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 1.34 ms | 482.00 us | 386.00 us | 80.08% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 1.11 ms | 492.00 us | 361.00 us | 73.37% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 1.11 ms | 410.00 us | 328.00 us | 80.00% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 27 | 1.14 ms | 411.00 us | 322.00 us | 78.34% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 6 | 20 | 1.11 ms | 447.00 us | 320.00 us | 71.58% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 7 | 121 | 1.19 ms | 465.00 us | 318.00 us | 68.38% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 8 | 117 | 1.13 ms | 435.00 us | 315.00 us | 72.41% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 116 | 1.08 ms | 383.00 us | 304.00 us | 79.37% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 150 | 989.00 us | 397.00 us | 293.00 us | 73.80% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |
| 11 | 163 | 1.00 ms | 373.00 us | 293.00 us | 78.55% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 70 | 995.00 us | 351.00 us | 280.00 us | 79.77% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 610.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 386.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 361.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 328.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 27 | 322.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 6 | 20 | 320.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 7 | 121 | 318.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 8 | 117 | 315.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.64 ms | 80.00 us | 31.00 us | 186.00 us |
| 4-7 | 125 | 672 | 1751330 | 20.28 ms | 162.00 us | 30.00 us | 318.00 us |
| 8-11 | 29 | 259 | 639834 | 7.70 ms | 265.00 us | 29.00 us | 610.00 us |
| 12+ | 1 | 12 | 26041 | 322.00 us | 322.00 us | 26.00 us | 322.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 13.33 us | 12.00 us | 24.00 us | 82.00 us | 14.10 ms |
| background_clear | 2 ns | 0 ns | 0 ns | 3.00 us | 3.00 us |
| background_scan | 13.21 us | 12.00 us | 24.00 us | 81.00 us | 13.98 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.22 us | 12.00 us | 22.00 us | 94.00 us | 13.99 ms |
| quad_filter | 1.74 us | 2.00 us | 3.00 us | 15.00 us | 1.84 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.3046 |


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
| 0 | 1.46 ms | on_target | 674.00 us | 451.00 us | 335.00 us | 1.54 ms | 426.00 us | 899.00 us | 665.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 67.16% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 3 | 1.38 ms | on_target | 261.00 us | 382.00 us | 735.00 us | 1.62 ms | 839.00 us | 968.00 us | 265.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.99% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 38 | 1.34 ms | on_target | 251.00 us | 610.00 us | 482.00 us | 1.66 ms | 849.00 us | 740.00 us | 518.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.08% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 1.19 ms | on_target | 257.00 us | 464.00 us | 465.00 us | 1.81 ms | 843.00 us | 886.00 us | 535.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.38% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 27 | 1.14 ms | on_target | 248.00 us | 483.00 us | 411.00 us | 1.86 ms | 852.00 us | 867.00 us | 589.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.34% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 161 | 1.14 ms | on_target | 249.00 us | 396.00 us | 494.00 us | 1.86 ms | 851.00 us | 954.00 us | 506.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 38.46% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 124 | 1.13 ms | on_target | 255.00 us | 498.00 us | 374.00 us | 1.87 ms | 845.00 us | 852.00 us | 626.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.71% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 117 | 1.13 ms | on_target | 262.00 us | 429.00 us | 435.00 us | 1.87 ms | 838.00 us | 921.00 us | 565.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.41% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 20 | 1.11 ms | on_target | 245.00 us | 419.00 us | 447.00 us | 1.89 ms | 855.00 us | 931.00 us | 553.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.58% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 199 | 1.11 ms | on_target | 257.00 us | 361.00 us | 492.00 us | 1.89 ms | 843.00 us | 989.00 us | 508.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.37% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 49 | 1.11 ms | on_target | 245.00 us | 450.00 us | 410.00 us | 1.89 ms | 855.00 us | 900.00 us | 590.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.00% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 169 | 1.09 ms | on_target | 248.00 us | 460.00 us | 380.00 us | 1.91 ms | 852.00 us | 890.00 us | 620.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.47% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 116 | 1.08 ms | on_target | 254.00 us | 440.00 us | 383.00 us | 1.92 ms | 846.00 us | 910.00 us | 617.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.37% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 160 | 1.06 ms | on_target | 248.00 us | 407.00 us | 410.00 us | 1.94 ms | 852.00 us | 943.00 us | 590.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.04% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 28 | 1.06 ms | on_target | 246.00 us | 516.00 us | 298.00 us | 1.94 ms | 854.00 us | 834.00 us | 702.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 75.16% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 153 | 1.05 ms | on_target | 247.00 us | 415.00 us | 386.00 us | 1.95 ms | 853.00 us | 935.00 us | 614.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 66.58% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 168 | 1.05 ms | on_target | 247.00 us | 457.00 us | 340.00 us | 1.95 ms | 853.00 us | 893.00 us | 660.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 63.23% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 13 | 1.03 ms | on_target | 248.00 us | 355.00 us | 425.00 us | 1.97 ms | 852.00 us | 995.00 us | 575.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.76% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 34 | 1.02 ms | on_target | 246.00 us | 470.00 us | 308.00 us | 1.98 ms | 854.00 us | 880.00 us | 692.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.63% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 36 | 1.02 ms | on_target | 246.00 us | 472.00 us | 305.00 us | 1.98 ms | 854.00 us | 878.00 us | 695.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.34% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.46 ms | on_target | 674.00 us | 451.00 us | 335.00 us | 1.54 ms | 426.00 us | 899.00 us | 665.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 67.16% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 4 | 922.00 us | on_target | 305.00 us | 395.00 us | 220.00 us | 2.08 ms | 795.00 us | 955.00 us | 780.00 us | 2664 | 8 | 8 | 15958 | 6 | 88.60% | 77.27% | 2 | 0 | 17673 | 3174 | 14009 | 490 | 16826 | 15081 | 15081 | 0 | 0 | 582 | 510 |
| 174 | 911.00 us | on_target | 286.00 us | 368.00 us | 256.00 us | 2.09 ms | 814.00 us | 982.00 us | 744.00 us | 4031 | 8 | 8 | 21631 | 4 | 44.23% | 48.04% | 4 | 2 | 16217 | 4545 | 11170 | 502 | 15401 | 12261 | 12261 | 0 | 0 | 589 | 514 |
| 88 | 820.00 us | on_target | 262.00 us | 323.00 us | 234.00 us | 2.18 ms | 838.00 us | 1.03 ms | 766.00 us | 3313 | 7 | 7 | 18019 | 5 | 71.14% | 69.65% | 2 | 1 | 14476 | 3749 | 10331 | 396 | 13683 | 11207 | 11207 | 0 | 0 | 480 | 436 |
| 117 | 1.13 ms | on_target | 262.00 us | 429.00 us | 435.00 us | 1.87 ms | 838.00 us | 921.00 us | 565.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.41% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 3 | 1.38 ms | on_target | 261.00 us | 382.00 us | 735.00 us | 1.62 ms | 839.00 us | 968.00 us | 265.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.99% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 58 | 859.00 us | on_target | 261.00 us | 422.00 us | 174.00 us | 2.14 ms | 839.00 us | 928.00 us | 826.00 us | 4394 | 6 | 6 | 11564 | 4 | 71.28% | 66.66% | 2 | 1 | 17710 | 4902 | 12327 | 481 | 16913 | 13370 | 13370 | 0 | 0 | 562 | 508 |
| 59 | 809.00 us | on_target | 261.00 us | 408.00 us | 138.00 us | 2.19 ms | 839.00 us | 942.00 us | 862.00 us | 4254 | 5 | 5 | 9566 | 3 | 64.39% | 59.42% | 2 | 0 | 17434 | 4738 | 12237 | 459 | 16621 | 13230 | 13230 | 0 | 0 | 534 | 484 |
| 112 | 966.00 us | on_target | 261.00 us | 449.00 us | 256.00 us | 2.03 ms | 839.00 us | 901.00 us | 744.00 us | 5611 | 5 | 5 | 22176 | 3 | 70.93% | 67.96% | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 122 | 887.00 us | on_target | 261.00 us | 459.00 us | 166.00 us | 2.11 ms | 839.00 us | 891.00 us | 834.00 us | 5562 | 6 | 6 | 15110 | 2 | 29.66% | 34.93% | 4 | 1 | 19895 | 6059 | 13343 | 493 | 19077 | 14381 | 14381 | 0 | 0 | 545 | 497 |
| 26 | 842.00 us | on_target | 260.00 us | 424.00 us | 157.00 us | 2.16 ms | 840.00 us | 926.00 us | 843.00 us | 4563 | 5 | 5 | 11035 | 4 | 86.67% | 74.52% | 1 | 0 | 19289 | 5125 | 13663 | 501 | 18460 | 14776 | 14776 | 0 | 0 | 612 | 562 |
| 108 | 863.00 us | on_target | 260.00 us | 379.00 us | 223.00 us | 2.14 ms | 840.00 us | 971.00 us | 777.00 us | 3930 | 7 | 7 | 18933 | 4 | 50.21% | 50.67% | 3 | 2 | 16881 | 4412 | 12018 | 451 | 16047 | 12990 | 12990 | 0 | 0 | 521 | 482 |
| 115 | 964.00 us | on_target | 260.00 us | 436.00 us | 266.00 us | 2.04 ms | 840.00 us | 914.00 us | 734.00 us | 5110 | 6 | 6 | 24125 | 4 | 73.28% | 68.42% | 2 | 2 | 19216 | 5677 | 13005 | 534 | 18392 | 14145 | 14145 | 0 | 0 | 606 | 567 |
| 120 | 970.00 us | on_target | 259.00 us | 469.00 us | 241.00 us | 2.03 ms | 841.00 us | 881.00 us | 759.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 81.74% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 9 | 954.00 us | on_target | 258.00 us | 360.00 us | 335.00 us | 2.05 ms | 842.00 us | 990.00 us | 665.00 us | 3014 | 10 | 10 | 24264 | 9 | 95.93% | 81.79% | 1 | 0 | 17250 | 3566 | 13197 | 487 | 16419 | 14290 | 14290 | 0 | 0 | 606 | 552 |
| 62 | 997.00 us | on_target | 258.00 us | 422.00 us | 317.00 us | 2.00 ms | 842.00 us | 928.00 us | 683.00 us | 4471 | 10 | 10 | 21487 | 8 | 83.77% | 74.76% | 2 | 2 | 17764 | 4928 | 12400 | 436 | 16959 | 13341 | 13341 | 0 | 0 | 505 | 457 |
| 103 | 837.00 us | on_target | 258.00 us | 331.00 us | 247.00 us | 2.16 ms | 842.00 us | 1.02 ms | 753.00 us | 3525 | 8 | 8 | 21622 | 5 | 57.77% | 59.51% | 3 | 2 | 14604 | 3918 | 10300 | 386 | 13771 | 11119 | 11119 | 0 | 0 | 433 | 393 |
| 198 | 920.00 us | on_target | 258.00 us | 367.00 us | 294.00 us | 2.08 ms | 842.00 us | 983.00 us | 706.00 us | 3541 | 7 | 7 | 24811 | 5 | 58.78% | 64.62% | 2 | 2 | 16095 | 4085 | 11481 | 529 | 15259 | 12639 | 12639 | 0 | 0 | 629 | 544 |
| 119 | 944.00 us | on_target | 257.00 us | 455.00 us | 231.00 us | 2.06 ms | 843.00 us | 895.00 us | 769.00 us | 5449 | 7 | 7 | 18711 | 5 | 76.68% | 70.99% | 2 | 0 | 19623 | 6055 | 12995 | 573 | 18787 | 14233 | 14233 | 0 | 0 | 665 | 606 |
| 121 | 1.19 ms | on_target | 257.00 us | 464.00 us | 465.00 us | 1.81 ms | 843.00 us | 886.00 us | 535.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.38% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.34 ms | on_target | 251.00 us | 610.00 us | 482.00 us | 1.66 ms | 849.00 us | 740.00 us | 518.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.08% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 947.00 us | on_target | 255.00 us | 529.00 us | 161.00 us | 2.05 ms | 845.00 us | 821.00 us | 839.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.73% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.06 ms | on_target | 246.00 us | 516.00 us | 298.00 us | 1.94 ms | 854.00 us | 834.00 us | 702.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 75.16% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 995.00 us | on_target | 246.00 us | 503.00 us | 245.00 us | 2.00 ms | 854.00 us | 847.00 us | 755.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.69% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 124 | 1.13 ms | on_target | 255.00 us | 498.00 us | 374.00 us | 1.87 ms | 845.00 us | 852.00 us | 626.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.71% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 31 | 947.00 us | on_target | 244.00 us | 496.00 us | 206.00 us | 2.05 ms | 856.00 us | 854.00 us | 794.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.69% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 931.00 us | on_target | 252.00 us | 493.00 us | 185.00 us | 2.07 ms | 848.00 us | 857.00 us | 815.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.29% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 30 | 1.01 ms | on_target | 246.00 us | 490.00 us | 275.00 us | 1.99 ms | 854.00 us | 860.00 us | 725.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.36% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.14 ms | on_target | 248.00 us | 483.00 us | 411.00 us | 1.86 ms | 852.00 us | 867.00 us | 589.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.34% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 40 | 959.00 us | on_target | 248.00 us | 480.00 us | 231.00 us | 2.04 ms | 852.00 us | 870.00 us | 769.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.39% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 32 | 852.00 us | on_target | 250.00 us | 476.00 us | 124.00 us | 2.15 ms | 850.00 us | 874.00 us | 876.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.67% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 967.00 us | on_target | 255.00 us | 473.00 us | 238.00 us | 2.03 ms | 845.00 us | 877.00 us | 762.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 55.46% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 36 | 1.02 ms | on_target | 246.00 us | 472.00 us | 305.00 us | 1.98 ms | 854.00 us | 878.00 us | 695.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.34% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.02 ms | on_target | 246.00 us | 470.00 us | 308.00 us | 1.98 ms | 854.00 us | 880.00 us | 692.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.63% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 35 | 969.00 us | on_target | 252.00 us | 470.00 us | 246.00 us | 2.03 ms | 848.00 us | 880.00 us | 754.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.79% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 120 | 970.00 us | on_target | 259.00 us | 469.00 us | 241.00 us | 2.03 ms | 841.00 us | 881.00 us | 759.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 81.74% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 33 | 927.00 us | on_target | 247.00 us | 465.00 us | 215.00 us | 2.07 ms | 853.00 us | 885.00 us | 785.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.97% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 118 | 847.00 us | on_target | 255.00 us | 464.00 us | 126.00 us | 2.15 ms | 845.00 us | 886.00 us | 874.00 us | 5604 | 4 | 4 | 10818 | 3 | 67.82% | 66.66% | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 121 | 1.19 ms | on_target | 257.00 us | 464.00 us | 465.00 us | 1.81 ms | 843.00 us | 886.00 us | 535.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.38% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 111 | 956.00 us | on_target | 255.00 us | 461.00 us | 239.00 us | 2.04 ms | 845.00 us | 889.00 us | 761.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 67.78% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.38 ms | on_target | 261.00 us | 382.00 us | 735.00 us | 1.62 ms | 839.00 us | 968.00 us | 265.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.99% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 1.14 ms | on_target | 249.00 us | 396.00 us | 494.00 us | 1.86 ms | 851.00 us | 954.00 us | 506.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 38.46% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 1.11 ms | on_target | 257.00 us | 361.00 us | 492.00 us | 1.89 ms | 843.00 us | 989.00 us | 508.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.37% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 1.34 ms | on_target | 251.00 us | 610.00 us | 482.00 us | 1.66 ms | 849.00 us | 740.00 us | 518.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.08% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 1.19 ms | on_target | 257.00 us | 464.00 us | 465.00 us | 1.81 ms | 843.00 us | 886.00 us | 535.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.38% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 1.11 ms | on_target | 245.00 us | 419.00 us | 447.00 us | 1.89 ms | 855.00 us | 931.00 us | 553.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.58% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 117 | 1.13 ms | on_target | 262.00 us | 429.00 us | 435.00 us | 1.87 ms | 838.00 us | 921.00 us | 565.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.41% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 13 | 1.03 ms | on_target | 248.00 us | 355.00 us | 425.00 us | 1.97 ms | 852.00 us | 995.00 us | 575.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.76% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 27 | 1.14 ms | on_target | 248.00 us | 483.00 us | 411.00 us | 1.86 ms | 852.00 us | 867.00 us | 589.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.34% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 49 | 1.11 ms | on_target | 245.00 us | 450.00 us | 410.00 us | 1.89 ms | 855.00 us | 900.00 us | 590.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.00% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 1.06 ms | on_target | 248.00 us | 407.00 us | 410.00 us | 1.94 ms | 852.00 us | 943.00 us | 590.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.04% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 150 | 989.00 us | on_target | 249.00 us | 343.00 us | 397.00 us | 2.01 ms | 851.00 us | 1.01 ms | 603.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.80% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 1.05 ms | on_target | 247.00 us | 415.00 us | 386.00 us | 1.95 ms | 853.00 us | 935.00 us | 614.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 66.58% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 1.08 ms | on_target | 254.00 us | 440.00 us | 383.00 us | 1.92 ms | 846.00 us | 910.00 us | 617.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.37% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 169 | 1.09 ms | on_target | 248.00 us | 460.00 us | 380.00 us | 1.91 ms | 852.00 us | 890.00 us | 620.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.47% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 124 | 1.13 ms | on_target | 255.00 us | 498.00 us | 374.00 us | 1.87 ms | 845.00 us | 852.00 us | 626.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.71% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 163 | 1.00 ms | on_target | 252.00 us | 378.00 us | 373.00 us | 2.00 ms | 848.00 us | 972.00 us | 627.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 78.55% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 157 | 1.00 ms | on_target | 246.00 us | 386.00 us | 372.00 us | 2.00 ms | 854.00 us | 964.00 us | 628.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 56.18% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 130 | 986.00 us | on_target | 250.00 us | 367.00 us | 369.00 us | 2.01 ms | 850.00 us | 983.00 us | 631.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.05% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 164 | 983.00 us | on_target | 246.00 us | 369.00 us | 367.00 us | 2.02 ms | 854.00 us | 981.00 us | 633.00 us | 4197 | 11 | 11 | 28866 | 9 | 81.06% | 70.57% | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.19 ms | on_target | 257.00 us | 464.00 us | 465.00 us | 1.81 ms | 843.00 us | 886.00 us | 535.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.38% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.38 ms | on_target | 261.00 us | 382.00 us | 735.00 us | 1.62 ms | 839.00 us | 968.00 us | 265.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.99% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.13 ms | on_target | 262.00 us | 429.00 us | 435.00 us | 1.87 ms | 838.00 us | 921.00 us | 565.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 72.41% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.13 ms | on_target | 255.00 us | 498.00 us | 374.00 us | 1.87 ms | 845.00 us | 852.00 us | 626.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.71% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 986.00 us | on_target | 250.00 us | 367.00 us | 369.00 us | 2.01 ms | 850.00 us | 983.00 us | 631.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 62.05% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 978.00 us | on_target | 248.00 us | 391.00 us | 337.00 us | 2.02 ms | 852.00 us | 959.00 us | 663.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 55.19% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.08 ms | on_target | 254.00 us | 440.00 us | 383.00 us | 1.92 ms | 846.00 us | 910.00 us | 617.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 79.37% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.14 ms | on_target | 249.00 us | 396.00 us | 494.00 us | 1.86 ms | 851.00 us | 954.00 us | 506.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 38.46% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 912.00 us | on_target | 248.00 us | 353.00 us | 310.00 us | 2.09 ms | 852.00 us | 997.00 us | 690.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 59.67% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.11 ms | on_target | 257.00 us | 361.00 us | 492.00 us | 1.89 ms | 843.00 us | 989.00 us | 508.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.37% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.06 ms | on_target | 248.00 us | 407.00 us | 410.00 us | 1.94 ms | 852.00 us | 943.00 us | 590.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.04% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.03 ms | on_target | 248.00 us | 355.00 us | 425.00 us | 1.97 ms | 852.00 us | 995.00 us | 575.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 63.76% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.00 ms | on_target | 246.00 us | 386.00 us | 372.00 us | 2.00 ms | 854.00 us | 964.00 us | 628.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 56.18% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.11 ms | on_target | 245.00 us | 419.00 us | 447.00 us | 1.89 ms | 855.00 us | 931.00 us | 553.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.58% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.11 ms | on_target | 245.00 us | 450.00 us | 410.00 us | 1.89 ms | 855.00 us | 900.00 us | 590.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 80.00% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.34 ms | on_target | 251.00 us | 610.00 us | 482.00 us | 1.66 ms | 849.00 us | 740.00 us | 518.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.08% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 927.00 us | on_target | 242.00 us | 346.00 us | 338.00 us | 2.07 ms | 858.00 us | 1.00 ms | 662.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 81.65% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 989.00 us | on_target | 249.00 us | 343.00 us | 397.00 us | 2.01 ms | 851.00 us | 1.01 ms | 603.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 73.80% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 899.00 us | on_target | 247.00 us | 352.00 us | 298.00 us | 2.10 ms | 853.00 us | 998.00 us | 702.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 50.00% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.09 ms | on_target | 248.00 us | 460.00 us | 380.00 us | 1.91 ms | 852.00 us | 890.00 us | 620.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.47% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.34 ms | on_target | 251.00 us | 610.00 us | 482.00 us | 1.66 ms | 849.00 us | 740.00 us | 518.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.08% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 947.00 us | on_target | 255.00 us | 529.00 us | 161.00 us | 2.05 ms | 845.00 us | 821.00 us | 839.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.73% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.06 ms | on_target | 246.00 us | 516.00 us | 298.00 us | 1.94 ms | 854.00 us | 834.00 us | 702.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 75.16% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 931.00 us | on_target | 252.00 us | 493.00 us | 185.00 us | 2.07 ms | 848.00 us | 857.00 us | 815.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.29% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 995.00 us | on_target | 246.00 us | 503.00 us | 245.00 us | 2.00 ms | 854.00 us | 847.00 us | 755.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.69% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 947.00 us | on_target | 244.00 us | 496.00 us | 206.00 us | 2.05 ms | 856.00 us | 854.00 us | 794.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.69% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.09 ms | on_target | 248.00 us | 460.00 us | 380.00 us | 1.91 ms | 852.00 us | 890.00 us | 620.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.47% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.01 ms | on_target | 246.00 us | 490.00 us | 275.00 us | 1.99 ms | 854.00 us | 860.00 us | 725.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.36% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 959.00 us | on_target | 248.00 us | 480.00 us | 231.00 us | 2.04 ms | 852.00 us | 870.00 us | 769.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.39% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.13 ms | on_target | 255.00 us | 498.00 us | 374.00 us | 1.87 ms | 845.00 us | 852.00 us | 626.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.71% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.05 ms | on_target | 247.00 us | 457.00 us | 340.00 us | 1.95 ms | 853.00 us | 893.00 us | 660.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 63.23% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 852.00 us | on_target | 250.00 us | 476.00 us | 124.00 us | 2.15 ms | 850.00 us | 874.00 us | 876.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.67% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 967.00 us | on_target | 255.00 us | 473.00 us | 238.00 us | 2.03 ms | 845.00 us | 877.00 us | 762.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 55.46% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 943.00 us | on_target | 249.00 us | 448.00 us | 245.00 us | 2.06 ms | 851.00 us | 902.00 us | 755.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 53.46% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.14 ms | on_target | 248.00 us | 483.00 us | 411.00 us | 1.86 ms | 852.00 us | 867.00 us | 589.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.34% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.02 ms | on_target | 246.00 us | 472.00 us | 305.00 us | 1.98 ms | 854.00 us | 878.00 us | 695.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.34% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.01 ms | on_target | 252.00 us | 434.00 us | 327.00 us | 1.99 ms | 848.00 us | 916.00 us | 673.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 66.36% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 970.00 us | on_target | 259.00 us | 469.00 us | 241.00 us | 2.03 ms | 841.00 us | 881.00 us | 759.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 81.74% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 969.00 us | on_target | 252.00 us | 470.00 us | 246.00 us | 2.03 ms | 848.00 us | 880.00 us | 754.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.79% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 927.00 us | on_target | 247.00 us | 465.00 us | 215.00 us | 2.07 ms | 853.00 us | 885.00 us | 785.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.97% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.34 ms | on_target | 251.00 us | 610.00 us | 482.00 us | 1.66 ms | 849.00 us | 740.00 us | 518.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 80.08% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 947.00 us | on_target | 255.00 us | 529.00 us | 161.00 us | 2.05 ms | 845.00 us | 821.00 us | 839.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 62.73% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.06 ms | on_target | 246.00 us | 516.00 us | 298.00 us | 1.94 ms | 854.00 us | 834.00 us | 702.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 75.16% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 995.00 us | on_target | 246.00 us | 503.00 us | 245.00 us | 2.00 ms | 854.00 us | 847.00 us | 755.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.69% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 931.00 us | on_target | 252.00 us | 493.00 us | 185.00 us | 2.07 ms | 848.00 us | 857.00 us | 815.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.29% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 947.00 us | on_target | 244.00 us | 496.00 us | 206.00 us | 2.05 ms | 856.00 us | 854.00 us | 794.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.69% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.01 ms | on_target | 246.00 us | 490.00 us | 275.00 us | 1.99 ms | 854.00 us | 860.00 us | 725.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.36% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.14 ms | on_target | 248.00 us | 483.00 us | 411.00 us | 1.86 ms | 852.00 us | 867.00 us | 589.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 78.34% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 969.00 us | on_target | 252.00 us | 470.00 us | 246.00 us | 2.03 ms | 848.00 us | 880.00 us | 754.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.79% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 852.00 us | on_target | 250.00 us | 476.00 us | 124.00 us | 2.15 ms | 850.00 us | 874.00 us | 876.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 84.67% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.02 ms | on_target | 246.00 us | 472.00 us | 305.00 us | 1.98 ms | 854.00 us | 878.00 us | 695.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.34% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.02 ms | on_target | 246.00 us | 470.00 us | 308.00 us | 1.98 ms | 854.00 us | 880.00 us | 692.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.63% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 927.00 us | on_target | 247.00 us | 465.00 us | 215.00 us | 2.07 ms | 853.00 us | 885.00 us | 785.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 66.97% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 959.00 us | on_target | 248.00 us | 480.00 us | 231.00 us | 2.04 ms | 852.00 us | 870.00 us | 769.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 68.39% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.13 ms | on_target | 255.00 us | 498.00 us | 374.00 us | 1.87 ms | 845.00 us | 852.00 us | 626.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.71% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.09 ms | on_target | 248.00 us | 460.00 us | 380.00 us | 1.91 ms | 852.00 us | 890.00 us | 620.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.47% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 967.00 us | on_target | 255.00 us | 473.00 us | 238.00 us | 2.03 ms | 845.00 us | 877.00 us | 762.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 55.46% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 900.00 us | on_target | 248.00 us | 451.00 us | 200.00 us | 2.10 ms | 852.00 us | 899.00 us | 800.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 72.00% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 970.00 us | on_target | 259.00 us | 469.00 us | 241.00 us | 2.03 ms | 841.00 us | 881.00 us | 759.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 81.74% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 956.00 us | on_target | 255.00 us | 461.00 us | 239.00 us | 2.04 ms | 845.00 us | 889.00 us | 761.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 67.78% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

