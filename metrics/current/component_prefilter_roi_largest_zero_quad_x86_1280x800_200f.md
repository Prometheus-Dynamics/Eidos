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
| estimated_total | 913.22 us | 897.48 us | 1.15 ms | 2.03 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 265.14 us | 254.75 us | 267.61 us | 1.27 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 394.36 us | 387.33 us | 491.45 us | 601.22 us |
| run_length_ccl_scan | 379.48 us | 371.06 us | 471.24 us | 577.43 us |
| run_length_ccl_finalize | 14.53 us | 14.14 us | 19.51 us | 27.04 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 14.53 us | 14.14 us | 19.51 us | 27.04 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 253.72 us | 241.54 us | 439.88 us | 884.29 us |
| roi_decode | 3.69 us | 3.26 us | 7.28 us | 10.73 us |
| roi_prefilter_candidate_decode_total | 257.55 us | 244.30 us | 442.79 us | 887.49 us |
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
| real max | 2.02 ms |
| diagnostic max without single slowest frame | 1.70 ms |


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
| total | 11 | 2.02 ms | 1.27 ms | 404.00 us | 347.00 us | 17709 | 20.90% | 76.00% | 3.08% | 9 | 25207 | 9 | 25207 | 6720 | 3123 |
| ccl | 38 | 1.33 ms | 255.00 us | 601.00 us | 472.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| roi | 12 | 1.49 ms | 251.00 us | 358.00 us | 884.00 us | 17044 | 20.11% | 77.34% | 2.54% | 7 | 19821 | 7 | 19821 | 6474 | 2932 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 11 | 2.02 ms | 404.00 us | 347.00 us | 17709 | 3702 | 13460 | 547 | 20.90% | 76.00% | 3.08% | 9 | 25207 | 9 | 25207 | 6720 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.33 ms | 601.00 us | 472.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 12 | 1.49 ms | 358.00 us | 884.00 us | 17044 | 3429 | 13182 | 433 | 20.11% | 77.34% | 2.54% | 7 | 19821 | 7 | 19821 | 6474 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 12 | 1.49 ms | 251.00 us | 358.00 us | 884.00 us | 7 | 19821 | 7 | 19821 | 2831 | 6474 | 5 | 62.36% | 2 | 2932 | 17044 | 20.11% | 77.34% | 2.54% |
| 3 | 1.25 ms | 246.00 us | 363.00 us | 638.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 1.18 ms | 262.00 us | 412.00 us | 503.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 1.08 ms | 253.00 us | 351.00 us | 476.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 20 | 1.16 ms | 262.00 us | 441.00 us | 457.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 117 | 1.15 ms | 265.00 us | 427.00 us | 452.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 121 | 1.15 ms | 254.00 us | 444.00 us | 450.00 us | 12 | 62970 | 8 | 57681 | 7210 | 38640 | 6 | 88.21% | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 13 | 1.04 ms | 249.00 us | 353.00 us | 439.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 160 | 1.10 ms | 261.00 us | 415.00 us | 428.00 us | 9 | 36760 | 8 | 35434 | 4429 | 19440 | 3 | 14.62% | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 150 | 993.00 us | 254.00 us | 343.00 us | 395.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 77 | 958.00 us | 253.00 us | 339.00 us | 365.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |


## Worst ROI Frame Area Breakdown

- frame: 12
- roi_time: 884.00 us
- merged_rois: 7
- merged_roi_area: 19821
- largest_roi_area: 6474

| Rank | ROI Area | Share |
| ---: | ---: | ---: |
| 1 | 6474 | 32.66% |
| 2 | 3483 | 17.57% |
| 3 | 3350 | 16.90% |
| 4 | 2268 | 11.44% |
| 5 | 1692 | 8.53% |
| 6 | 1568 | 7.91% |
| 7 | 986 | 4.97% |


## Worst ROI Frame Timing Breakdown

- frame: 12
- roi_time: 884.00 us
- merged_rois: 7
- merged_roi_area: 19821

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 664.00 us | 6474 | 1771 | 27.35% | 364 | 1612 | 1 | 77 | 1 | 75.11% | 32.66% |
| 2 | 41.00 us | 3350 | 797 | 23.79% | 188 | 815 | 0 | 50 | 0 | 4.63% | 16.90% |
| 3 | 40.00 us | 3483 | 742 | 21.30% | 178 | 740 | 3 | 78 | 0 | 4.52% | 17.57% |
| 4 | 34.00 us | 2268 | 489 | 21.56% | 146 | 539 | 1 | 62 | 0 | 3.84% | 11.44% |
| 5 | 26.00 us | 1692 | 605 | 35.75% | 116 | 584 | 0 | 36 | 0 | 2.94% | 8.53% |
| 6 | 25.00 us | 1568 | 416 | 26.53% | 137 | 464 | 0 | 56 | 0 | 2.82% | 7.91% |
| 7 | 9.00 us | 986 | 371 | 37.62% | 86 | 303 | 2 | 32 | 1 | 1.01% | 4.97% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 27.55 ms | 82.09% | 367 | 6.01 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 33.56 ms | 24.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.80 ms | 58.29% | 72 | 2.72 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 6.52 ms | 48.00 us | 8 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 955.00 us | 71.75% | 2 | 376.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.33 ms | 166.00 us | 6 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 235.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.72% | 0.72% |
| 2 | 198.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.61% | 1.34% |
| 3 | 157.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.48% | 1.82% |
| 4 | 152.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.47% | 2.29% |
| 5 | 136.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.71% |
| 6 | 128.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.39% | 3.11% |
| 7 | 127.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.39% | 3.50% |
| 8 | 114.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.35% | 3.85% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.25 ms | 638.00 us | 522.00 us | 81.81% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 116 | 1.46 ms | 530.00 us | 422.00 us | 79.62% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 3 | 38 | 1.33 ms | 472.00 us | 382.00 us | 80.93% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 199 | 1.08 ms | 476.00 us | 343.00 us | 72.05% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 5 | 49 | 1.12 ms | 415.00 us | 331.00 us | 79.75% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 6 | 117 | 1.15 ms | 452.00 us | 328.00 us | 72.56% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 7 | 20 | 1.16 ms | 457.00 us | 324.00 us | 70.89% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 8 | 27 | 1.15 ms | 410.00 us | 317.00 us | 77.31% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 9 | 121 | 1.15 ms | 450.00 us | 306.00 us | 68.00% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 10 | 70 | 1.04 ms | 372.00 us | 296.00 us | 79.56% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |
| 11 | 163 | 1.00 ms | 371.00 us | 290.00 us | 78.16% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 150 | 993.00 us | 395.00 us | 285.00 us | 72.15% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 522.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 116 | 422.00 us | 6 | 40701 | 5 | 0 | 1 | small |
| 3 | 38 | 382.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 199 | 343.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 5 | 49 | 331.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 6 | 117 | 328.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 7 | 20 | 324.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 8 | 27 | 317.00 us | 12 | 26041 | 12 | 0 | 0 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.71 ms | 82.00 us | 32.00 us | 211.00 us |
| 4-7 | 125 | 672 | 1751330 | 20.66 ms | 165.00 us | 30.00 us | 422.00 us |
| 8-11 | 29 | 259 | 639834 | 7.61 ms | 262.00 us | 29.00 us | 522.00 us |
| 12+ | 1 | 12 | 26041 | 317.00 us | 317.00 us | 26.00 us | 317.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 13.62 us | 12.00 us | 24.00 us | 98.00 us | 14.41 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 13.50 us | 12.00 us | 24.00 us | 97.00 us | 14.28 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.26 us | 12.00 us | 22.00 us | 121.00 us | 14.03 ms |
| quad_filter | 1.75 us | 2.00 us | 3.00 us | 11.00 us | 1.85 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.1821 |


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
| 11 | 2.02 ms | on_target | 1.27 ms | 404.00 us | 347.00 us | 975.00 us | -173.00 us | 946.00 us | 653.00 us | 3123 | 9 | 9 | 25207 | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 0 | 1.70 ms | on_target | 787.00 us | 549.00 us | 367.00 us | 1.30 ms | 313.00 us | 801.00 us | 633.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 12 | 1.49 ms | on_target | 251.00 us | 358.00 us | 884.00 us | 1.51 ms | 849.00 us | 992.00 us | 116.00 us | 2932 | 7 | 7 | 19821 | 2 | 1 | 17044 | 3429 | 13182 | 433 | 16206 | 14158 | 14158 | 0 | 0 | 543 | 497 |
| 116 | 1.46 ms | on_target | 359.00 us | 566.00 us | 530.00 us | 1.54 ms | 741.00 us | 784.00 us | 470.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 38 | 1.33 ms | on_target | 255.00 us | 601.00 us | 472.00 us | 1.67 ms | 845.00 us | 749.00 us | 528.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 1.25 ms | on_target | 246.00 us | 363.00 us | 638.00 us | 1.75 ms | 854.00 us | 987.00 us | 362.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 1.18 ms | on_target | 262.00 us | 412.00 us | 503.00 us | 1.82 ms | 838.00 us | 938.00 us | 497.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 1.16 ms | on_target | 262.00 us | 441.00 us | 457.00 us | 1.84 ms | 838.00 us | 909.00 us | 543.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 1.15 ms | on_target | 254.00 us | 444.00 us | 450.00 us | 1.85 ms | 846.00 us | 906.00 us | 550.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 27 | 1.15 ms | on_target | 252.00 us | 484.00 us | 410.00 us | 1.85 ms | 848.00 us | 866.00 us | 590.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 117 | 1.15 ms | on_target | 265.00 us | 427.00 us | 452.00 us | 1.85 ms | 835.00 us | 923.00 us | 548.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 1.12 ms | on_target | 255.00 us | 448.00 us | 415.00 us | 1.88 ms | 845.00 us | 902.00 us | 585.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 1.10 ms | on_target | 261.00 us | 415.00 us | 428.00 us | 1.90 ms | 839.00 us | 935.00 us | 572.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 169 | 1.10 ms | on_target | 254.00 us | 460.00 us | 383.00 us | 1.90 ms | 846.00 us | 890.00 us | 617.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 124 | 1.09 ms | on_target | 253.00 us | 465.00 us | 377.00 us | 1.91 ms | 847.00 us | 885.00 us | 623.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 152 | 1.09 ms | on_target | 321.00 us | 440.00 us | 327.00 us | 1.91 ms | 779.00 us | 910.00 us | 673.00 us | 3552 | 8 | 8 | 21858 | 2 | 1 | 15529 | 4067 | 10974 | 488 | 14709 | 12038 | 12038 | 0 | 0 | 576 | 515 |
| 199 | 1.08 ms | on_target | 253.00 us | 351.00 us | 476.00 us | 1.92 ms | 847.00 us | 999.00 us | 524.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 28 | 1.06 ms | on_target | 258.00 us | 503.00 us | 301.00 us | 1.94 ms | 842.00 us | 847.00 us | 699.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 153 | 1.06 ms | on_target | 252.00 us | 423.00 us | 381.00 us | 1.94 ms | 848.00 us | 927.00 us | 619.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 13 | 1.04 ms | on_target | 249.00 us | 353.00 us | 439.00 us | 1.96 ms | 851.00 us | 997.00 us | 561.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 11 | 2.02 ms | on_target | 1.27 ms | 404.00 us | 347.00 us | 975.00 us | -173.00 us | 946.00 us | 653.00 us | 3123 | 9 | 9 | 25207 | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 0 | 1.70 ms | on_target | 787.00 us | 549.00 us | 367.00 us | 1.30 ms | 313.00 us | 801.00 us | 633.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 116 | 1.46 ms | on_target | 359.00 us | 566.00 us | 530.00 us | 1.54 ms | 741.00 us | 784.00 us | 470.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 152 | 1.09 ms | on_target | 321.00 us | 440.00 us | 327.00 us | 1.91 ms | 779.00 us | 910.00 us | 673.00 us | 3552 | 8 | 8 | 21858 | 2 | 1 | 15529 | 4067 | 10974 | 488 | 14709 | 12038 | 12038 | 0 | 0 | 576 | 515 |
| 2 | 1.00 ms | on_target | 312.00 us | 460.00 us | 231.00 us | 2.00 ms | 788.00 us | 890.00 us | 769.00 us | 2968 | 6 | 6 | 12247 | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |
| 59 | 795.00 us | on_target | 269.00 us | 393.00 us | 132.00 us | 2.21 ms | 831.00 us | 957.00 us | 868.00 us | 4254 | 5 | 5 | 9566 | 2 | 0 | 17434 | 4738 | 12237 | 459 | 16621 | 13230 | 13230 | 0 | 0 | 534 | 484 |
| 102 | 688.00 us | on_target | 269.00 us | 331.00 us | 88.00 us | 2.31 ms | 831.00 us | 1.02 ms | 912.00 us | 3167 | 3 | 3 | 8758 | 2 | 2 | 14286 | 3561 | 10354 | 371 | 13454 | 11150 | 11150 | 0 | 0 | 425 | 394 |
| 103 | 851.00 us | on_target | 269.00 us | 331.00 us | 250.00 us | 2.15 ms | 831.00 us | 1.02 ms | 750.00 us | 3525 | 8 | 8 | 21622 | 3 | 2 | 14604 | 3918 | 10300 | 386 | 13771 | 11119 | 11119 | 0 | 0 | 433 | 393 |
| 100 | 889.00 us | on_target | 267.00 us | 334.00 us | 287.00 us | 2.11 ms | 833.00 us | 1.02 ms | 713.00 us | 2943 | 9 | 9 | 21929 | 2 | 2 | 13495 | 3361 | 9750 | 384 | 12675 | 10599 | 10599 | 0 | 0 | 465 | 418 |
| 151 | 924.00 us | on_target | 267.00 us | 332.00 us | 324.00 us | 2.08 ms | 833.00 us | 1.02 ms | 676.00 us | 3166 | 12 | 12 | 26367 | 4 | 1 | 14787 | 3689 | 10583 | 515 | 13977 | 11698 | 11698 | 0 | 0 | 600 | 523 |
| 101 | 698.00 us | on_target | 266.00 us | 311.00 us | 119.00 us | 2.30 ms | 834.00 us | 1.04 ms | 881.00 us | 2858 | 4 | 4 | 11372 | 3 | 1 | 13334 | 3243 | 9727 | 364 | 12490 | 10511 | 10511 | 0 | 0 | 420 | 385 |
| 194 | 792.00 us | on_target | 266.00 us | 364.00 us | 162.00 us | 2.21 ms | 834.00 us | 986.00 us | 838.00 us | 3853 | 5 | 5 | 15395 | 2 | 2 | 16914 | 4426 | 11932 | 556 | 16090 | 13145 | 13145 | 0 | 0 | 657 | 573 |
| 71 | 914.00 us | on_target | 265.00 us | 391.00 us | 258.00 us | 2.09 ms | 835.00 us | 959.00 us | 742.00 us | 4170 | 8 | 8 | 18936 | 1 | 0 | 15944 | 4591 | 10960 | 393 | 15120 | 11809 | 11809 | 0 | 0 | 456 | 421 |
| 117 | 1.15 ms | on_target | 265.00 us | 427.00 us | 452.00 us | 1.85 ms | 835.00 us | 923.00 us | 548.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 192 | 780.00 us | on_target | 265.00 us | 371.00 us | 143.00 us | 2.22 ms | 835.00 us | 979.00 us | 857.00 us | 3474 | 5 | 5 | 14664 | 2 | 2 | 16089 | 4005 | 11578 | 506 | 15249 | 12692 | 12692 | 0 | 0 | 608 | 531 |
| 73 | 772.00 us | on_target | 264.00 us | 360.00 us | 147.00 us | 2.23 ms | 836.00 us | 990.00 us | 853.00 us | 3700 | 5 | 5 | 10203 | 1 | 0 | 15085 | 4136 | 10537 | 412 | 14298 | 11424 | 11424 | 0 | 0 | 475 | 436 |
| 74 | 944.00 us | on_target | 264.00 us | 361.00 us | 318.00 us | 2.06 ms | 836.00 us | 989.00 us | 682.00 us | 3538 | 10 | 9 | 22669 | 2 | 0 | 14928 | 4004 | 10487 | 437 | 14112 | 11432 | 11432 | 0 | 0 | 508 | 466 |
| 138 | 866.00 us | on_target | 264.00 us | 407.00 us | 194.00 us | 2.13 ms | 836.00 us | 943.00 us | 806.00 us | 5040 | 5 | 5 | 16328 | 2 | 1 | 18109 | 5517 | 12121 | 471 | 17305 | 13124 | 13124 | 0 | 0 | 532 | 477 |
| 193 | 910.00 us | on_target | 264.00 us | 387.00 us | 259.00 us | 2.09 ms | 836.00 us | 963.00 us | 741.00 us | 3805 | 7 | 7 | 19508 | 4 | 2 | 16845 | 4370 | 11924 | 551 | 16014 | 13125 | 13125 | 0 | 0 | 650 | 565 |
| 15 | 861.00 us | on_target | 263.00 us | 356.00 us | 242.00 us | 2.14 ms | 837.00 us | 994.00 us | 758.00 us | 3161 | 7 | 7 | 22012 | 2 | 0 | 16978 | 3638 | 12930 | 410 | 16158 | 13859 | 13859 | 0 | 0 | 519 | 477 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.33 ms | on_target | 255.00 us | 601.00 us | 472.00 us | 1.67 ms | 845.00 us | 749.00 us | 528.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 116 | 1.46 ms | on_target | 359.00 us | 566.00 us | 530.00 us | 1.54 ms | 741.00 us | 784.00 us | 470.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 0 | 1.70 ms | on_target | 787.00 us | 549.00 us | 367.00 us | 1.30 ms | 313.00 us | 801.00 us | 633.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 39 | 939.00 us | on_target | 254.00 us | 520.00 us | 164.00 us | 2.06 ms | 846.00 us | 830.00 us | 836.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 32 | 925.00 us | on_target | 254.00 us | 509.00 us | 161.00 us | 2.08 ms | 846.00 us | 841.00 us | 839.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 37 | 1.01 ms | on_target | 256.00 us | 508.00 us | 250.00 us | 1.99 ms | 844.00 us | 842.00 us | 750.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 28 | 1.06 ms | on_target | 258.00 us | 503.00 us | 301.00 us | 1.94 ms | 842.00 us | 847.00 us | 699.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 35 | 1.01 ms | on_target | 263.00 us | 492.00 us | 255.00 us | 1.99 ms | 837.00 us | 858.00 us | 745.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 30 | 1.02 ms | on_target | 255.00 us | 491.00 us | 277.00 us | 1.98 ms | 845.00 us | 859.00 us | 723.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 31 | 961.00 us | on_target | 253.00 us | 491.00 us | 216.00 us | 2.04 ms | 847.00 us | 859.00 us | 784.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 929.00 us | on_target | 251.00 us | 490.00 us | 187.00 us | 2.07 ms | 849.00 us | 860.00 us | 813.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 27 | 1.15 ms | on_target | 252.00 us | 484.00 us | 410.00 us | 1.85 ms | 848.00 us | 866.00 us | 590.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 40 | 966.00 us | on_target | 255.00 us | 483.00 us | 228.00 us | 2.03 ms | 845.00 us | 867.00 us | 772.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 33 | 939.00 us | on_target | 254.00 us | 469.00 us | 215.00 us | 2.06 ms | 846.00 us | 881.00 us | 785.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 36 | 1.03 ms | on_target | 258.00 us | 467.00 us | 304.00 us | 1.97 ms | 842.00 us | 883.00 us | 696.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 124 | 1.09 ms | on_target | 253.00 us | 465.00 us | 377.00 us | 1.91 ms | 847.00 us | 885.00 us | 623.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 34 | 1.03 ms | on_target | 253.00 us | 463.00 us | 318.00 us | 1.97 ms | 847.00 us | 887.00 us | 682.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 2 | 1.00 ms | on_target | 312.00 us | 460.00 us | 231.00 us | 2.00 ms | 788.00 us | 890.00 us | 769.00 us | 2968 | 6 | 6 | 12247 | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |
| 123 | 942.00 us | on_target | 252.00 us | 460.00 us | 228.00 us | 2.06 ms | 848.00 us | 890.00 us | 772.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 169 | 1.10 ms | on_target | 254.00 us | 460.00 us | 383.00 us | 1.90 ms | 846.00 us | 890.00 us | 617.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 12 | 1.49 ms | on_target | 251.00 us | 358.00 us | 884.00 us | 1.51 ms | 849.00 us | 992.00 us | 116.00 us | 2932 | 7 | 7 | 19821 | 2 | 1 | 17044 | 3429 | 13182 | 433 | 16206 | 14158 | 14158 | 0 | 0 | 543 | 497 |
| 3 | 1.25 ms | on_target | 246.00 us | 363.00 us | 638.00 us | 1.75 ms | 854.00 us | 987.00 us | 362.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 116 | 1.46 ms | on_target | 359.00 us | 566.00 us | 530.00 us | 1.54 ms | 741.00 us | 784.00 us | 470.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.18 ms | on_target | 262.00 us | 412.00 us | 503.00 us | 1.82 ms | 838.00 us | 938.00 us | 497.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 1.08 ms | on_target | 253.00 us | 351.00 us | 476.00 us | 1.92 ms | 847.00 us | 999.00 us | 524.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 1.33 ms | on_target | 255.00 us | 601.00 us | 472.00 us | 1.67 ms | 845.00 us | 749.00 us | 528.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 1.16 ms | on_target | 262.00 us | 441.00 us | 457.00 us | 1.84 ms | 838.00 us | 909.00 us | 543.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 117 | 1.15 ms | on_target | 265.00 us | 427.00 us | 452.00 us | 1.85 ms | 835.00 us | 923.00 us | 548.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 121 | 1.15 ms | on_target | 254.00 us | 444.00 us | 450.00 us | 1.85 ms | 846.00 us | 906.00 us | 550.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 1.04 ms | on_target | 249.00 us | 353.00 us | 439.00 us | 1.96 ms | 851.00 us | 997.00 us | 561.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 160 | 1.10 ms | on_target | 261.00 us | 415.00 us | 428.00 us | 1.90 ms | 839.00 us | 935.00 us | 572.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 49 | 1.12 ms | on_target | 255.00 us | 448.00 us | 415.00 us | 1.88 ms | 845.00 us | 902.00 us | 585.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 1.15 ms | on_target | 252.00 us | 484.00 us | 410.00 us | 1.85 ms | 848.00 us | 866.00 us | 590.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 993.00 us | on_target | 254.00 us | 343.00 us | 395.00 us | 2.01 ms | 846.00 us | 1.01 ms | 605.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 169 | 1.10 ms | on_target | 254.00 us | 460.00 us | 383.00 us | 1.90 ms | 846.00 us | 890.00 us | 617.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 153 | 1.06 ms | on_target | 252.00 us | 423.00 us | 381.00 us | 1.94 ms | 848.00 us | 927.00 us | 619.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 157 | 1.01 ms | on_target | 254.00 us | 379.00 us | 378.00 us | 1.99 ms | 846.00 us | 971.00 us | 622.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 124 | 1.09 ms | on_target | 253.00 us | 465.00 us | 377.00 us | 1.91 ms | 847.00 us | 885.00 us | 623.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 70 | 1.04 ms | on_target | 262.00 us | 406.00 us | 372.00 us | 1.96 ms | 838.00 us | 944.00 us | 628.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 163 | 1.00 ms | on_target | 253.00 us | 379.00 us | 371.00 us | 2.00 ms | 847.00 us | 971.00 us | 629.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.15 ms | on_target | 254.00 us | 444.00 us | 450.00 us | 1.85 ms | 846.00 us | 906.00 us | 550.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.25 ms | on_target | 246.00 us | 363.00 us | 638.00 us | 1.75 ms | 854.00 us | 987.00 us | 362.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.15 ms | on_target | 265.00 us | 427.00 us | 452.00 us | 1.85 ms | 835.00 us | 923.00 us | 548.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.09 ms | on_target | 253.00 us | 465.00 us | 377.00 us | 1.91 ms | 847.00 us | 885.00 us | 623.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 990.00 us | on_target | 255.00 us | 368.00 us | 366.00 us | 2.01 ms | 845.00 us | 982.00 us | 634.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 983.00 us | on_target | 253.00 us | 389.00 us | 340.00 us | 2.02 ms | 847.00 us | 961.00 us | 660.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.46 ms | on_target | 359.00 us | 566.00 us | 530.00 us | 1.54 ms | 741.00 us | 784.00 us | 470.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.18 ms | on_target | 262.00 us | 412.00 us | 503.00 us | 1.82 ms | 838.00 us | 938.00 us | 497.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 919.00 us | on_target | 254.00 us | 351.00 us | 314.00 us | 2.08 ms | 846.00 us | 999.00 us | 686.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.08 ms | on_target | 253.00 us | 351.00 us | 476.00 us | 1.92 ms | 847.00 us | 999.00 us | 524.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.10 ms | on_target | 261.00 us | 415.00 us | 428.00 us | 1.90 ms | 839.00 us | 935.00 us | 572.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.04 ms | on_target | 249.00 us | 353.00 us | 439.00 us | 1.96 ms | 851.00 us | 997.00 us | 561.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.01 ms | on_target | 254.00 us | 379.00 us | 378.00 us | 1.99 ms | 846.00 us | 971.00 us | 622.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.16 ms | on_target | 262.00 us | 441.00 us | 457.00 us | 1.84 ms | 838.00 us | 909.00 us | 543.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.12 ms | on_target | 255.00 us | 448.00 us | 415.00 us | 1.88 ms | 845.00 us | 902.00 us | 585.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.33 ms | on_target | 255.00 us | 601.00 us | 472.00 us | 1.67 ms | 845.00 us | 749.00 us | 528.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 937.00 us | on_target | 253.00 us | 347.00 us | 336.00 us | 2.06 ms | 847.00 us | 1.00 ms | 664.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 993.00 us | on_target | 254.00 us | 343.00 us | 395.00 us | 2.01 ms | 846.00 us | 1.01 ms | 605.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 897.00 us | on_target | 257.00 us | 348.00 us | 291.00 us | 2.10 ms | 843.00 us | 1.00 ms | 709.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.10 ms | on_target | 254.00 us | 460.00 us | 383.00 us | 1.90 ms | 846.00 us | 890.00 us | 617.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.33 ms | on_target | 255.00 us | 601.00 us | 472.00 us | 1.67 ms | 845.00 us | 749.00 us | 528.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 939.00 us | on_target | 254.00 us | 520.00 us | 164.00 us | 2.06 ms | 846.00 us | 830.00 us | 836.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.06 ms | on_target | 258.00 us | 503.00 us | 301.00 us | 1.94 ms | 842.00 us | 847.00 us | 699.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 929.00 us | on_target | 251.00 us | 490.00 us | 187.00 us | 2.07 ms | 849.00 us | 860.00 us | 813.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.01 ms | on_target | 256.00 us | 508.00 us | 250.00 us | 1.99 ms | 844.00 us | 842.00 us | 750.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 961.00 us | on_target | 253.00 us | 491.00 us | 216.00 us | 2.04 ms | 847.00 us | 859.00 us | 784.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.10 ms | on_target | 254.00 us | 460.00 us | 383.00 us | 1.90 ms | 846.00 us | 890.00 us | 617.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.02 ms | on_target | 255.00 us | 491.00 us | 277.00 us | 1.98 ms | 845.00 us | 859.00 us | 723.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 966.00 us | on_target | 255.00 us | 483.00 us | 228.00 us | 2.03 ms | 845.00 us | 867.00 us | 772.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.09 ms | on_target | 253.00 us | 465.00 us | 377.00 us | 1.91 ms | 847.00 us | 885.00 us | 623.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.04 ms | on_target | 253.00 us | 451.00 us | 336.00 us | 1.96 ms | 847.00 us | 899.00 us | 664.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 925.00 us | on_target | 254.00 us | 509.00 us | 161.00 us | 2.08 ms | 846.00 us | 841.00 us | 839.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 942.00 us | on_target | 252.00 us | 460.00 us | 228.00 us | 2.06 ms | 848.00 us | 890.00 us | 772.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 952.00 us | on_target | 261.00 us | 440.00 us | 250.00 us | 2.05 ms | 839.00 us | 910.00 us | 750.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.15 ms | on_target | 252.00 us | 484.00 us | 410.00 us | 1.85 ms | 848.00 us | 866.00 us | 590.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.03 ms | on_target | 258.00 us | 467.00 us | 304.00 us | 1.97 ms | 842.00 us | 883.00 us | 696.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.02 ms | on_target | 255.00 us | 438.00 us | 328.00 us | 1.98 ms | 845.00 us | 912.00 us | 672.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 952.00 us | on_target | 254.00 us | 456.00 us | 241.00 us | 2.05 ms | 846.00 us | 894.00 us | 759.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 1.01 ms | on_target | 263.00 us | 492.00 us | 255.00 us | 1.99 ms | 837.00 us | 858.00 us | 745.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 939.00 us | on_target | 254.00 us | 469.00 us | 215.00 us | 2.06 ms | 846.00 us | 881.00 us | 785.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.33 ms | on_target | 255.00 us | 601.00 us | 472.00 us | 1.67 ms | 845.00 us | 749.00 us | 528.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 939.00 us | on_target | 254.00 us | 520.00 us | 164.00 us | 2.06 ms | 846.00 us | 830.00 us | 836.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.06 ms | on_target | 258.00 us | 503.00 us | 301.00 us | 1.94 ms | 842.00 us | 847.00 us | 699.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.01 ms | on_target | 256.00 us | 508.00 us | 250.00 us | 1.99 ms | 844.00 us | 842.00 us | 750.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 929.00 us | on_target | 251.00 us | 490.00 us | 187.00 us | 2.07 ms | 849.00 us | 860.00 us | 813.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 961.00 us | on_target | 253.00 us | 491.00 us | 216.00 us | 2.04 ms | 847.00 us | 859.00 us | 784.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.02 ms | on_target | 255.00 us | 491.00 us | 277.00 us | 1.98 ms | 845.00 us | 859.00 us | 723.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.15 ms | on_target | 252.00 us | 484.00 us | 410.00 us | 1.85 ms | 848.00 us | 866.00 us | 590.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 1.01 ms | on_target | 263.00 us | 492.00 us | 255.00 us | 1.99 ms | 837.00 us | 858.00 us | 745.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 925.00 us | on_target | 254.00 us | 509.00 us | 161.00 us | 2.08 ms | 846.00 us | 841.00 us | 839.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.03 ms | on_target | 258.00 us | 467.00 us | 304.00 us | 1.97 ms | 842.00 us | 883.00 us | 696.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.03 ms | on_target | 253.00 us | 463.00 us | 318.00 us | 1.97 ms | 847.00 us | 887.00 us | 682.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 939.00 us | on_target | 254.00 us | 469.00 us | 215.00 us | 2.06 ms | 846.00 us | 881.00 us | 785.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 966.00 us | on_target | 255.00 us | 483.00 us | 228.00 us | 2.03 ms | 845.00 us | 867.00 us | 772.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.09 ms | on_target | 253.00 us | 465.00 us | 377.00 us | 1.91 ms | 847.00 us | 885.00 us | 623.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.10 ms | on_target | 254.00 us | 460.00 us | 383.00 us | 1.90 ms | 846.00 us | 890.00 us | 617.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 942.00 us | on_target | 252.00 us | 460.00 us | 228.00 us | 2.06 ms | 848.00 us | 890.00 us | 772.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 904.00 us | on_target | 259.00 us | 448.00 us | 196.00 us | 2.10 ms | 841.00 us | 902.00 us | 804.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 952.00 us | on_target | 254.00 us | 456.00 us | 241.00 us | 2.05 ms | 846.00 us | 894.00 us | 759.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 931.00 us | on_target | 254.00 us | 441.00 us | 235.00 us | 2.07 ms | 846.00 us | 909.00 us | 765.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

