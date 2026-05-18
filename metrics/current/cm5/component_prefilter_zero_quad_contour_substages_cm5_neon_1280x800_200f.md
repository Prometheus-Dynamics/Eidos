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
| estimated_total | 2.77 ms | 2.74 ms | 3.31 ms | 4.20 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 998.11 us | 1.06 ms | 1.46 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.13 ms | 1.11 ms | 1.37 ms | 1.66 ms |
| run_length_ccl_scan | 1.10 ms | 1.09 ms | 1.33 ms | 1.61 ms |
| run_length_ccl_finalize | 26.34 us | 25.89 us | 35.59 us | 52.54 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.34 us | 25.89 us | 35.59 us | 52.54 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 625.28 us | 608.89 us | 1.05 ms | 1.61 ms |
| roi_decode | 10.36 us | 9.93 us | 18.00 us | 29.82 us |
| roi_prefilter_candidate_decode_total | 636.00 us | 618.80 us | 1.06 ms | 1.62 ms |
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
| > 2.50 ms | 158 |
| > 3.00 ms | 35 |
| > 3.50 ms | 2 |
| > 4.00 ms | 1 |
| real max | 4.20 ms |
| diagnostic max without single slowest frame | 3.69 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 3 |
| ccl_bound | 4 |
| roi_bound | 9 |
| mixed | 2 |
| aggregate_under_stage_targets | 17 |
| total | 35 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 3 |
| ccl | 4 |
| roi | 9 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 1 |
| mask+ccl+roi | 1 |
| aggregate_under_stage_targets | 17 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 38 | 4.20 ms | 1.35 ms | 1.66 ms | 1.18 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| ccl | 38 | 4.20 ms | 1.35 ms | 1.66 ms | 1.18 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| roi | 3 | 3.69 ms | 999.00 us | 1.07 ms | 1.61 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 4.20 ms | 1.66 ms | 1.18 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 4.20 ms | 1.66 ms | 1.18 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.69 ms | 1.07 ms | 1.61 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.69 ms | 999.00 us | 1.07 ms | 1.61 ms | 13 | 51782 | 13 | 51782 | 16368 | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 199 | 3.39 ms | 1.02 ms | 1.05 ms | 1.32 ms | 12 | 38466 | 12 | 38466 | 7176 | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 161 | 3.42 ms | 1.04 ms | 1.17 ms | 1.22 ms | 10 | 39430 | 10 | 39430 | 19153 | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 13 | 3.14 ms | 996.00 us | 1.05 ms | 1.10 ms | 9 | 35425 | 9 | 35425 | 11934 | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.61 ms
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
- roi_time: 1.61 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 394.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.45% | 31.60% |
| 2 | 341.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.16% | 25.59% |
| 3 | 113.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.01% | 7.12% |
| 4 | 89.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.52% | 5.47% |
| 5 | 89.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.52% | 5.21% |
| 6 | 64.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.97% | 4.01% |
| 7 | 62.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.84% | 4.05% |
| 8 | 59.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.66% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 72.04 ms | 81.69% | 367 | 16.14 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 88.18 ms | 64.00 us | 28 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.14 ms | 63.19% | 72 | 5.91 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 16.05 ms | 119.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.34 ms | 70.97% | 2 | 957.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.30 ms | 412.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 500.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.59% | 0.59% |
| 2 | 429.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 1.09% |
| 3 | 419.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 1.59% |
| 4 | 394.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.06% |
| 5 | 362.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.48% |
| 6 | 343.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 2.89% |
| 7 | 341.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 3.29% |
| 8 | 305.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.36% | 3.65% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.69 ms | 1.61 ms | 1.37 ms | 85.16% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 4.20 ms | 1.18 ms | 994.00 us | 84.02% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 3.39 ms | 1.32 ms | 960.00 us | 72.72% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 3.32 ms | 1.05 ms | 875.00 us | 83.49% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 117 | 3.31 ms | 1.12 ms | 860.00 us | 76.64% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 6 | 121 | 3.45 ms | 1.15 ms | 844.00 us | 73.58% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 7 | 27 | 3.41 ms | 1.02 ms | 839.00 us | 82.01% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 8 | 20 | 3.40 ms | 1.14 ms | 836.00 us | 73.39% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 9 | 116 | 3.15 ms | 940.00 us | 798.00 us | 84.89% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 163 | 3.03 ms | 936.00 us | 769.00 us | 82.15% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 11 | 70 | 3.00 ms | 904.00 us | 758.00 us | 83.84% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |
| 12 | 24 | 3.00 ms | 891.00 us | 757.00 us | 84.96% | 19464 | 92.79% | 9 | 10 | 20976 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.37 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 994.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 960.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 875.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 117 | 860.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 6 | 121 | 844.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 7 | 27 | 839.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 8 | 20 | 836.00 us | 10 | 26715 | 9 | 1 | 0 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.65 ms | 214.00 us | 83.00 us | 494.00 us |
| 4-7 | 125 | 672 | 1751330 | 53.81 ms | 430.00 us | 80.00 us | 860.00 us |
| 8-11 | 29 | 259 | 639834 | 20.22 ms | 697.00 us | 78.00 us | 1.37 ms |
| 12+ | 1 | 12 | 26041 | 839.00 us | 839.00 us | 69.00 us | 839.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 40.11 us | 36.00 us | 71.00 us | 245.00 us | 42.44 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 33.15 us | 30.00 us | 55.00 us | 238.00 us | 35.07 ms |
| quad_filter | 3.00 us | 3.00 us | 5.00 us | 16.00 us | 3.17 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2872 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 3.26 ms | 262.00 us | 1.01 ms | 1.32 ms | 933.00 us | 93.00 us | 29.00 us | 67.00 us | 20882 | 8 | 44015 |
| 169 | 3.25 ms | 255.00 us | 996.00 us | 1.33 ms | 926.00 us | 104.00 us | 17.00 us | 74.00 us | 20835 | 12 | 29067 |
| 159 | 3.22 ms | 217.00 us | 1.05 ms | 1.21 ms | 960.00 us | 51.00 us | 142.00 us | 40.00 us | 17262 | 12 | 26828 |
| 116 | 3.15 ms | 147.00 us | 981.00 us | 1.23 ms | 940.00 us | 119.00 us | 125.00 us | 60.00 us | 18987 | 6 | 40701 |
| 153 | 3.14 ms | 139.00 us | 986.00 us | 1.20 ms | 957.00 us | 114.00 us | 155.00 us | 43.00 us | 18634 | 11 | 28666 |
| 34 | 3.12 ms | 121.00 us | 993.00 us | 1.34 ms | 785.00 us | 107.00 us | 9.00 us | 215.00 us | 21715 | 8 | 22403 |
| 168 | 3.11 ms | 114.00 us | 1.01 ms | 1.29 ms | 816.00 us | 92.00 us | 61.00 us | 184.00 us | 20310 | 10 | 25278 |
| 45 | 3.08 ms | 78.00 us | 994.00 us | 1.24 ms | 848.00 us | 106.00 us | 115.00 us | 152.00 us | 19890 | 11 | 24303 |
| 171 | 3.07 ms | 73.00 us | 997.00 us | 1.26 ms | 817.00 us | 103.00 us | 92.00 us | 183.00 us | 19474 | 9 | 23900 |
| 77 | 3.07 ms | 68.00 us | 1.06 ms | 1.08 ms | 924.00 us | 40.00 us | 267.00 us | 76.00 us | 14665 | 12 | 27260 |
| 155 | 3.05 ms | 46.00 us | 999.00 us | 1.21 ms | 840.00 us | 101.00 us | 144.00 us | 160.00 us | 18632 | 10 | 27279 |
| 56 | 3.04 ms | 43.00 us | 1.02 ms | 1.27 ms | 753.00 us | 82.00 us | 79.00 us | 247.00 us | 19243 | 10 | 20519 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 1 | 229.51 | 1195 |
| mask_excess_over_stage_target_us | 0 | 20.86 | 358 |
| ccl_excess_over_stage_target_us | 0 | 17.57 | 308 |
| roi_excess_over_stage_target_us | 0 | 55.91 | 611 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 8 |
| ccl | 12 |
| roi | 15 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 4.20 ms | mixed | 1.35 ms | 1.66 ms | 1.18 ms | -1.20 ms | -253.00 us | -308.00 us | -183.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.69 ms | roi_bound | 999.00 us | 1.07 ms | 1.61 ms | -685.00 us | 101.00 us | 276.00 us | -611.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 0 | 3.46 ms | mask_bound | 1.46 ms | 1.21 ms | 799.00 us | -465.00 us | -358.00 us | 142.00 us | 201.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 121 | 3.45 ms | roi_bound | 1.02 ms | 1.27 ms | 1.15 ms | -446.00 us | 76.00 us | 76.00 us | -147.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 161 | 3.42 ms | roi_bound | 1.04 ms | 1.17 ms | 1.22 ms | -423.00 us | 60.00 us | 184.00 us | -217.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 27 | 3.41 ms | mixed | 1.01 ms | 1.38 ms | 1.02 ms | -413.00 us | 92.00 us | -31.00 us | -23.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 20 | 3.40 ms | roi_bound | 1.04 ms | 1.22 ms | 1.14 ms | -400.00 us | 64.00 us | 126.00 us | -139.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 199 | 3.39 ms | roi_bound | 1.02 ms | 1.05 ms | 1.32 ms | -390.00 us | 80.00 us | 302.00 us | -320.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 49 | 3.32 ms | roi_bound | 981.00 us | 1.29 ms | 1.05 ms | -316.00 us | 119.00 us | 64.00 us | -48.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 117 | 3.31 ms | roi_bound | 990.00 us | 1.20 ms | 1.12 ms | -308.00 us | 110.00 us | 154.00 us | -122.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 19 | 3.28 ms | mask_bound | 1.22 ms | 1.23 ms | 831.00 us | -281.00 us | -115.00 us | 116.00 us | 169.00 us | 4210 | 9 | 9 | 26825 | 2 | 1 | 19270 | 4697 | 14125 | 448 | 18451 | 15118 | 15118 | 0 | 0 | 545 | 487 |
| 124 | 3.26 ms | aggregate_under_stage_targets | 1.01 ms | 1.32 ms | 933.00 us | -262.00 us | 93.00 us | 29.00 us | 67.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 996.00 us | 1.33 ms | 926.00 us | -255.00 us | 104.00 us | 17.00 us | 74.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 160 | 3.23 ms | roi_bound | 1.01 ms | 1.18 ms | 1.05 ms | -235.00 us | 94.00 us | 170.00 us | -47.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 159 | 3.22 ms | aggregate_under_stage_targets | 1.05 ms | 1.21 ms | 960.00 us | -217.00 us | 51.00 us | 142.00 us | 40.00 us | 4643 | 12 | 12 | 26828 | 5 | 0 | 17262 | 5303 | 11355 | 604 | 16456 | 12680 | 12680 | 0 | 0 | 721 | 660 |
| 28 | 3.21 ms | ccl_bound | 1.01 ms | 1.46 ms | 752.00 us | -215.00 us | 93.00 us | -105.00 us | 248.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 36 | 3.20 ms | ccl_bound | 1.03 ms | 1.38 ms | 777.00 us | -197.00 us | 66.00 us | -34.00 us | 223.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 116 | 3.15 ms | aggregate_under_stage_targets | 981.00 us | 1.23 ms | 940.00 us | -147.00 us | 119.00 us | 125.00 us | 60.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 13 | 3.14 ms | roi_bound | 996.00 us | 1.05 ms | 1.10 ms | -144.00 us | 104.00 us | 303.00 us | -100.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 37 | 3.14 ms | ccl_bound | 1.06 ms | 1.44 ms | 633.00 us | -139.00 us | 35.00 us | -91.00 us | 367.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 99 | 2.95 ms | on_target | 1.46 ms | 902.00 us | 584.00 us | 50.00 us | -363.00 us | 448.00 us | 416.00 us | 2946 | 8 | 8 | 17940 | 2 | 2 | 13195 | 3383 | 9398 | 414 | 12393 | 10290 | 10290 | 0 | 0 | 478 | 437 |
| 0 | 3.46 ms | mask_bound | 1.46 ms | 1.21 ms | 799.00 us | -465.00 us | -358.00 us | 142.00 us | 201.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 38 | 4.20 ms | mixed | 1.35 ms | 1.66 ms | 1.18 ms | -1.20 ms | -253.00 us | -308.00 us | -183.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 19 | 3.28 ms | mask_bound | 1.22 ms | 1.23 ms | 831.00 us | -281.00 us | -115.00 us | 116.00 us | 169.00 us | 4210 | 9 | 9 | 26825 | 2 | 1 | 19270 | 4697 | 14125 | 448 | 18451 | 15118 | 15118 | 0 | 0 | 545 | 487 |
| 57 | 2.91 ms | on_target | 1.16 ms | 1.17 ms | 580.00 us | 89.00 us | -61.00 us | 181.00 us | 420.00 us | 4514 | 7 | 7 | 16769 | 2 | 1 | 17871 | 5013 | 12373 | 485 | 17077 | 13419 | 13419 | 0 | 0 | 561 | 499 |
| 158 | 3.02 ms | mask_bound | 1.10 ms | 1.13 ms | 787.00 us | -21.00 us | -4.00 us | 221.00 us | 213.00 us | 4705 | 11 | 11 | 24990 | 5 | 0 | 17008 | 5305 | 11136 | 567 | 16191 | 12385 | 12385 | 0 | 0 | 682 | 600 |
| 198 | 2.87 ms | on_target | 1.09 ms | 1.04 ms | 732.00 us | 135.00 us | 8.00 us | 310.00 us | 268.00 us | 3541 | 7 | 7 | 24811 | 2 | 2 | 16095 | 4085 | 11481 | 529 | 15259 | 12639 | 12639 | 0 | 0 | 629 | 544 |
| 133 | 2.52 ms | on_target | 1.08 ms | 941.00 us | 501.00 us | 475.00 us | 18.00 us | 409.00 us | 499.00 us | 2872 | 6 | 6 | 16734 | 2 | 2 | 13652 | 3371 | 9788 | 493 | 12862 | 10845 | 10845 | 0 | 0 | 564 | 499 |
| 37 | 3.14 ms | ccl_bound | 1.06 ms | 1.44 ms | 633.00 us | -139.00 us | 35.00 us | -91.00 us | 367.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 97 | 2.72 ms | on_target | 1.06 ms | 971.00 us | 684.00 us | 279.00 us | 36.00 us | 379.00 us | 316.00 us | 3542 | 9 | 9 | 21375 | 2 | 1 | 14285 | 3991 | 9871 | 423 | 13473 | 10786 | 10786 | 0 | 0 | 492 | 449 |
| 77 | 3.07 ms | aggregate_under_stage_targets | 1.06 ms | 1.08 ms | 924.00 us | -68.00 us | 40.00 us | 267.00 us | 76.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 41 | 2.65 ms | on_target | 1.05 ms | 1.28 ms | 326.00 us | 346.00 us | 51.00 us | 72.00 us | 674.00 us | 5428 | 5 | 5 | 8385 | 0 | 0 | 20105 | 5976 | 13624 | 505 | 19281 | 14713 | 14713 | 0 | 0 | 584 | 548 |
| 159 | 3.22 ms | aggregate_under_stage_targets | 1.05 ms | 1.21 ms | 960.00 us | -217.00 us | 51.00 us | 142.00 us | 40.00 us | 4643 | 12 | 12 | 26828 | 5 | 0 | 17262 | 5303 | 11355 | 604 | 16456 | 12680 | 12680 | 0 | 0 | 721 | 660 |
| 118 | 2.69 ms | on_target | 1.04 ms | 1.32 ms | 330.00 us | 307.00 us | 59.00 us | 29.00 us | 670.00 us | 5604 | 4 | 4 | 10818 | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 161 | 3.42 ms | roi_bound | 1.04 ms | 1.17 ms | 1.22 ms | -423.00 us | 60.00 us | 184.00 us | -217.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 141 | 2.45 ms | on_target | 1.04 ms | 1.15 ms | 264.00 us | 552.00 us | 63.00 us | 205.00 us | 736.00 us | 4923 | 3 | 3 | 10019 | 2 | 2 | 17183 | 5419 | 11274 | 490 | 16391 | 12326 | 12326 | 0 | 0 | 562 | 496 |
| 20 | 3.40 ms | roi_bound | 1.04 ms | 1.22 ms | 1.14 ms | -400.00 us | 64.00 us | 126.00 us | -139.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 58 | 2.62 ms | on_target | 1.04 ms | 1.15 ms | 437.00 us | 378.00 us | 64.00 us | 203.00 us | 563.00 us | 4394 | 6 | 6 | 11564 | 2 | 1 | 17710 | 4902 | 12327 | 481 | 16913 | 13370 | 13370 | 0 | 0 | 562 | 508 |
| 178 | 2.95 ms | on_target | 1.04 ms | 1.21 ms | 700.00 us | 52.00 us | 64.00 us | 139.00 us | 300.00 us | 3958 | 10 | 10 | 22828 | 4 | 1 | 17335 | 4538 | 12256 | 541 | 16506 | 13452 | 13452 | 0 | 0 | 655 | 580 |
| 18 | 3.03 ms | aggregate_under_stage_targets | 1.03 ms | 1.18 ms | 814.00 us | -32.00 us | 66.00 us | 167.00 us | 186.00 us | 3879 | 9 | 9 | 25843 | 2 | 0 | 18475 | 4370 | 13650 | 455 | 17651 | 14647 | 14647 | 0 | 0 | 542 | 491 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 4.20 ms | mixed | 1.35 ms | 1.66 ms | 1.18 ms | -1.20 ms | -253.00 us | -308.00 us | -183.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.91 ms | on_target | 1.01 ms | 1.48 ms | 417.00 us | 94.00 us | 90.00 us | -127.00 us | 583.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.21 ms | ccl_bound | 1.01 ms | 1.46 ms | 752.00 us | -215.00 us | 93.00 us | -105.00 us | 248.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.14 ms | ccl_bound | 1.06 ms | 1.44 ms | 633.00 us | -139.00 us | 35.00 us | -91.00 us | 367.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.93 ms | on_target | 986.00 us | 1.42 ms | 519.00 us | 73.00 us | 114.00 us | -71.00 us | 481.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 2.90 ms | on_target | 1.01 ms | 1.42 ms | 475.00 us | 102.00 us | 93.00 us | -65.00 us | 525.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 30 | 3.09 ms | ccl_bound | 997.00 us | 1.40 ms | 694.00 us | -88.00 us | 103.00 us | -46.00 us | 306.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 36 | 3.20 ms | ccl_bound | 1.03 ms | 1.38 ms | 777.00 us | -197.00 us | 66.00 us | -34.00 us | 223.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 27 | 3.41 ms | mixed | 1.01 ms | 1.38 ms | 1.02 ms | -413.00 us | 92.00 us | -31.00 us | -23.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 32 | 2.70 ms | on_target | 990.00 us | 1.37 ms | 339.00 us | 301.00 us | 110.00 us | -19.00 us | 661.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 40 | 2.94 ms | on_target | 997.00 us | 1.37 ms | 572.00 us | 63.00 us | 103.00 us | -16.00 us | 428.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 35 | 2.98 ms | on_target | 996.00 us | 1.36 ms | 617.00 us | 24.00 us | 104.00 us | -12.00 us | 383.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.87 ms | on_target | 996.00 us | 1.34 ms | 531.00 us | 131.00 us | 104.00 us | 8.00 us | 469.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 34 | 3.12 ms | aggregate_under_stage_targets | 993.00 us | 1.34 ms | 785.00 us | -121.00 us | 107.00 us | 9.00 us | 215.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 996.00 us | 1.33 ms | 926.00 us | -255.00 us | 104.00 us | 17.00 us | 74.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 50 | 2.82 ms | on_target | 996.00 us | 1.32 ms | 499.00 us | 179.00 us | 104.00 us | 25.00 us | 501.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 118 | 2.69 ms | on_target | 1.04 ms | 1.32 ms | 330.00 us | 307.00 us | 59.00 us | 29.00 us | 670.00 us | 5604 | 4 | 4 | 10818 | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 124 | 3.26 ms | aggregate_under_stage_targets | 1.01 ms | 1.32 ms | 933.00 us | -262.00 us | 93.00 us | 29.00 us | 67.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 119 | 2.96 ms | on_target | 1.03 ms | 1.32 ms | 610.00 us | 43.00 us | 73.00 us | 31.00 us | 390.00 us | 5449 | 7 | 7 | 18711 | 2 | 0 | 19623 | 6055 | 12995 | 573 | 18787 | 14233 | 14233 | 0 | 0 | 665 | 606 |
| 123 | 2.89 ms | on_target | 998.00 us | 1.32 ms | 570.00 us | 112.00 us | 102.00 us | 31.00 us | 430.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.69 ms | roi_bound | 999.00 us | 1.07 ms | 1.61 ms | -685.00 us | 101.00 us | 276.00 us | -611.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 199 | 3.39 ms | roi_bound | 1.02 ms | 1.05 ms | 1.32 ms | -390.00 us | 80.00 us | 302.00 us | -320.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 161 | 3.42 ms | roi_bound | 1.04 ms | 1.17 ms | 1.22 ms | -423.00 us | 60.00 us | 184.00 us | -217.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 4.20 ms | mixed | 1.35 ms | 1.66 ms | 1.18 ms | -1.20 ms | -253.00 us | -308.00 us | -183.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 3.45 ms | roi_bound | 1.02 ms | 1.27 ms | 1.15 ms | -446.00 us | 76.00 us | 76.00 us | -147.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 3.40 ms | roi_bound | 1.04 ms | 1.22 ms | 1.14 ms | -400.00 us | 64.00 us | 126.00 us | -139.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 117 | 3.31 ms | roi_bound | 990.00 us | 1.20 ms | 1.12 ms | -308.00 us | 110.00 us | 154.00 us | -122.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 13 | 3.14 ms | roi_bound | 996.00 us | 1.05 ms | 1.10 ms | -144.00 us | 104.00 us | 303.00 us | -100.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 49 | 3.32 ms | roi_bound | 981.00 us | 1.29 ms | 1.05 ms | -316.00 us | 119.00 us | 64.00 us | -48.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 3.23 ms | roi_bound | 1.01 ms | 1.18 ms | 1.05 ms | -235.00 us | 94.00 us | 170.00 us | -47.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.41 ms | mixed | 1.01 ms | 1.38 ms | 1.02 ms | -413.00 us | 92.00 us | -31.00 us | -23.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 2.97 ms | on_target | 1.01 ms | 991.00 us | 968.00 us | 31.00 us | 91.00 us | 359.00 us | 32.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 159 | 3.22 ms | aggregate_under_stage_targets | 1.05 ms | 1.21 ms | 960.00 us | -217.00 us | 51.00 us | 142.00 us | 40.00 us | 4643 | 12 | 12 | 26828 | 5 | 0 | 17262 | 5303 | 11355 | 604 | 16456 | 12680 | 12680 | 0 | 0 | 721 | 660 |
| 153 | 3.14 ms | aggregate_under_stage_targets | 986.00 us | 1.20 ms | 957.00 us | -139.00 us | 114.00 us | 155.00 us | 43.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 3.15 ms | aggregate_under_stage_targets | 981.00 us | 1.23 ms | 940.00 us | -147.00 us | 119.00 us | 125.00 us | 60.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 163 | 3.03 ms | aggregate_under_stage_targets | 998.00 us | 1.09 ms | 936.00 us | -26.00 us | 102.00 us | 260.00 us | 64.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 124 | 3.26 ms | aggregate_under_stage_targets | 1.01 ms | 1.32 ms | 933.00 us | -262.00 us | 93.00 us | 29.00 us | 67.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 157 | 3.03 ms | aggregate_under_stage_targets | 1.00 ms | 1.10 ms | 933.00 us | -32.00 us | 99.00 us | 253.00 us | 67.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 996.00 us | 1.33 ms | 926.00 us | -255.00 us | 104.00 us | 17.00 us | 74.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 77 | 3.07 ms | aggregate_under_stage_targets | 1.06 ms | 1.08 ms | 924.00 us | -68.00 us | 40.00 us | 267.00 us | 76.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.45 ms | roi_bound | 1.02 ms | 1.27 ms | 1.15 ms | -446.00 us | 76.00 us | 76.00 us | -147.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.69 ms | roi_bound | 999.00 us | 1.07 ms | 1.61 ms | -685.00 us | 101.00 us | 276.00 us | -611.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.31 ms | roi_bound | 990.00 us | 1.20 ms | 1.12 ms | -308.00 us | 110.00 us | 154.00 us | -122.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.26 ms | aggregate_under_stage_targets | 1.01 ms | 1.32 ms | 933.00 us | -262.00 us | 93.00 us | 29.00 us | 67.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.97 ms | on_target | 1.00 ms | 1.05 ms | 912.00 us | 31.00 us | 99.00 us | 295.00 us | 88.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.95 ms | on_target | 985.00 us | 1.14 ms | 829.00 us | 49.00 us | 115.00 us | 214.00 us | 171.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.15 ms | aggregate_under_stage_targets | 981.00 us | 1.23 ms | 940.00 us | -147.00 us | 119.00 us | 125.00 us | 60.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.42 ms | roi_bound | 1.04 ms | 1.17 ms | 1.22 ms | -423.00 us | 60.00 us | 184.00 us | -217.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.79 ms | on_target | 981.00 us | 1.02 ms | 785.00 us | 211.00 us | 119.00 us | 328.00 us | 215.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.39 ms | roi_bound | 1.02 ms | 1.05 ms | 1.32 ms | -390.00 us | 80.00 us | 302.00 us | -320.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.23 ms | roi_bound | 1.01 ms | 1.18 ms | 1.05 ms | -235.00 us | 94.00 us | 170.00 us | -47.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.14 ms | roi_bound | 996.00 us | 1.05 ms | 1.10 ms | -144.00 us | 104.00 us | 303.00 us | -100.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.03 ms | aggregate_under_stage_targets | 1.00 ms | 1.10 ms | 933.00 us | -32.00 us | 99.00 us | 253.00 us | 67.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.40 ms | roi_bound | 1.04 ms | 1.22 ms | 1.14 ms | -400.00 us | 64.00 us | 126.00 us | -139.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.32 ms | roi_bound | 981.00 us | 1.29 ms | 1.05 ms | -316.00 us | 119.00 us | 64.00 us | -48.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 4.20 ms | mixed | 1.35 ms | 1.66 ms | 1.18 ms | -1.20 ms | -253.00 us | -308.00 us | -183.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.89 ms | on_target | 989.00 us | 1.03 ms | 865.00 us | 113.00 us | 111.00 us | 318.00 us | 135.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.97 ms | on_target | 1.01 ms | 991.00 us | 968.00 us | 31.00 us | 91.00 us | 359.00 us | 32.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.81 ms | on_target | 1.00 ms | 1.05 ms | 760.00 us | 187.00 us | 100.00 us | 297.00 us | 240.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 996.00 us | 1.33 ms | 926.00 us | -255.00 us | 104.00 us | 17.00 us | 74.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 4.20 ms | mixed | 1.35 ms | 1.66 ms | 1.18 ms | -1.20 ms | -253.00 us | -308.00 us | -183.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.91 ms | on_target | 1.01 ms | 1.48 ms | 417.00 us | 94.00 us | 90.00 us | -127.00 us | 583.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.21 ms | ccl_bound | 1.01 ms | 1.46 ms | 752.00 us | -215.00 us | 93.00 us | -105.00 us | 248.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.90 ms | on_target | 1.01 ms | 1.42 ms | 475.00 us | 102.00 us | 93.00 us | -65.00 us | 525.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.14 ms | ccl_bound | 1.06 ms | 1.44 ms | 633.00 us | -139.00 us | 35.00 us | -91.00 us | 367.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.93 ms | on_target | 986.00 us | 1.42 ms | 519.00 us | 73.00 us | 114.00 us | -71.00 us | 481.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 996.00 us | 1.33 ms | 926.00 us | -255.00 us | 104.00 us | 17.00 us | 74.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.09 ms | ccl_bound | 997.00 us | 1.40 ms | 694.00 us | -88.00 us | 103.00 us | -46.00 us | 306.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.94 ms | on_target | 997.00 us | 1.37 ms | 572.00 us | 63.00 us | 103.00 us | -16.00 us | 428.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.26 ms | aggregate_under_stage_targets | 1.01 ms | 1.32 ms | 933.00 us | -262.00 us | 93.00 us | 29.00 us | 67.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.11 ms | aggregate_under_stage_targets | 1.01 ms | 1.29 ms | 816.00 us | -114.00 us | 92.00 us | 61.00 us | 184.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.70 ms | on_target | 990.00 us | 1.37 ms | 339.00 us | 301.00 us | 110.00 us | -19.00 us | 661.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.89 ms | on_target | 998.00 us | 1.32 ms | 570.00 us | 112.00 us | 102.00 us | 31.00 us | 430.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.89 ms | on_target | 992.00 us | 1.28 ms | 612.00 us | 113.00 us | 108.00 us | 68.00 us | 388.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.41 ms | mixed | 1.01 ms | 1.38 ms | 1.02 ms | -413.00 us | 92.00 us | -31.00 us | -23.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.20 ms | ccl_bound | 1.03 ms | 1.38 ms | 777.00 us | -197.00 us | 66.00 us | -34.00 us | 223.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.07 ms | aggregate_under_stage_targets | 997.00 us | 1.26 ms | 817.00 us | -73.00 us | 103.00 us | 92.00 us | 183.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.92 ms | on_target | 998.00 us | 1.31 ms | 617.00 us | 76.00 us | 102.00 us | 42.00 us | 383.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 2.98 ms | on_target | 996.00 us | 1.36 ms | 617.00 us | 24.00 us | 104.00 us | -12.00 us | 383.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.87 ms | on_target | 996.00 us | 1.34 ms | 531.00 us | 131.00 us | 104.00 us | 8.00 us | 469.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 4.20 ms | mixed | 1.35 ms | 1.66 ms | 1.18 ms | -1.20 ms | -253.00 us | -308.00 us | -183.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.91 ms | on_target | 1.01 ms | 1.48 ms | 417.00 us | 94.00 us | 90.00 us | -127.00 us | 583.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.21 ms | ccl_bound | 1.01 ms | 1.46 ms | 752.00 us | -215.00 us | 93.00 us | -105.00 us | 248.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.14 ms | ccl_bound | 1.06 ms | 1.44 ms | 633.00 us | -139.00 us | 35.00 us | -91.00 us | 367.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.90 ms | on_target | 1.01 ms | 1.42 ms | 475.00 us | 102.00 us | 93.00 us | -65.00 us | 525.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.93 ms | on_target | 986.00 us | 1.42 ms | 519.00 us | 73.00 us | 114.00 us | -71.00 us | 481.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.09 ms | ccl_bound | 997.00 us | 1.40 ms | 694.00 us | -88.00 us | 103.00 us | -46.00 us | 306.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.41 ms | mixed | 1.01 ms | 1.38 ms | 1.02 ms | -413.00 us | 92.00 us | -31.00 us | -23.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 2.98 ms | on_target | 996.00 us | 1.36 ms | 617.00 us | 24.00 us | 104.00 us | -12.00 us | 383.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.70 ms | on_target | 990.00 us | 1.37 ms | 339.00 us | 301.00 us | 110.00 us | -19.00 us | 661.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.20 ms | ccl_bound | 1.03 ms | 1.38 ms | 777.00 us | -197.00 us | 66.00 us | -34.00 us | 223.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.12 ms | aggregate_under_stage_targets | 993.00 us | 1.34 ms | 785.00 us | -121.00 us | 107.00 us | 9.00 us | 215.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.87 ms | on_target | 996.00 us | 1.34 ms | 531.00 us | 131.00 us | 104.00 us | 8.00 us | 469.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.94 ms | on_target | 997.00 us | 1.37 ms | 572.00 us | 63.00 us | 103.00 us | -16.00 us | 428.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.26 ms | aggregate_under_stage_targets | 1.01 ms | 1.32 ms | 933.00 us | -262.00 us | 93.00 us | 29.00 us | 67.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 996.00 us | 1.33 ms | 926.00 us | -255.00 us | 104.00 us | 17.00 us | 74.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.89 ms | on_target | 998.00 us | 1.32 ms | 570.00 us | 112.00 us | 102.00 us | 31.00 us | 430.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.82 ms | on_target | 996.00 us | 1.32 ms | 499.00 us | 179.00 us | 104.00 us | 25.00 us | 501.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.92 ms | on_target | 998.00 us | 1.31 ms | 617.00 us | 76.00 us | 102.00 us | 42.00 us | 383.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.88 ms | on_target | 990.00 us | 1.28 ms | 608.00 us | 124.00 us | 110.00 us | 73.00 us | 392.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

