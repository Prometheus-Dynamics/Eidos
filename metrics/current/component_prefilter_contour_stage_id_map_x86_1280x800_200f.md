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
| estimated_total | 900.88 us | 892.00 us | 1.12 ms | 1.41 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 259.19 us | 255.35 us | 267.82 us | 625.21 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 392.02 us | 388.03 us | 472.73 us | 602.70 us |
| run_length_ccl_scan | 377.34 us | 373.86 us | 453.52 us | 578.56 us |
| run_length_ccl_finalize | 14.36 us | 14.07 us | 19.32 us | 23.83 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 14.36 us | 14.07 us | 19.32 us | 23.83 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 249.66 us | 241.93 us | 421.26 us | 668.21 us |
| roi_decode | 3.61 us | 3.25 us | 7.46 us | 9.89 us |
| roi_prefilter_candidate_decode_total | 253.38 us | 242.05 us | 424.56 us | 671.60 us |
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
| real max | 1.41 ms |
| diagnostic max without single slowest frame | 1.33 ms |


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
| total | 0 | 1.41 ms | 625.00 us | 439.00 us | 343.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 3389 |
| ccl | 38 | 1.33 ms | 259.00 us | 602.00 us | 469.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| roi | 3 | 1.31 ms | 265.00 us | 376.00 us | 668.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.41 ms | 439.00 us | 343.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.33 ms | 602.00 us | 469.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.31 ms | 376.00 us | 668.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.31 ms | 265.00 us | 376.00 us | 668.00 us | 13 | 51782 | 13 | 51782 | 16368 | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 1.13 ms | 250.00 us | 394.00 us | 483.00 us | 10 | 39430 | 10 | 39430 | 19153 | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 1.11 ms | 270.00 us | 362.00 us | 475.00 us | 12 | 38466 | 12 | 38466 | 7176 | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 121 | 1.18 ms | 262.00 us | 450.00 us | 469.00 us | 12 | 62970 | 8 | 57681 | 38640 | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 20 | 1.12 ms | 257.00 us | 414.00 us | 448.00 us | 13 | 34001 | 13 | 34001 | 5751 | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 117 | 1.11 ms | 258.00 us | 420.00 us | 434.00 us | 9 | 46587 | 8 | 45267 | 29041 | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 13 | 1.03 ms | 244.00 us | 349.00 us | 432.00 us | 9 | 35425 | 9 | 35425 | 11934 | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 160 | 1.07 ms | 250.00 us | 396.00 us | 422.00 us | 9 | 36760 | 8 | 35434 | 19440 | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 150 | 982.00 us | 250.00 us | 343.00 us | 388.00 us | 12 | 29676 | 12 | 29676 | 3905 | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 130 | 1.02 ms | 260.00 us | 376.00 us | 384.00 us | 9 | 43921 | 9 | 43921 | 26565 | 3 | 3807 | 15991 | 27.62% | 68.76% | 3.61% |
| 77 | 948.00 us | 251.00 us | 333.00 us | 364.00 us | 12 | 27260 | 12 | 27260 | 3360 | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |
| 151 | 919.00 us | 256.00 us | 330.00 us | 332.00 us | 12 | 26367 | 12 | 26367 | 3905 | 4 | 3166 | 14787 | 24.94% | 71.56% | 3.48% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 668.00 us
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
- roi_time: 668.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 165.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.70% | 31.60% |
| 2 | 133.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 19.91% | 25.59% |
| 3 | 45.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.73% | 7.12% |
| 4 | 35.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.23% | 5.47% |
| 5 | 33.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 4.94% | 5.21% |
| 6 | 26.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.89% | 4.01% |
| 7 | 24.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.59% | 4.05% |
| 8 | 24.00 us | 1974 | 415 | 21.02% | 92 | 372 | 2 | 40 | 0 | 3.59% | 3.81% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 27.48 ms | 82.07% | 367 | 6.00 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 33.48 ms | 24.00 us | 10 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.82 ms | 64.09% | 72 | 2.14 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 5.95 ms | 44.00 us | 7 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 895.00 us | 70.86% | 2 | 368.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.26 ms | 157.00 us | 5 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 187.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.58% | 0.58% |
| 2 | 165.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.51% | 1.09% |
| 3 | 163.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.50% | 1.60% |
| 4 | 156.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.48% | 2.08% |
| 5 | 140.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.43% | 2.51% |
| 6 | 134.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.41% | 2.93% |
| 7 | 133.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.41% | 3.34% |
| 8 | 115.00 us | 26565 | 7131 | 26.84% | 1452 | 6761 | 2 | 103 | 0.35% | 3.70% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.31 ms | 668.00 us | 549.00 us | 82.18% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 1.33 ms | 469.00 us | 381.00 us | 81.23% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 1.11 ms | 475.00 us | 345.00 us | 72.63% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 1.14 ms | 421.00 us | 336.00 us | 79.80% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 121 | 1.18 ms | 469.00 us | 323.00 us | 68.86% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 6 | 20 | 1.12 ms | 448.00 us | 322.00 us | 71.87% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 7 | 117 | 1.11 ms | 434.00 us | 315.00 us | 72.58% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 8 | 27 | 1.12 ms | 402.00 us | 313.00 us | 77.86% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 9 | 116 | 1.04 ms | 377.00 us | 296.00 us | 78.51% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 9 | 999.00 us | 357.00 us | 293.00 us | 82.07% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |
| 11 | 163 | 1.00 ms | 372.00 us | 290.00 us | 77.95% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 7 | 979.00 us | 351.00 us | 285.00 us | 81.19% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 549.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 381.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 345.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 336.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 121 | 323.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 6 | 20 | 322.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 7 | 117 | 315.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 8 | 27 | 313.00 us | 12 | 26041 | 12 | 0 | 0 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.71 ms | 82.00 us | 32.00 us | 197.00 us |
| 4-7 | 125 | 672 | 1751330 | 20.50 ms | 164.00 us | 30.00 us | 323.00 us |
| 8-11 | 29 | 259 | 639834 | 7.66 ms | 264.00 us | 29.00 us | 549.00 us |
| 12+ | 1 | 12 | 26041 | 313.00 us | 313.00 us | 26.00 us | 313.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 13.48 us | 12.00 us | 24.00 us | 83.00 us | 14.26 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 13.37 us | 12.00 us | 24.00 us | 82.00 us | 14.15 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.32 us | 12.00 us | 22.00 us | 93.00 us | 14.09 ms |
| quad_filter | 1.72 us | 2.00 us | 3.00 us | 11.00 us | 1.82 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.3023 |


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
| 0 | 1.41 ms | on_target | 625.00 us | 439.00 us | 343.00 us | 1.59 ms | 475.00 us | 911.00 us | 657.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 38 | 1.33 ms | on_target | 259.00 us | 602.00 us | 469.00 us | 1.67 ms | 841.00 us | 748.00 us | 531.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 1.31 ms | on_target | 265.00 us | 376.00 us | 668.00 us | 1.69 ms | 835.00 us | 974.00 us | 332.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 121 | 1.18 ms | on_target | 262.00 us | 450.00 us | 469.00 us | 1.82 ms | 838.00 us | 900.00 us | 531.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 1.14 ms | on_target | 259.00 us | 457.00 us | 421.00 us | 1.86 ms | 841.00 us | 893.00 us | 579.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 124 | 1.13 ms | on_target | 262.00 us | 473.00 us | 394.00 us | 1.87 ms | 838.00 us | 877.00 us | 606.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 161 | 1.13 ms | on_target | 250.00 us | 394.00 us | 483.00 us | 1.87 ms | 850.00 us | 956.00 us | 517.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 27 | 1.12 ms | on_target | 253.00 us | 468.00 us | 402.00 us | 1.88 ms | 847.00 us | 882.00 us | 598.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 169 | 1.12 ms | on_target | 260.00 us | 476.00 us | 386.00 us | 1.88 ms | 840.00 us | 874.00 us | 614.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 20 | 1.12 ms | on_target | 257.00 us | 414.00 us | 448.00 us | 1.88 ms | 843.00 us | 936.00 us | 552.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 117 | 1.11 ms | on_target | 258.00 us | 420.00 us | 434.00 us | 1.89 ms | 842.00 us | 930.00 us | 566.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 199 | 1.11 ms | on_target | 270.00 us | 362.00 us | 475.00 us | 1.89 ms | 830.00 us | 988.00 us | 525.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 12 | 1.09 ms | on_target | 380.00 us | 421.00 us | 285.00 us | 1.91 ms | 720.00 us | 929.00 us | 715.00 us | 2932 | 7 | 7 | 19821 | 2 | 1 | 17044 | 3429 | 13182 | 433 | 16206 | 14158 | 14158 | 0 | 0 | 543 | 497 |
| 160 | 1.07 ms | on_target | 250.00 us | 396.00 us | 422.00 us | 1.93 ms | 850.00 us | 954.00 us | 578.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 45 | 1.05 ms | on_target | 257.00 us | 438.00 us | 355.00 us | 1.95 ms | 843.00 us | 912.00 us | 645.00 us | 4728 | 11 | 11 | 24303 | 3 | 1 | 19890 | 5250 | 14131 | 509 | 19074 | 15215 | 15215 | 0 | 0 | 575 | 522 |
| 153 | 1.05 ms | on_target | 252.00 us | 415.00 us | 380.00 us | 1.95 ms | 848.00 us | 935.00 us | 620.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 171 | 1.05 ms | on_target | 259.00 us | 449.00 us | 339.00 us | 1.95 ms | 841.00 us | 901.00 us | 661.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 168 | 1.05 ms | on_target | 249.00 us | 453.00 us | 345.00 us | 1.95 ms | 851.00 us | 897.00 us | 655.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 28 | 1.04 ms | on_target | 248.00 us | 503.00 us | 294.00 us | 1.96 ms | 852.00 us | 847.00 us | 706.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 116 | 1.04 ms | on_target | 252.00 us | 411.00 us | 377.00 us | 1.96 ms | 848.00 us | 939.00 us | 623.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.41 ms | on_target | 625.00 us | 439.00 us | 343.00 us | 1.59 ms | 475.00 us | 911.00 us | 657.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 12 | 1.09 ms | on_target | 380.00 us | 421.00 us | 285.00 us | 1.91 ms | 720.00 us | 929.00 us | 715.00 us | 2932 | 7 | 7 | 19821 | 2 | 1 | 17044 | 3429 | 13182 | 433 | 16206 | 14158 | 14158 | 0 | 0 | 543 | 497 |
| 21 | 1.00 ms | on_target | 298.00 us | 402.00 us | 299.00 us | 2.00 ms | 802.00 us | 948.00 us | 701.00 us | 3923 | 9 | 9 | 20225 | 1 | 0 | 18320 | 4481 | 13335 | 504 | 17511 | 14438 | 14438 | 0 | 0 | 599 | 558 |
| 129 | 929.00 us | on_target | 281.00 us | 388.00 us | 259.00 us | 2.07 ms | 819.00 us | 962.00 us | 741.00 us | 3975 | 8 | 8 | 19659 | 3 | 2 | 16175 | 4483 | 11198 | 494 | 15348 | 12265 | 12265 | 0 | 0 | 573 | 508 |
| 44 | 973.00 us | on_target | 272.00 us | 425.00 us | 275.00 us | 2.03 ms | 828.00 us | 925.00 us | 725.00 us | 4328 | 7 | 7 | 18036 | 0 | 0 | 18720 | 4818 | 13443 | 459 | 17903 | 14431 | 14431 | 0 | 0 | 529 | 490 |
| 199 | 1.11 ms | on_target | 270.00 us | 362.00 us | 475.00 us | 1.89 ms | 830.00 us | 988.00 us | 525.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 9 | 999.00 us | on_target | 269.00 us | 372.00 us | 357.00 us | 2.00 ms | 831.00 us | 978.00 us | 643.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 | 3566 | 13197 | 487 | 16419 | 14290 | 14290 | 0 | 0 | 606 | 552 |
| 172 | 922.00 us | on_target | 268.00 us | 419.00 us | 235.00 us | 2.08 ms | 832.00 us | 931.00 us | 765.00 us | 5044 | 7 | 7 | 19249 | 3 | 1 | 18059 | 5558 | 11969 | 532 | 17264 | 13101 | 13101 | 0 | 0 | 600 | 514 |
| 192 | 775.00 us | on_target | 268.00 us | 364.00 us | 141.00 us | 2.23 ms | 832.00 us | 986.00 us | 859.00 us | 3474 | 5 | 5 | 14664 | 2 | 2 | 16089 | 4005 | 11578 | 506 | 15249 | 12692 | 12692 | 0 | 0 | 608 | 531 |
| 2 | 826.00 us | on_target | 267.00 us | 381.00 us | 176.00 us | 2.17 ms | 833.00 us | 969.00 us | 824.00 us | 2968 | 6 | 6 | 12247 | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |
| 8 | 757.00 us | on_target | 267.00 us | 360.00 us | 129.00 us | 2.24 ms | 833.00 us | 990.00 us | 871.00 us | 2813 | 5 | 5 | 8815 | 1 | 0 | 16706 | 3285 | 12986 | 435 | 15878 | 13938 | 13938 | 0 | 0 | 517 | 472 |
| 93 | 779.00 us | on_target | 267.00 us | 408.00 us | 102.00 us | 2.22 ms | 833.00 us | 942.00 us | 898.00 us | 5188 | 4 | 4 | 10258 | 3 | 2 | 18169 | 5662 | 12065 | 442 | 17343 | 13012 | 13012 | 0 | 0 | 505 | 474 |
| 142 | 862.00 us | on_target | 267.00 us | 393.00 us | 200.00 us | 2.14 ms | 833.00 us | 957.00 us | 800.00 us | 4494 | 6 | 6 | 17464 | 2 | 2 | 16394 | 4959 | 10954 | 481 | 15594 | 11970 | 11970 | 0 | 0 | 535 | 465 |
| 143 | 804.00 us | on_target | 267.00 us | 382.00 us | 154.00 us | 2.20 ms | 833.00 us | 968.00 us | 846.00 us | 4167 | 5 | 5 | 15146 | 3 | 2 | 15924 | 4648 | 10788 | 488 | 15121 | 11837 | 11837 | 0 | 0 | 561 | 481 |
| 47 | 980.00 us | on_target | 266.00 us | 438.00 us | 274.00 us | 2.02 ms | 834.00 us | 912.00 us | 726.00 us | 4780 | 8 | 8 | 20622 | 2 | 1 | 19770 | 5274 | 14038 | 458 | 18978 | 15042 | 15042 | 0 | 0 | 546 | 494 |
| 123 | 970.00 us | on_target | 266.00 us | 468.00 us | 235.00 us | 2.03 ms | 834.00 us | 882.00 us | 765.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 125 | 880.00 us | on_target | 266.00 us | 418.00 us | 195.00 us | 2.12 ms | 834.00 us | 932.00 us | 805.00 us | 4891 | 7 | 7 | 16518 | 4 | 0 | 18036 | 5437 | 12060 | 539 | 17196 | 13207 | 13207 | 0 | 0 | 608 | 546 |
| 138 | 887.00 us | on_target | 266.00 us | 418.00 us | 202.00 us | 2.11 ms | 834.00 us | 932.00 us | 798.00 us | 5040 | 5 | 5 | 16328 | 2 | 1 | 18109 | 5517 | 12121 | 471 | 17305 | 13124 | 13124 | 0 | 0 | 532 | 477 |
| 175 | 863.00 us | on_target | 266.00 us | 372.00 us | 225.00 us | 2.14 ms | 834.00 us | 978.00 us | 775.00 us | 3682 | 8 | 8 | 18684 | 3 | 1 | 16171 | 4265 | 11367 | 539 | 15332 | 12571 | 12571 | 0 | 0 | 665 | 583 |
| 178 | 940.00 us | on_target | 266.00 us | 385.00 us | 288.00 us | 2.06 ms | 834.00 us | 965.00 us | 712.00 us | 3958 | 10 | 10 | 22828 | 4 | 1 | 17335 | 4538 | 12256 | 541 | 16506 | 13452 | 13452 | 0 | 0 | 655 | 580 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.33 ms | on_target | 259.00 us | 602.00 us | 469.00 us | 1.67 ms | 841.00 us | 748.00 us | 531.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 918.00 us | on_target | 252.00 us | 506.00 us | 159.00 us | 2.08 ms | 848.00 us | 844.00 us | 841.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.04 ms | on_target | 248.00 us | 503.00 us | 294.00 us | 1.96 ms | 852.00 us | 847.00 us | 706.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 31 | 952.00 us | on_target | 249.00 us | 495.00 us | 207.00 us | 2.05 ms | 851.00 us | 855.00 us | 793.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 37 | 991.00 us | on_target | 251.00 us | 495.00 us | 245.00 us | 2.01 ms | 849.00 us | 855.00 us | 755.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 921.00 us | on_target | 253.00 us | 482.00 us | 185.00 us | 2.08 ms | 847.00 us | 868.00 us | 815.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 169 | 1.12 ms | on_target | 260.00 us | 476.00 us | 386.00 us | 1.88 ms | 840.00 us | 874.00 us | 614.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 124 | 1.13 ms | on_target | 262.00 us | 473.00 us | 394.00 us | 1.87 ms | 838.00 us | 877.00 us | 606.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 30 | 1.00 ms | on_target | 248.00 us | 472.00 us | 279.00 us | 2.00 ms | 852.00 us | 878.00 us | 721.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 32 | 850.00 us | on_target | 250.00 us | 472.00 us | 126.00 us | 2.15 ms | 850.00 us | 878.00 us | 874.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 40 | 946.00 us | on_target | 250.00 us | 472.00 us | 223.00 us | 2.05 ms | 850.00 us | 878.00 us | 777.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 35 | 970.00 us | on_target | 251.00 us | 470.00 us | 249.00 us | 2.03 ms | 849.00 us | 880.00 us | 751.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 27 | 1.12 ms | on_target | 253.00 us | 468.00 us | 402.00 us | 1.88 ms | 847.00 us | 882.00 us | 598.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 120 | 970.00 us | on_target | 260.00 us | 468.00 us | 241.00 us | 2.03 ms | 840.00 us | 882.00 us | 759.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 123 | 970.00 us | on_target | 266.00 us | 468.00 us | 235.00 us | 2.03 ms | 834.00 us | 882.00 us | 765.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 36 | 1.01 ms | on_target | 256.00 us | 460.00 us | 298.00 us | 1.99 ms | 844.00 us | 890.00 us | 702.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 33 | 923.00 us | on_target | 254.00 us | 457.00 us | 211.00 us | 2.08 ms | 846.00 us | 893.00 us | 789.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 49 | 1.14 ms | on_target | 259.00 us | 457.00 us | 421.00 us | 1.86 ms | 841.00 us | 893.00 us | 579.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 122 | 886.00 us | on_target | 261.00 us | 457.00 us | 167.00 us | 2.11 ms | 839.00 us | 893.00 us | 833.00 us | 5562 | 6 | 6 | 15110 | 4 | 1 | 19895 | 6059 | 13343 | 493 | 19077 | 14381 | 14381 | 0 | 0 | 545 | 497 |
| 168 | 1.05 ms | on_target | 249.00 us | 453.00 us | 345.00 us | 1.95 ms | 851.00 us | 897.00 us | 655.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.31 ms | on_target | 265.00 us | 376.00 us | 668.00 us | 1.69 ms | 835.00 us | 974.00 us | 332.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 1.13 ms | on_target | 250.00 us | 394.00 us | 483.00 us | 1.87 ms | 850.00 us | 956.00 us | 517.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 1.11 ms | on_target | 270.00 us | 362.00 us | 475.00 us | 1.89 ms | 830.00 us | 988.00 us | 525.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 1.33 ms | on_target | 259.00 us | 602.00 us | 469.00 us | 1.67 ms | 841.00 us | 748.00 us | 531.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 1.18 ms | on_target | 262.00 us | 450.00 us | 469.00 us | 1.82 ms | 838.00 us | 900.00 us | 531.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 1.12 ms | on_target | 257.00 us | 414.00 us | 448.00 us | 1.88 ms | 843.00 us | 936.00 us | 552.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 117 | 1.11 ms | on_target | 258.00 us | 420.00 us | 434.00 us | 1.89 ms | 842.00 us | 930.00 us | 566.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 13 | 1.03 ms | on_target | 244.00 us | 349.00 us | 432.00 us | 1.97 ms | 856.00 us | 1.00 ms | 568.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 160 | 1.07 ms | on_target | 250.00 us | 396.00 us | 422.00 us | 1.93 ms | 850.00 us | 954.00 us | 578.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 49 | 1.14 ms | on_target | 259.00 us | 457.00 us | 421.00 us | 1.86 ms | 841.00 us | 893.00 us | 579.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 1.12 ms | on_target | 253.00 us | 468.00 us | 402.00 us | 1.88 ms | 847.00 us | 882.00 us | 598.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 124 | 1.13 ms | on_target | 262.00 us | 473.00 us | 394.00 us | 1.87 ms | 838.00 us | 877.00 us | 606.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 150 | 982.00 us | on_target | 250.00 us | 343.00 us | 388.00 us | 2.02 ms | 850.00 us | 1.01 ms | 612.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 169 | 1.12 ms | on_target | 260.00 us | 476.00 us | 386.00 us | 1.88 ms | 840.00 us | 874.00 us | 614.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 130 | 1.02 ms | on_target | 260.00 us | 376.00 us | 384.00 us | 1.98 ms | 840.00 us | 974.00 us | 616.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 153 | 1.05 ms | on_target | 252.00 us | 415.00 us | 380.00 us | 1.95 ms | 848.00 us | 935.00 us | 620.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 1.04 ms | on_target | 252.00 us | 411.00 us | 377.00 us | 1.96 ms | 848.00 us | 939.00 us | 623.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 157 | 1.01 ms | on_target | 254.00 us | 379.00 us | 374.00 us | 1.99 ms | 846.00 us | 971.00 us | 626.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 163 | 1.00 ms | on_target | 254.00 us | 374.00 us | 372.00 us | 2.00 ms | 846.00 us | 976.00 us | 628.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 77 | 948.00 us | on_target | 251.00 us | 333.00 us | 364.00 us | 2.05 ms | 849.00 us | 1.02 ms | 636.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.18 ms | on_target | 262.00 us | 450.00 us | 469.00 us | 1.82 ms | 838.00 us | 900.00 us | 531.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.31 ms | on_target | 265.00 us | 376.00 us | 668.00 us | 1.69 ms | 835.00 us | 974.00 us | 332.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.11 ms | on_target | 258.00 us | 420.00 us | 434.00 us | 1.89 ms | 842.00 us | 930.00 us | 566.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.13 ms | on_target | 262.00 us | 473.00 us | 394.00 us | 1.87 ms | 838.00 us | 877.00 us | 606.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 1.02 ms | on_target | 260.00 us | 376.00 us | 384.00 us | 1.98 ms | 840.00 us | 974.00 us | 616.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 1.02 ms | on_target | 261.00 us | 402.00 us | 355.00 us | 1.98 ms | 839.00 us | 948.00 us | 645.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.04 ms | on_target | 252.00 us | 411.00 us | 377.00 us | 1.96 ms | 848.00 us | 939.00 us | 623.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.13 ms | on_target | 250.00 us | 394.00 us | 483.00 us | 1.87 ms | 850.00 us | 956.00 us | 517.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 946.00 us | on_target | 260.00 us | 361.00 us | 324.00 us | 2.05 ms | 840.00 us | 989.00 us | 676.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.11 ms | on_target | 270.00 us | 362.00 us | 475.00 us | 1.89 ms | 830.00 us | 988.00 us | 525.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.07 ms | on_target | 250.00 us | 396.00 us | 422.00 us | 1.93 ms | 850.00 us | 954.00 us | 578.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.03 ms | on_target | 244.00 us | 349.00 us | 432.00 us | 1.97 ms | 856.00 us | 1.00 ms | 568.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.01 ms | on_target | 254.00 us | 379.00 us | 374.00 us | 1.99 ms | 846.00 us | 971.00 us | 626.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.12 ms | on_target | 257.00 us | 414.00 us | 448.00 us | 1.88 ms | 843.00 us | 936.00 us | 552.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.14 ms | on_target | 259.00 us | 457.00 us | 421.00 us | 1.86 ms | 841.00 us | 893.00 us | 579.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.33 ms | on_target | 259.00 us | 602.00 us | 469.00 us | 1.67 ms | 841.00 us | 748.00 us | 531.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 979.00 us | on_target | 264.00 us | 363.00 us | 351.00 us | 2.02 ms | 836.00 us | 987.00 us | 649.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 982.00 us | on_target | 250.00 us | 343.00 us | 388.00 us | 2.02 ms | 850.00 us | 1.01 ms | 612.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 931.00 us | on_target | 260.00 us | 360.00 us | 310.00 us | 2.07 ms | 840.00 us | 990.00 us | 690.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.12 ms | on_target | 260.00 us | 476.00 us | 386.00 us | 1.88 ms | 840.00 us | 874.00 us | 614.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.33 ms | on_target | 259.00 us | 602.00 us | 469.00 us | 1.67 ms | 841.00 us | 748.00 us | 531.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 918.00 us | on_target | 252.00 us | 506.00 us | 159.00 us | 2.08 ms | 848.00 us | 844.00 us | 841.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.04 ms | on_target | 248.00 us | 503.00 us | 294.00 us | 1.96 ms | 852.00 us | 847.00 us | 706.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 921.00 us | on_target | 253.00 us | 482.00 us | 185.00 us | 2.08 ms | 847.00 us | 868.00 us | 815.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 991.00 us | on_target | 251.00 us | 495.00 us | 245.00 us | 2.01 ms | 849.00 us | 855.00 us | 755.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 952.00 us | on_target | 249.00 us | 495.00 us | 207.00 us | 2.05 ms | 851.00 us | 855.00 us | 793.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.12 ms | on_target | 260.00 us | 476.00 us | 386.00 us | 1.88 ms | 840.00 us | 874.00 us | 614.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.00 ms | on_target | 248.00 us | 472.00 us | 279.00 us | 2.00 ms | 852.00 us | 878.00 us | 721.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 946.00 us | on_target | 250.00 us | 472.00 us | 223.00 us | 2.05 ms | 850.00 us | 878.00 us | 777.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.13 ms | on_target | 262.00 us | 473.00 us | 394.00 us | 1.87 ms | 838.00 us | 877.00 us | 606.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.05 ms | on_target | 249.00 us | 453.00 us | 345.00 us | 1.95 ms | 851.00 us | 897.00 us | 655.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 850.00 us | on_target | 250.00 us | 472.00 us | 126.00 us | 2.15 ms | 850.00 us | 878.00 us | 874.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 970.00 us | on_target | 266.00 us | 468.00 us | 235.00 us | 2.03 ms | 834.00 us | 882.00 us | 765.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 968.00 us | on_target | 259.00 us | 450.00 us | 258.00 us | 2.03 ms | 841.00 us | 900.00 us | 742.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.12 ms | on_target | 253.00 us | 468.00 us | 402.00 us | 1.88 ms | 847.00 us | 882.00 us | 598.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.01 ms | on_target | 256.00 us | 460.00 us | 298.00 us | 1.99 ms | 844.00 us | 890.00 us | 702.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.05 ms | on_target | 259.00 us | 449.00 us | 339.00 us | 1.95 ms | 841.00 us | 901.00 us | 661.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 970.00 us | on_target | 260.00 us | 468.00 us | 241.00 us | 2.03 ms | 840.00 us | 882.00 us | 759.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 970.00 us | on_target | 251.00 us | 470.00 us | 249.00 us | 2.03 ms | 849.00 us | 880.00 us | 751.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 923.00 us | on_target | 254.00 us | 457.00 us | 211.00 us | 2.08 ms | 846.00 us | 893.00 us | 789.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.33 ms | on_target | 259.00 us | 602.00 us | 469.00 us | 1.67 ms | 841.00 us | 748.00 us | 531.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 918.00 us | on_target | 252.00 us | 506.00 us | 159.00 us | 2.08 ms | 848.00 us | 844.00 us | 841.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.04 ms | on_target | 248.00 us | 503.00 us | 294.00 us | 1.96 ms | 852.00 us | 847.00 us | 706.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 991.00 us | on_target | 251.00 us | 495.00 us | 245.00 us | 2.01 ms | 849.00 us | 855.00 us | 755.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 921.00 us | on_target | 253.00 us | 482.00 us | 185.00 us | 2.08 ms | 847.00 us | 868.00 us | 815.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 952.00 us | on_target | 249.00 us | 495.00 us | 207.00 us | 2.05 ms | 851.00 us | 855.00 us | 793.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.00 ms | on_target | 248.00 us | 472.00 us | 279.00 us | 2.00 ms | 852.00 us | 878.00 us | 721.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.12 ms | on_target | 253.00 us | 468.00 us | 402.00 us | 1.88 ms | 847.00 us | 882.00 us | 598.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 970.00 us | on_target | 251.00 us | 470.00 us | 249.00 us | 2.03 ms | 849.00 us | 880.00 us | 751.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 850.00 us | on_target | 250.00 us | 472.00 us | 126.00 us | 2.15 ms | 850.00 us | 878.00 us | 874.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.01 ms | on_target | 256.00 us | 460.00 us | 298.00 us | 1.99 ms | 844.00 us | 890.00 us | 702.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.02 ms | on_target | 250.00 us | 452.00 us | 313.00 us | 1.98 ms | 850.00 us | 898.00 us | 687.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 923.00 us | on_target | 254.00 us | 457.00 us | 211.00 us | 2.08 ms | 846.00 us | 893.00 us | 789.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 946.00 us | on_target | 250.00 us | 472.00 us | 223.00 us | 2.05 ms | 850.00 us | 878.00 us | 777.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.13 ms | on_target | 262.00 us | 473.00 us | 394.00 us | 1.87 ms | 838.00 us | 877.00 us | 606.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.12 ms | on_target | 260.00 us | 476.00 us | 386.00 us | 1.88 ms | 840.00 us | 874.00 us | 614.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 970.00 us | on_target | 266.00 us | 468.00 us | 235.00 us | 2.03 ms | 834.00 us | 882.00 us | 765.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 883.00 us | on_target | 249.00 us | 441.00 us | 192.00 us | 2.12 ms | 851.00 us | 909.00 us | 808.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 970.00 us | on_target | 260.00 us | 468.00 us | 241.00 us | 2.03 ms | 840.00 us | 882.00 us | 759.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 917.00 us | on_target | 253.00 us | 432.00 us | 231.00 us | 2.08 ms | 847.00 us | 918.00 us | 769.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

