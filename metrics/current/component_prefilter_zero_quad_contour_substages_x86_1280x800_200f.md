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
| estimated_total | 942.20 us | 925.71 us | 1.19 ms | 1.68 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 268.70 us | 259.71 us | 360.63 us | 633.82 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 414.18 us | 404.62 us | 539.04 us | 623.15 us |
| run_length_ccl_scan | 397.95 us | 388.24 us | 514.76 us | 602.14 us |
| run_length_ccl_finalize | 15.83 us | 15.35 us | 22.15 us | 31.95 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 15.83 us | 15.35 us | 22.15 us | 31.95 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 259.31 us | 254.14 us | 419.51 us | 803.68 us |
| roi_decode | 3.98 us | 3.53 us | 7.68 us | 14.85 us |
| roi_prefilter_candidate_decode_total | 263.45 us | 257.59 us | 427.80 us | 809.54 us |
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
| real max | 1.68 ms |
| diagnostic max without single slowest frame | 1.54 ms |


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
| total | 3 | 1.68 ms | 366.00 us | 514.00 us | 803.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2748 |
| ccl | 37 | 1.25 ms | 379.00 us | 623.00 us | 250.00 us | 23186 | 30.28% | 67.51% | 2.19% | 9 | 17349 | 9 | 17349 | 4371 | 6489 |
| roi | 3 | 1.68 ms | 366.00 us | 514.00 us | 803.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.68 ms | 514.00 us | 803.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 37 | 1.25 ms | 623.00 us | 250.00 us | 23186 | 7022 | 15655 | 509 | 30.28% | 67.51% | 2.19% | 9 | 17349 | 9 | 17349 | 4371 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.68 ms | 514.00 us | 803.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.68 ms | 366.00 us | 514.00 us | 803.00 us | 13 | 51782 | 13 | 51782 | 16368 | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 199 | 1.11 ms | 262.00 us | 363.00 us | 487.00 us | 12 | 38466 | 12 | 38466 | 7176 | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 161 | 1.13 ms | 249.00 us | 402.00 us | 481.00 us | 10 | 39430 | 10 | 39430 | 19153 | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 121 | 1.17 ms | 260.00 us | 444.00 us | 459.00 us | 12 | 62970 | 8 | 57681 | 38640 | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 13 | 1.09 ms | 261.00 us | 379.00 us | 455.00 us | 9 | 35425 | 9 | 35425 | 11934 | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 117 | 1.13 ms | 259.00 us | 429.00 us | 438.00 us | 9 | 46587 | 8 | 45267 | 29041 | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 160 | 1.08 ms | 256.00 us | 405.00 us | 417.00 us | 9 | 36760 | 8 | 35434 | 19440 | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 150 | 980.00 us | 249.00 us | 341.00 us | 389.00 us | 12 | 29676 | 12 | 29676 | 3905 | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 151 | 977.00 us | 258.00 us | 337.00 us | 381.00 us | 12 | 26367 | 12 | 26367 | 3905 | 4 | 3166 | 14787 | 24.94% | 71.56% | 3.48% |
| 77 | 976.00 us | 255.00 us | 346.00 us | 374.00 us | 12 | 27260 | 12 | 27260 | 3360 | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |
| 130 | 979.00 us | 249.00 us | 363.00 us | 367.00 us | 9 | 43921 | 9 | 43921 | 26565 | 3 | 3807 | 15991 | 27.62% | 68.76% | 3.61% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 803.00 us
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
- roi_time: 803.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 197.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 24.53% | 25.59% |
| 2 | 184.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 22.91% | 31.60% |
| 3 | 42.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 5.23% | 7.12% |
| 4 | 33.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 4.10% | 5.47% |
| 5 | 32.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.98% | 4.01% |
| 6 | 31.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.86% | 4.05% |
| 7 | 31.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 3.86% | 5.21% |
| 8 | 30.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.73% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 28.49 ms | 82.16% | 367 | 6.18 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 34.67 ms | 25.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 4.03 ms | 64.90% | 72 | 2.18 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 6.21 ms | 46.00 us | 8 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 904.00 us | 71.23% | 2 | 365.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.27 ms | 158.00 us | 5 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 197.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.58% | 0.58% |
| 2 | 188.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.56% | 1.15% |
| 3 | 184.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.55% | 1.70% |
| 4 | 171.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.51% | 2.21% |
| 5 | 162.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.48% | 2.69% |
| 6 | 147.00 us | 8610 | 2480 | 28.80% | 519 | 2325 | 2 | 68 | 0.43% | 3.13% |
| 7 | 142.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.42% | 3.56% |
| 8 | 137.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.40% | 3.97% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.68 ms | 803.00 us | 656.00 us | 81.69% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 20 | 1.54 ms | 590.00 us | 414.00 us | 70.16% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 3 | 38 | 1.32 ms | 472.00 us | 382.00 us | 80.93% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 199 | 1.11 ms | 487.00 us | 355.00 us | 72.89% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 5 | 27 | 1.19 ms | 430.00 us | 338.00 us | 78.60% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 6 | 49 | 1.11 ms | 415.00 us | 331.00 us | 79.75% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 7 | 121 | 1.17 ms | 459.00 us | 317.00 us | 69.06% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 8 | 117 | 1.13 ms | 438.00 us | 317.00 us | 72.37% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 116 | 1.11 ms | 396.00 us | 317.00 us | 80.05% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 163 | 1.02 ms | 383.00 us | 300.00 us | 78.32% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 11 | 92 | 1.28 ms | 411.00 us | 295.00 us | 71.77% | 17929 | 76.14% | 6 | 8 | 23545 | 2 |
| 12 | 70 | 1.04 ms | 370.00 us | 295.00 us | 79.72% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 656.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 20 | 414.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 3 | 38 | 382.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 199 | 355.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 5 | 27 | 338.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 6 | 49 | 331.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 7 | 121 | 317.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 8 | 117 | 317.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.90 ms | 86.00 us | 33.00 us | 215.00 us |
| 4-7 | 125 | 672 | 1751330 | 21.21 ms | 169.00 us | 31.00 us | 317.00 us |
| 8-11 | 29 | 259 | 639834 | 7.97 ms | 274.00 us | 30.00 us | 656.00 us |
| 12+ | 1 | 12 | 26041 | 338.00 us | 338.00 us | 28.00 us | 338.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 13.43 us | 12.00 us | 24.00 us | 91.00 us | 14.21 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 14.35 us | 13.00 us | 24.00 us | 103.00 us | 15.18 ms |
| quad_filter | 1.81 us | 2.00 us | 3.00 us | 15.00 us | 1.91 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2980 |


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
| 3 | 1.68 ms | on_target | 366.00 us | 514.00 us | 803.00 us | 1.32 ms | 734.00 us | 836.00 us | 197.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 20 | 1.54 ms | on_target | 356.00 us | 593.00 us | 590.00 us | 1.46 ms | 744.00 us | 757.00 us | 410.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 0 | 1.50 ms | on_target | 633.00 us | 527.00 us | 343.00 us | 1.50 ms | 467.00 us | 823.00 us | 657.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 38 | 1.32 ms | on_target | 248.00 us | 600.00 us | 472.00 us | 1.68 ms | 852.00 us | 750.00 us | 528.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 173 | 1.31 ms | on_target | 386.00 us | 539.00 us | 381.00 us | 1.69 ms | 714.00 us | 811.00 us | 619.00 us | 4671 | 12 | 12 | 27959 | 5 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |
| 92 | 1.28 ms | on_target | 349.00 us | 521.00 us | 411.00 us | 1.72 ms | 751.00 us | 829.00 us | 589.00 us | 5019 | 8 | 8 | 23545 | 2 | 2 | 17707 | 5469 | 11817 | 421 | 16897 | 12728 | 12728 | 0 | 0 | 490 | 450 |
| 111 | 1.26 ms | on_target | 347.00 us | 597.00 us | 313.00 us | 1.74 ms | 753.00 us | 753.00 us | 687.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |
| 37 | 1.25 ms | on_target | 379.00 us | 623.00 us | 250.00 us | 1.75 ms | 721.00 us | 727.00 us | 750.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 9 | 1.22 ms | on_target | 384.00 us | 476.00 us | 356.00 us | 1.78 ms | 716.00 us | 874.00 us | 644.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 | 3566 | 13197 | 487 | 16419 | 14290 | 14290 | 0 | 0 | 606 | 552 |
| 197 | 1.19 ms | on_target | 293.00 us | 481.00 us | 419.00 us | 1.81 ms | 807.00 us | 869.00 us | 581.00 us | 3736 | 9 | 9 | 27510 | 2 | 1 | 16301 | 4261 | 11526 | 514 | 15470 | 12653 | 12653 | 0 | 0 | 613 | 525 |
| 27 | 1.19 ms | on_target | 260.00 us | 502.00 us | 430.00 us | 1.81 ms | 840.00 us | 848.00 us | 570.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 115 | 1.19 ms | on_target | 391.00 us | 512.00 us | 285.00 us | 1.81 ms | 709.00 us | 838.00 us | 715.00 us | 5110 | 6 | 6 | 24125 | 2 | 2 | 19216 | 5677 | 13005 | 534 | 18392 | 14145 | 14145 | 0 | 0 | 606 | 567 |
| 60 | 1.17 ms | on_target | 298.00 us | 576.00 us | 291.00 us | 1.83 ms | 802.00 us | 774.00 us | 709.00 us | 4761 | 6 | 6 | 15492 | 2 | 0 | 18562 | 5319 | 12719 | 524 | 17750 | 13844 | 13844 | 0 | 0 | 601 | 558 |
| 121 | 1.17 ms | on_target | 260.00 us | 444.00 us | 459.00 us | 1.83 ms | 840.00 us | 906.00 us | 541.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 110 | 1.16 ms | on_target | 338.00 us | 540.00 us | 279.00 us | 1.84 ms | 762.00 us | 810.00 us | 721.00 us | 5125 | 6 | 6 | 16649 | 2 | 1 | 19721 | 5619 | 13645 | 457 | 18884 | 14634 | 14634 | 0 | 0 | 532 | 494 |
| 109 | 1.14 ms | on_target | 302.00 us | 582.00 us | 258.00 us | 1.86 ms | 798.00 us | 768.00 us | 742.00 us | 4625 | 5 | 5 | 13762 | 1 | 0 | 18573 | 5143 | 12939 | 491 | 17743 | 13981 | 13981 | 0 | 0 | 551 | 518 |
| 161 | 1.13 ms | on_target | 249.00 us | 402.00 us | 481.00 us | 1.87 ms | 851.00 us | 948.00 us | 519.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 117 | 1.13 ms | on_target | 259.00 us | 429.00 us | 438.00 us | 1.87 ms | 841.00 us | 921.00 us | 562.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 56 | 1.12 ms | on_target | 320.00 us | 508.00 us | 292.00 us | 1.88 ms | 780.00 us | 842.00 us | 708.00 us | 5157 | 10 | 10 | 20519 | 1 | 0 | 19243 | 5694 | 13058 | 491 | 18412 | 14135 | 14135 | 0 | 0 | 586 | 537 |
| 124 | 1.12 ms | on_target | 255.00 us | 473.00 us | 390.00 us | 1.88 ms | 845.00 us | 877.00 us | 610.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.50 ms | on_target | 633.00 us | 527.00 us | 343.00 us | 1.50 ms | 467.00 us | 823.00 us | 657.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 115 | 1.19 ms | on_target | 391.00 us | 512.00 us | 285.00 us | 1.81 ms | 709.00 us | 838.00 us | 715.00 us | 5110 | 6 | 6 | 24125 | 2 | 2 | 19216 | 5677 | 13005 | 534 | 18392 | 14145 | 14145 | 0 | 0 | 606 | 567 |
| 184 | 1.06 ms | on_target | 390.00 us | 486.00 us | 179.00 us | 1.94 ms | 710.00 us | 864.00 us | 821.00 us | 4119 | 5 | 5 | 14137 | 2 | 1 | 16974 | 4631 | 11844 | 499 | 16148 | 12923 | 12923 | 0 | 0 | 580 | 512 |
| 26 | 1.11 ms | on_target | 388.00 us | 554.00 us | 166.00 us | 1.89 ms | 712.00 us | 796.00 us | 834.00 us | 4563 | 5 | 5 | 11035 | 1 | 0 | 19289 | 5125 | 13663 | 501 | 18460 | 14776 | 14776 | 0 | 0 | 612 | 562 |
| 173 | 1.31 ms | on_target | 386.00 us | 539.00 us | 381.00 us | 1.69 ms | 714.00 us | 811.00 us | 619.00 us | 4671 | 12 | 12 | 27959 | 5 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |
| 9 | 1.22 ms | on_target | 384.00 us | 476.00 us | 356.00 us | 1.78 ms | 716.00 us | 874.00 us | 644.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 | 3566 | 13197 | 487 | 16419 | 14290 | 14290 | 0 | 0 | 606 | 552 |
| 37 | 1.25 ms | on_target | 379.00 us | 623.00 us | 250.00 us | 1.75 ms | 721.00 us | 727.00 us | 750.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 3 | 1.68 ms | on_target | 366.00 us | 514.00 us | 803.00 us | 1.32 ms | 734.00 us | 836.00 us | 197.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 80 | 1.07 ms | on_target | 361.00 us | 539.00 us | 167.00 us | 1.93 ms | 739.00 us | 811.00 us | 833.00 us | 4750 | 4 | 4 | 10333 | 2 | 1 | 16609 | 5184 | 11019 | 406 | 15796 | 11904 | 11904 | 0 | 0 | 479 | 434 |
| 191 | 1.06 ms | on_target | 360.00 us | 360.00 us | 342.00 us | 1.94 ms | 740.00 us | 990.00 us | 658.00 us | 3270 | 7 | 7 | 26530 | 2 | 2 | 15570 | 3835 | 11184 | 551 | 14733 | 12383 | 12383 | 0 | 0 | 648 | 565 |
| 20 | 1.54 ms | on_target | 356.00 us | 593.00 us | 590.00 us | 1.46 ms | 744.00 us | 757.00 us | 410.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 54 | 1.07 ms | on_target | 353.00 us | 460.00 us | 254.00 us | 1.93 ms | 747.00 us | 890.00 us | 746.00 us | 5330 | 7 | 7 | 17320 | 0 | 0 | 19816 | 5862 | 13480 | 474 | 19009 | 14525 | 14525 | 0 | 0 | 571 | 532 |
| 92 | 1.28 ms | on_target | 349.00 us | 521.00 us | 411.00 us | 1.72 ms | 751.00 us | 829.00 us | 589.00 us | 5019 | 8 | 8 | 23545 | 2 | 2 | 17707 | 5469 | 11817 | 421 | 16897 | 12728 | 12728 | 0 | 0 | 490 | 450 |
| 111 | 1.26 ms | on_target | 347.00 us | 597.00 us | 313.00 us | 1.74 ms | 753.00 us | 753.00 us | 687.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |
| 110 | 1.16 ms | on_target | 338.00 us | 540.00 us | 279.00 us | 1.84 ms | 762.00 us | 810.00 us | 721.00 us | 5125 | 6 | 6 | 16649 | 2 | 1 | 19721 | 5619 | 13645 | 457 | 18884 | 14634 | 14634 | 0 | 0 | 532 | 494 |
| 56 | 1.12 ms | on_target | 320.00 us | 508.00 us | 292.00 us | 1.88 ms | 780.00 us | 842.00 us | 708.00 us | 5157 | 10 | 10 | 20519 | 1 | 0 | 19243 | 5694 | 13058 | 491 | 18412 | 14135 | 14135 | 0 | 0 | 586 | 537 |
| 72 | 1.05 ms | on_target | 308.00 us | 489.00 us | 256.00 us | 1.95 ms | 792.00 us | 861.00 us | 744.00 us | 3794 | 7 | 7 | 13922 | 2 | 1 | 15065 | 4215 | 10437 | 413 | 14234 | 11316 | 11316 | 0 | 0 | 466 | 421 |
| 109 | 1.14 ms | on_target | 302.00 us | 582.00 us | 258.00 us | 1.86 ms | 798.00 us | 768.00 us | 742.00 us | 4625 | 5 | 5 | 13762 | 1 | 0 | 18573 | 5143 | 12939 | 491 | 17743 | 13981 | 13981 | 0 | 0 | 551 | 518 |
| 60 | 1.17 ms | on_target | 298.00 us | 576.00 us | 291.00 us | 1.83 ms | 802.00 us | 774.00 us | 709.00 us | 4761 | 6 | 6 | 15492 | 2 | 0 | 18562 | 5319 | 12719 | 524 | 17750 | 13844 | 13844 | 0 | 0 | 601 | 558 |
| 197 | 1.19 ms | on_target | 293.00 us | 481.00 us | 419.00 us | 1.81 ms | 807.00 us | 869.00 us | 581.00 us | 3736 | 9 | 9 | 27510 | 2 | 1 | 16301 | 4261 | 11526 | 514 | 15470 | 12653 | 12653 | 0 | 0 | 613 | 525 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 37 | 1.25 ms | on_target | 379.00 us | 623.00 us | 250.00 us | 1.75 ms | 721.00 us | 727.00 us | 750.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 38 | 1.32 ms | on_target | 248.00 us | 600.00 us | 472.00 us | 1.68 ms | 852.00 us | 750.00 us | 528.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 111 | 1.26 ms | on_target | 347.00 us | 597.00 us | 313.00 us | 1.74 ms | 753.00 us | 753.00 us | 687.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |
| 20 | 1.54 ms | on_target | 356.00 us | 593.00 us | 590.00 us | 1.46 ms | 744.00 us | 757.00 us | 410.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 109 | 1.14 ms | on_target | 302.00 us | 582.00 us | 258.00 us | 1.86 ms | 798.00 us | 768.00 us | 742.00 us | 4625 | 5 | 5 | 13762 | 1 | 0 | 18573 | 5143 | 12939 | 491 | 17743 | 13981 | 13981 | 0 | 0 | 551 | 518 |
| 60 | 1.17 ms | on_target | 298.00 us | 576.00 us | 291.00 us | 1.83 ms | 802.00 us | 774.00 us | 709.00 us | 4761 | 6 | 6 | 15492 | 2 | 0 | 18562 | 5319 | 12719 | 524 | 17750 | 13844 | 13844 | 0 | 0 | 601 | 558 |
| 26 | 1.11 ms | on_target | 388.00 us | 554.00 us | 166.00 us | 1.89 ms | 712.00 us | 796.00 us | 834.00 us | 4563 | 5 | 5 | 11035 | 1 | 0 | 19289 | 5125 | 13663 | 501 | 18460 | 14776 | 14776 | 0 | 0 | 612 | 562 |
| 110 | 1.16 ms | on_target | 338.00 us | 540.00 us | 279.00 us | 1.84 ms | 762.00 us | 810.00 us | 721.00 us | 5125 | 6 | 6 | 16649 | 2 | 1 | 19721 | 5619 | 13645 | 457 | 18884 | 14634 | 14634 | 0 | 0 | 532 | 494 |
| 80 | 1.07 ms | on_target | 361.00 us | 539.00 us | 167.00 us | 1.93 ms | 739.00 us | 811.00 us | 833.00 us | 4750 | 4 | 4 | 10333 | 2 | 1 | 16609 | 5184 | 11019 | 406 | 15796 | 11904 | 11904 | 0 | 0 | 479 | 434 |
| 173 | 1.31 ms | on_target | 386.00 us | 539.00 us | 381.00 us | 1.69 ms | 714.00 us | 811.00 us | 619.00 us | 4671 | 12 | 12 | 27959 | 5 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |
| 0 | 1.50 ms | on_target | 633.00 us | 527.00 us | 343.00 us | 1.50 ms | 467.00 us | 823.00 us | 657.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 28 | 1.10 ms | on_target | 265.00 us | 527.00 us | 311.00 us | 1.90 ms | 835.00 us | 823.00 us | 689.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 92 | 1.28 ms | on_target | 349.00 us | 521.00 us | 411.00 us | 1.72 ms | 751.00 us | 829.00 us | 589.00 us | 5019 | 8 | 8 | 23545 | 2 | 2 | 17707 | 5469 | 11817 | 421 | 16897 | 12728 | 12728 | 0 | 0 | 490 | 450 |
| 29 | 977.00 us | on_target | 262.00 us | 520.00 us | 194.00 us | 2.02 ms | 838.00 us | 830.00 us | 806.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 3 | 1.68 ms | on_target | 366.00 us | 514.00 us | 803.00 us | 1.32 ms | 734.00 us | 836.00 us | 197.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 31 | 999.00 us | on_target | 263.00 us | 514.00 us | 221.00 us | 2.00 ms | 837.00 us | 836.00 us | 779.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 115 | 1.19 ms | on_target | 391.00 us | 512.00 us | 285.00 us | 1.81 ms | 709.00 us | 838.00 us | 715.00 us | 5110 | 6 | 6 | 24125 | 2 | 2 | 19216 | 5677 | 13005 | 534 | 18392 | 14145 | 14145 | 0 | 0 | 606 | 567 |
| 50 | 963.00 us | on_target | 251.00 us | 511.00 us | 200.00 us | 2.04 ms | 849.00 us | 839.00 us | 800.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 30 | 1.06 ms | on_target | 261.00 us | 510.00 us | 290.00 us | 1.94 ms | 839.00 us | 840.00 us | 710.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 56 | 1.12 ms | on_target | 320.00 us | 508.00 us | 292.00 us | 1.88 ms | 780.00 us | 842.00 us | 708.00 us | 5157 | 10 | 10 | 20519 | 1 | 0 | 19243 | 5694 | 13058 | 491 | 18412 | 14135 | 14135 | 0 | 0 | 586 | 537 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.68 ms | on_target | 366.00 us | 514.00 us | 803.00 us | 1.32 ms | 734.00 us | 836.00 us | 197.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 20 | 1.54 ms | on_target | 356.00 us | 593.00 us | 590.00 us | 1.46 ms | 744.00 us | 757.00 us | 410.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 199 | 1.11 ms | on_target | 262.00 us | 363.00 us | 487.00 us | 1.89 ms | 838.00 us | 987.00 us | 513.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 161 | 1.13 ms | on_target | 249.00 us | 402.00 us | 481.00 us | 1.87 ms | 851.00 us | 948.00 us | 519.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 1.32 ms | on_target | 248.00 us | 600.00 us | 472.00 us | 1.68 ms | 852.00 us | 750.00 us | 528.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 1.17 ms | on_target | 260.00 us | 444.00 us | 459.00 us | 1.83 ms | 840.00 us | 906.00 us | 541.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 1.09 ms | on_target | 261.00 us | 379.00 us | 455.00 us | 1.91 ms | 839.00 us | 971.00 us | 545.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 1.13 ms | on_target | 259.00 us | 429.00 us | 438.00 us | 1.87 ms | 841.00 us | 921.00 us | 562.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 27 | 1.19 ms | on_target | 260.00 us | 502.00 us | 430.00 us | 1.81 ms | 840.00 us | 848.00 us | 570.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 197 | 1.19 ms | on_target | 293.00 us | 481.00 us | 419.00 us | 1.81 ms | 807.00 us | 869.00 us | 581.00 us | 3736 | 9 | 9 | 27510 | 2 | 1 | 16301 | 4261 | 11526 | 514 | 15470 | 12653 | 12653 | 0 | 0 | 613 | 525 |
| 160 | 1.08 ms | on_target | 256.00 us | 405.00 us | 417.00 us | 1.92 ms | 844.00 us | 945.00 us | 583.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 49 | 1.11 ms | on_target | 256.00 us | 443.00 us | 415.00 us | 1.89 ms | 844.00 us | 907.00 us | 585.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 92 | 1.28 ms | on_target | 349.00 us | 521.00 us | 411.00 us | 1.72 ms | 751.00 us | 829.00 us | 589.00 us | 5019 | 8 | 8 | 23545 | 2 | 2 | 17707 | 5469 | 11817 | 421 | 16897 | 12728 | 12728 | 0 | 0 | 490 | 450 |
| 116 | 1.11 ms | on_target | 275.00 us | 441.00 us | 396.00 us | 1.89 ms | 825.00 us | 909.00 us | 604.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 126 | 1.05 ms | on_target | 254.00 us | 400.00 us | 396.00 us | 1.95 ms | 846.00 us | 950.00 us | 604.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 124 | 1.12 ms | on_target | 255.00 us | 473.00 us | 390.00 us | 1.88 ms | 845.00 us | 877.00 us | 610.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 150 | 980.00 us | on_target | 249.00 us | 341.00 us | 389.00 us | 2.02 ms | 851.00 us | 1.01 ms | 611.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 169 | 1.10 ms | on_target | 248.00 us | 470.00 us | 385.00 us | 1.90 ms | 852.00 us | 880.00 us | 615.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 153 | 1.05 ms | on_target | 249.00 us | 414.00 us | 383.00 us | 1.95 ms | 851.00 us | 936.00 us | 617.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 163 | 1.02 ms | on_target | 255.00 us | 384.00 us | 383.00 us | 1.98 ms | 845.00 us | 966.00 us | 617.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.17 ms | on_target | 260.00 us | 444.00 us | 459.00 us | 1.83 ms | 840.00 us | 906.00 us | 541.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.68 ms | on_target | 366.00 us | 514.00 us | 803.00 us | 1.32 ms | 734.00 us | 836.00 us | 197.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.13 ms | on_target | 259.00 us | 429.00 us | 438.00 us | 1.87 ms | 841.00 us | 921.00 us | 562.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.12 ms | on_target | 255.00 us | 473.00 us | 390.00 us | 1.88 ms | 845.00 us | 877.00 us | 610.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 979.00 us | on_target | 249.00 us | 363.00 us | 367.00 us | 2.02 ms | 851.00 us | 987.00 us | 633.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 1.05 ms | on_target | 254.00 us | 400.00 us | 396.00 us | 1.95 ms | 846.00 us | 950.00 us | 604.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.11 ms | on_target | 275.00 us | 441.00 us | 396.00 us | 1.89 ms | 825.00 us | 909.00 us | 604.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.13 ms | on_target | 249.00 us | 402.00 us | 481.00 us | 1.87 ms | 851.00 us | 948.00 us | 519.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 937.00 us | on_target | 252.00 us | 365.00 us | 319.00 us | 2.06 ms | 848.00 us | 985.00 us | 681.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.11 ms | on_target | 262.00 us | 363.00 us | 487.00 us | 1.89 ms | 838.00 us | 987.00 us | 513.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.08 ms | on_target | 256.00 us | 405.00 us | 417.00 us | 1.92 ms | 844.00 us | 945.00 us | 583.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.09 ms | on_target | 261.00 us | 379.00 us | 455.00 us | 1.91 ms | 839.00 us | 971.00 us | 545.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.02 ms | on_target | 263.00 us | 391.00 us | 367.00 us | 1.98 ms | 837.00 us | 959.00 us | 633.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.54 ms | on_target | 356.00 us | 593.00 us | 590.00 us | 1.46 ms | 744.00 us | 757.00 us | 410.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.11 ms | on_target | 256.00 us | 443.00 us | 415.00 us | 1.89 ms | 844.00 us | 907.00 us | 585.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.32 ms | on_target | 248.00 us | 600.00 us | 472.00 us | 1.68 ms | 852.00 us | 750.00 us | 528.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 979.00 us | on_target | 252.00 us | 390.00 us | 336.00 us | 2.02 ms | 848.00 us | 960.00 us | 664.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 980.00 us | on_target | 249.00 us | 341.00 us | 389.00 us | 2.02 ms | 851.00 us | 1.01 ms | 611.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 940.00 us | on_target | 265.00 us | 368.00 us | 306.00 us | 2.06 ms | 835.00 us | 982.00 us | 694.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.10 ms | on_target | 248.00 us | 470.00 us | 385.00 us | 1.90 ms | 852.00 us | 880.00 us | 615.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 248.00 us | 600.00 us | 472.00 us | 1.68 ms | 852.00 us | 750.00 us | 528.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 915.00 us | on_target | 248.00 us | 507.00 us | 159.00 us | 2.08 ms | 852.00 us | 843.00 us | 841.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.10 ms | on_target | 265.00 us | 527.00 us | 311.00 us | 1.90 ms | 835.00 us | 823.00 us | 689.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 977.00 us | on_target | 262.00 us | 520.00 us | 194.00 us | 2.02 ms | 838.00 us | 830.00 us | 806.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 1.25 ms | on_target | 379.00 us | 623.00 us | 250.00 us | 1.75 ms | 721.00 us | 727.00 us | 750.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 999.00 us | on_target | 263.00 us | 514.00 us | 221.00 us | 2.00 ms | 837.00 us | 836.00 us | 779.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.10 ms | on_target | 248.00 us | 470.00 us | 385.00 us | 1.90 ms | 852.00 us | 880.00 us | 615.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.06 ms | on_target | 261.00 us | 510.00 us | 290.00 us | 1.94 ms | 839.00 us | 840.00 us | 710.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 952.00 us | on_target | 248.00 us | 480.00 us | 222.00 us | 2.05 ms | 852.00 us | 870.00 us | 778.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.12 ms | on_target | 255.00 us | 473.00 us | 390.00 us | 1.88 ms | 845.00 us | 877.00 us | 610.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.03 ms | on_target | 250.00 us | 449.00 us | 335.00 us | 1.97 ms | 850.00 us | 901.00 us | 665.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 895.00 us | on_target | 261.00 us | 502.00 us | 131.00 us | 2.10 ms | 839.00 us | 848.00 us | 869.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 946.00 us | on_target | 256.00 us | 460.00 us | 230.00 us | 2.05 ms | 844.00 us | 890.00 us | 770.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 976.00 us | on_target | 258.00 us | 460.00 us | 258.00 us | 2.02 ms | 842.00 us | 890.00 us | 742.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.19 ms | on_target | 260.00 us | 502.00 us | 430.00 us | 1.81 ms | 840.00 us | 848.00 us | 570.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.10 ms | on_target | 266.00 us | 490.00 us | 343.00 us | 1.90 ms | 834.00 us | 860.00 us | 657.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.03 ms | on_target | 253.00 us | 445.00 us | 329.00 us | 1.97 ms | 847.00 us | 905.00 us | 671.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 977.00 us | on_target | 260.00 us | 473.00 us | 243.00 us | 2.02 ms | 840.00 us | 877.00 us | 757.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 1.01 ms | on_target | 261.00 us | 496.00 us | 258.00 us | 1.99 ms | 839.00 us | 854.00 us | 742.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 972.00 us | on_target | 266.00 us | 485.00 us | 220.00 us | 2.03 ms | 834.00 us | 865.00 us | 780.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 248.00 us | 600.00 us | 472.00 us | 1.68 ms | 852.00 us | 750.00 us | 528.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 915.00 us | on_target | 248.00 us | 507.00 us | 159.00 us | 2.08 ms | 852.00 us | 843.00 us | 841.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.10 ms | on_target | 265.00 us | 527.00 us | 311.00 us | 1.90 ms | 835.00 us | 823.00 us | 689.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 1.25 ms | on_target | 379.00 us | 623.00 us | 250.00 us | 1.75 ms | 721.00 us | 727.00 us | 750.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 977.00 us | on_target | 262.00 us | 520.00 us | 194.00 us | 2.02 ms | 838.00 us | 830.00 us | 806.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 999.00 us | on_target | 263.00 us | 514.00 us | 221.00 us | 2.00 ms | 837.00 us | 836.00 us | 779.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.06 ms | on_target | 261.00 us | 510.00 us | 290.00 us | 1.94 ms | 839.00 us | 840.00 us | 710.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.19 ms | on_target | 260.00 us | 502.00 us | 430.00 us | 1.81 ms | 840.00 us | 848.00 us | 570.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 1.01 ms | on_target | 261.00 us | 496.00 us | 258.00 us | 1.99 ms | 839.00 us | 854.00 us | 742.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 895.00 us | on_target | 261.00 us | 502.00 us | 131.00 us | 2.10 ms | 839.00 us | 848.00 us | 869.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.10 ms | on_target | 266.00 us | 490.00 us | 343.00 us | 1.90 ms | 834.00 us | 860.00 us | 657.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.07 ms | on_target | 263.00 us | 483.00 us | 328.00 us | 1.93 ms | 837.00 us | 867.00 us | 672.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 972.00 us | on_target | 266.00 us | 485.00 us | 220.00 us | 2.03 ms | 834.00 us | 865.00 us | 780.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 952.00 us | on_target | 248.00 us | 480.00 us | 222.00 us | 2.05 ms | 852.00 us | 870.00 us | 778.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.12 ms | on_target | 255.00 us | 473.00 us | 390.00 us | 1.88 ms | 845.00 us | 877.00 us | 610.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.10 ms | on_target | 248.00 us | 470.00 us | 385.00 us | 1.90 ms | 852.00 us | 880.00 us | 615.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 946.00 us | on_target | 256.00 us | 460.00 us | 230.00 us | 2.05 ms | 844.00 us | 890.00 us | 770.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 963.00 us | on_target | 251.00 us | 511.00 us | 200.00 us | 2.04 ms | 849.00 us | 839.00 us | 800.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 977.00 us | on_target | 260.00 us | 473.00 us | 243.00 us | 2.02 ms | 840.00 us | 877.00 us | 757.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 1.26 ms | on_target | 347.00 us | 597.00 us | 313.00 us | 1.74 ms | 753.00 us | 753.00 us | 687.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

