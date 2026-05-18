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
| estimated_total | 2.81 ms | 2.79 ms | 3.38 ms | 4.50 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.00 ms | 991.04 us | 1.07 ms | 1.30 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.15 ms | 1.14 ms | 1.40 ms | 2.39 ms |
| run_length_ccl_scan | 1.12 ms | 1.11 ms | 1.36 ms | 2.35 ms |
| run_length_ccl_finalize | 27.70 us | 27.13 us | 37.46 us | 45.81 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 27.70 us | 27.13 us | 37.46 us | 45.81 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 649.44 us | 611.52 us | 1.08 ms | 2.24 ms |
| roi_decode | 10.63 us | 9.65 us | 20.96 us | 35.02 us |
| roi_prefilter_candidate_decode_total | 660.52 us | 618.48 us | 1.09 ms | 2.26 ms |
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
| > 2.50 ms | 163 |
| > 3.00 ms | 38 |
| > 3.50 ms | 6 |
| > 4.00 ms | 3 |
| real max | 4.50 ms |
| diagnostic max without single slowest frame | 4.41 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 2 |
| ccl_bound | 5 |
| roi_bound | 10 |
| mixed | 4 |
| aggregate_under_stage_targets | 17 |
| total | 38 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 2 |
| ccl | 5 |
| roi | 10 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 4 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 17 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 38 |
| avg_zero_quad_area_share | 74.19% |
| avg_zero_quad_time_share | 69.99% |
| frames_zero_quad_area_ge_75pct | 22 |
| frames_zero_quad_time_ge_75pct | 18 |
| avg_zero_quad_rois | 7.34 |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 2 | 8.00 | 20726.00 | 21944 | 0 | 5.00 | 55.78% | 54.20% | 73.83% | 0 | 0 |
| ccl_bound | 5 | 9.60 | 19734.20 | 22403 | 34 | 8.20 | 88.65% | 77.39% | 88.46% | 30 | 3 |
| roi_bound | 10 | 10.00 | 38247.60 | 57681 | 121 | 7.40 | 70.53% | 67.75% | 85.52% | 3 | 5 |
| mixed | 4 | 11.25 | 27932.75 | 35425 | 13 | 9.25 | 86.69% | 80.94% | 91.65% | 37 | 3 |
| aggregate_under_stage_targets | 17 | 9.65 | 27509.12 | 44015 | 124 | 6.88 | 71.31% | 68.42% | 84.49% | 116 | 7 |

| Tail Shape | Diagnostic Guidance |
| --- | --- |
| `roi_bound` with high zero-quad share | Prioritize ROI no-candidate scan/setup reduction; preserve all ROIs and candidate outputs. |
| `ccl_bound` with high zero-quad share | Prioritize CCL scan/root work and ROI no-candidate cost; the frame has pressure in both full-frame and survivor-ROI work. |
| `mask_bound` with high zero-quad share | Keep mask row/write optimization separate; ROI work is secondary unless ROI time also approaches target. |
| `mixed` | Look for broad reductions across mask, CCL, and ROI; avoid single-stage shortcuts unless counts stay identical. |
| `aggregate_under_stage_targets` | Shave common overhead across stages; no single stage is solely responsible. |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 37 | 4.50 ms | 1.00 ms | 1.49 ms | 2.01 ms | 23186 | 30.28% | 67.51% | 2.19% | 9 | 17349 | 9 | 17349 | 4371 | 7 | 85.31% | 91.65% | 6489 |
| ccl | 36 | 4.19 ms | 1.02 ms | 2.39 ms | 788.00 us | 21869 | 28.91% | 68.73% | 2.35% | 11 | 21632 | 11 | 21632 | 3081 | 10 | 93.55% | 79.82% | 5786 |
| roi | 90 | 4.41 ms | 999.00 us | 1.17 ms | 2.24 ms | 15696 | 27.36% | 69.92% | 2.71% | 6 | 21176 | 6 | 21176 | 7790 | 4 | 74.22% | 79.90% | 3868 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 37 | 4.50 ms | 1.49 ms | 2.01 ms | 23186 | 7022 | 15655 | 509 | 30.28% | 67.51% | 2.19% | 9 | 17349 | 9 | 17349 | 4371 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 36 | 4.19 ms | 2.39 ms | 788.00 us | 21869 | 6324 | 15031 | 514 | 28.91% | 68.73% | 2.35% | 11 | 21632 | 11 | 21632 | 3081 | 1 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 90 | 4.41 ms | 1.17 ms | 2.24 ms | 15696 | 4295 | 10975 | 426 | 27.36% | 69.92% | 2.71% | 6 | 21176 | 6 | 21176 | 7790 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 90 | 4.41 ms | 999.00 us | 1.17 ms | 2.24 ms | 6 | 21176 | 6 | 21176 | 3529 | 7790 | 4 | 74.22% | 79.90% | 2 | 3868 | 15696 | 27.36% | 69.92% | 2.71% |
| 37 | 4.50 ms | 1.00 ms | 1.49 ms | 2.01 ms | 9 | 17349 | 9 | 17349 | 1927 | 4371 | 7 | 85.31% | 91.65% | 2 | 6489 | 23186 | 30.28% | 67.51% | 2.19% |
| 3 | 3.71 ms | 1.01 ms | 1.08 ms | 1.61 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.52% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.38 ms | 1.01 ms | 1.15 ms | 1.22 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 41.54% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.22 ms | 983.00 us | 1.04 ms | 1.20 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 76.58% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |


## Worst ROI Frame Area Breakdown

- frame: 90
- roi_time: 2.24 ms
- merged_rois: 6
- merged_roi_area: 21176
- largest_roi_area: 7790

| Rank | ROI Area | Share |
| ---: | ---: | ---: |
| 1 | 7790 | 36.78% |
| 2 | 3192 | 15.07% |
| 3 | 2756 | 13.01% |
| 4 | 2703 | 12.76% |
| 5 | 2618 | 12.36% |
| 6 | 2117 | 9.99% |


## Worst ROI Frame Timing Breakdown

- frame: 90
- roi_time: 2.24 ms
- merged_rois: 6
- merged_roi_area: 21176

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 1.21 ms | 7790 | 1659 | 21.29% | 437 | 1758 | 0 | 82 | 0 | 54.05% | 36.78% |
| 2 | 388.00 us | 2117 | 563 | 26.59% | 103 | 541 | 2 | 27 | 0 | 17.29% | 9.99% |
| 3 | 102.00 us | 3192 | 689 | 21.58% | 162 | 695 | 2 | 54 | 0 | 4.54% | 15.07% |
| 4 | 90.00 us | 2618 | 555 | 21.19% | 122 | 615 | 0 | 34 | 0 | 4.01% | 12.36% |
| 5 | 49.00 us | 2756 | 957 | 34.72% | 169 | 640 | 0 | 52 | 1 | 2.18% | 13.01% |
| 6 | 44.00 us | 2703 | 952 | 35.22% | 150 | 619 | 0 | 51 | 1 | 1.96% | 12.76% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 74.94 ms | 82.03% | 367 | 16.41 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 91.35 ms | 67.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 11.04 ms | 65.10% | 72 | 5.92 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 16.96 ms | 126.00 us | 22 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.34 ms | 70.99% | 2 | 955.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.29 ms | 411.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 1.40 ms | 990 | 364 | 36.76% | 88 | 310 | 2 | 31 | 1.57% | 1.57% |
| 2 | 1.21 ms | 7790 | 1659 | 21.29% | 437 | 1758 | 0 | 82 | 1.37% | 2.95% |
| 3 | 725.00 us | 3108 | 788 | 25.35% | 200 | 929 | 0 | 42 | 0.82% | 3.77% |
| 4 | 490.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.55% | 4.32% |
| 5 | 430.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.48% | 4.81% |
| 6 | 417.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.47% | 5.28% |
| 7 | 394.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.44% | 5.73% |
| 8 | 388.00 us | 2117 | 563 | 26.59% | 103 | 541 | 2 | 27 | 0.43% | 6.17% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 37 | 4.50 ms | 2.01 ms | 1.84 ms | 91.65% | 14801 | 85.31% | 7 | 9 | 17349 | 2 |
| 2 | 90 | 4.41 ms | 2.24 ms | 1.79 ms | 79.90% | 15717 | 74.22% | 4 | 6 | 21176 | 2 |
| 3 | 3 | 3.71 ms | 1.61 ms | 1.38 ms | 85.52% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 4 | 38 | 3.87 ms | 1.19 ms | 994.00 us | 83.74% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 5 | 199 | 3.22 ms | 1.20 ms | 919.00 us | 76.58% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 6 | 49 | 3.35 ms | 1.07 ms | 895.00 us | 83.64% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 7 | 27 | 3.43 ms | 1.03 ms | 842.00 us | 81.74% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 8 | 20 | 3.33 ms | 1.14 ms | 839.00 us | 73.92% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 9 | 121 | 3.40 ms | 1.14 ms | 834.00 us | 73.35% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 10 | 117 | 3.29 ms | 1.08 ms | 827.00 us | 76.57% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 11 | 116 | 3.18 ms | 948.00 us | 801.00 us | 84.49% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 12 | 85 | 2.83 ms | 909.00 us | 783.00 us | 86.13% | 4494 | 47.33% | 2 | 4 | 9494 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 37 | 1.84 ms | 7 | 14801 | 6 | 1 | 0 | small |
| 2 | 90 | 1.79 ms | 4 | 15717 | 3 | 1 | 0 | small |
| 3 | 3 | 1.38 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 4 | 38 | 994.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 5 | 199 | 919.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 6 | 49 | 895.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 7 | 27 | 842.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 8 | 20 | 839.00 us | 10 | 26715 | 9 | 1 | 0 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 10.37 ms | 230.00 us | 90.00 us | 783.00 us |
| 4-7 | 125 | 672 | 1751330 | 56.87 ms | 454.00 us | 84.00 us | 1.84 ms |
| 8-11 | 29 | 259 | 639834 | 20.23 ms | 697.00 us | 78.00 us | 1.38 ms |
| 12+ | 1 | 12 | 26041 | 842.00 us | 842.00 us | 70.00 us | 842.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 43.70 us | 37.00 us | 72.00 us | 1.36 ms | 46.24 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 43.35 us | 36.00 us | 72.00 us | 1.36 ms | 45.87 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 32.78 us | 30.00 us | 54.00 us | 227.00 us | 34.68 ms |
| quad_filter | 3.01 us | 3.00 us | 5.00 us | 21.00 us | 3.19 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2082 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 3.28 ms | 276.00 us | 991.00 us | 1.34 ms | 946.00 us | 109.00 us | 12.00 us | 54.00 us | 20882 | 8 | 44015 |
| 169 | 3.27 ms | 268.00 us | 997.00 us | 1.34 ms | 931.00 us | 103.00 us | 11.00 us | 69.00 us | 20835 | 12 | 29067 |
| 116 | 3.18 ms | 176.00 us | 996.00 us | 1.23 ms | 948.00 us | 104.00 us | 120.00 us | 52.00 us | 18987 | 6 | 40701 |
| 171 | 3.14 ms | 138.00 us | 1.00 ms | 1.29 ms | 850.00 us | 98.00 us | 64.00 us | 150.00 us | 19474 | 9 | 23900 |
| 168 | 3.12 ms | 116.00 us | 987.00 us | 1.30 ms | 825.00 us | 113.00 us | 47.00 us | 175.00 us | 20310 | 10 | 25278 |
| 45 | 3.11 ms | 107.00 us | 993.00 us | 1.25 ms | 859.00 us | 107.00 us | 97.00 us | 141.00 us | 19890 | 11 | 24303 |
| 155 | 3.09 ms | 93.00 us | 989.00 us | 1.24 ms | 859.00 us | 111.00 us | 107.00 us | 141.00 us | 18632 | 10 | 27279 |
| 173 | 3.07 ms | 72.00 us | 1.01 ms | 1.19 ms | 876.00 us | 89.00 us | 165.00 us | 124.00 us | 17435 | 12 | 27959 |
| 92 | 3.06 ms | 64.00 us | 1.09 ms | 1.17 ms | 798.00 us | 6.00 us | 179.00 us | 202.00 us | 17707 | 8 | 23545 |
| 113 | 3.04 ms | 45.00 us | 1.02 ms | 1.27 ms | 754.00 us | 78.00 us | 82.00 us | 246.00 us | 19526 | 8 | 23637 |
| 157 | 3.04 ms | 44.00 us | 986.00 us | 1.11 ms | 950.00 us | 114.00 us | 243.00 us | 50.00 us | 16723 | 12 | 34474 |
| 51 | 3.04 ms | 42.00 us | 1.09 ms | 1.28 ms | 671.00 us | 13.00 us | 66.00 us | 329.00 us | 20016 | 8 | 18143 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 3 | 310.42 | 1503 |
| mask_excess_over_stage_target_us | 0 | 9.08 | 202 |
| ccl_excess_over_stage_target_us | 0 | 50.29 | 1037 |
| roi_excess_over_stage_target_us | 0 | 108.58 | 1244 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 9 |
| ccl | 15 |
| roi | 14 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 37 | 4.50 ms | mixed | 1.00 ms | 1.49 ms | 2.01 ms | -1.50 ms | 96.00 us | -137.00 us | -1.01 ms | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 91.65% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 90 | 4.41 ms | roi_bound | 999.00 us | 1.17 ms | 2.24 ms | -1.41 ms | 101.00 us | 184.00 us | -1.24 ms | 3868 | 6 | 6 | 21176 | 4 | 74.22% | 79.90% | 2 | 1 | 15696 | 4295 | 10975 | 426 | 14894 | 11883 | 11883 | 0 | 0 | 482 | 427 |
| 36 | 4.19 ms | ccl_bound | 1.02 ms | 2.39 ms | 788.00 us | -1.19 ms | 84.00 us | -1.04 ms | 212.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.82% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 38 | 3.87 ms | mixed | 1.02 ms | 1.66 ms | 1.19 ms | -871.00 us | 79.00 us | -312.00 us | -187.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.74% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.71 ms | roi_bound | 1.01 ms | 1.08 ms | 1.61 ms | -708.00 us | 87.00 us | 266.00 us | -610.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.52% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 13 | 3.60 ms | mixed | 994.00 us | 1.48 ms | 1.12 ms | -598.00 us | 106.00 us | -133.00 us | -121.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.63% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 27 | 3.43 ms | mixed | 1.00 ms | 1.40 ms | 1.03 ms | -432.00 us | 99.00 us | -50.00 us | -30.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.74% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 3.40 ms | roi_bound | 979.00 us | 1.28 ms | 1.14 ms | -401.00 us | 121.00 us | 66.00 us | -137.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.35% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 160 | 3.38 ms | roi_bound | 1.01 ms | 1.32 ms | 1.04 ms | -378.00 us | 91.00 us | 26.00 us | -45.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.04% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 161 | 3.38 ms | roi_bound | 1.01 ms | 1.15 ms | 1.22 ms | -377.00 us | 87.00 us | 205.00 us | -218.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.54% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 49 | 3.35 ms | roi_bound | 985.00 us | 1.29 ms | 1.07 ms | -348.00 us | 115.00 us | 57.00 us | -70.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.64% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 20 | 3.33 ms | roi_bound | 980.00 us | 1.22 ms | 1.14 ms | -331.00 us | 120.00 us | 135.00 us | -135.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.92% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 34 | 3.30 ms | ccl_bound | 1.02 ms | 1.37 ms | 910.00 us | -298.00 us | 79.00 us | -17.00 us | 90.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.95% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 153 | 3.29 ms | roi_bound | 1.01 ms | 1.24 ms | 1.04 ms | -291.00 us | 88.00 us | 109.00 us | -37.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 67.50% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 117 | 3.29 ms | roi_bound | 1.00 ms | 1.20 ms | 1.08 ms | -286.00 us | 99.00 us | 146.00 us | -80.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.57% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 991.00 us | 1.34 ms | 946.00 us | -276.00 us | 109.00 us | 12.00 us | 54.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.02% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 997.00 us | 1.34 ms | 931.00 us | -268.00 us | 103.00 us | 11.00 us | 69.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.71% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 0 | 3.24 ms | mask_bound | 1.24 ms | 1.20 ms | 791.00 us | -236.00 us | -143.00 us | 148.00 us | 209.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.83% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 28 | 3.23 ms | ccl_bound | 998.00 us | 1.47 ms | 762.00 us | -232.00 us | 102.00 us | -121.00 us | 238.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.44% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 199 | 3.22 ms | roi_bound | 983.00 us | 1.04 ms | 1.20 ms | -222.00 us | 117.00 us | 312.00 us | -200.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.58% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 193 | 3.04 ms | mask_bound | 1.30 ms | 1.15 ms | 584.00 us | -39.00 us | -202.00 us | 198.00 us | 416.00 us | 3805 | 7 | 7 | 19508 | 3 | 30.17% | 34.58% | 4 | 2 | 16845 | 4370 | 11924 | 551 | 16014 | 13125 | 13125 | 0 | 0 | 650 | 565 |
| 93 | 2.79 ms | on_target | 1.27 ms | 1.25 ms | 268.00 us | 215.00 us | -172.00 us | 105.00 us | 732.00 us | 5188 | 4 | 4 | 10258 | 1 | 18.16% | 19.77% | 3 | 2 | 18169 | 5662 | 12065 | 442 | 17343 | 13012 | 13012 | 0 | 0 | 505 | 474 |
| 0 | 3.24 ms | mask_bound | 1.24 ms | 1.20 ms | 791.00 us | -236.00 us | -143.00 us | 148.00 us | 209.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.83% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 131 | 3.00 ms | on_target | 1.16 ms | 1.03 ms | 806.00 us | 5.00 us | -59.00 us | 321.00 us | 194.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 61.91% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 71 | 2.83 ms | on_target | 1.10 ms | 1.07 ms | 653.00 us | 175.00 us | -3.00 us | 282.00 us | 347.00 us | 4170 | 8 | 8 | 18936 | 7 | 88.08% | 80.24% | 1 | 0 | 15944 | 4591 | 10960 | 393 | 15120 | 11809 | 11809 | 0 | 0 | 456 | 421 |
| 14 | 2.98 ms | on_target | 1.09 ms | 1.05 ms | 831.00 us | 21.00 us | 6.00 us | 297.00 us | 169.00 us | 2919 | 9 | 9 | 26186 | 8 | 77.14% | 75.21% | 1 | 0 | 16538 | 3396 | 12706 | 436 | 15723 | 13676 | 13676 | 0 | 0 | 534 | 477 |
| 92 | 3.06 ms | aggregate_under_stage_targets | 1.09 ms | 1.17 ms | 798.00 us | -64.00 us | 6.00 us | 179.00 us | 202.00 us | 5019 | 8 | 8 | 23545 | 6 | 76.14% | 74.43% | 2 | 2 | 17707 | 5469 | 11817 | 421 | 16897 | 12728 | 12728 | 0 | 0 | 490 | 450 |
| 51 | 3.04 ms | aggregate_under_stage_targets | 1.09 ms | 1.28 ms | 671.00 us | -42.00 us | 13.00 us | 66.00 us | 329.00 us | 5086 | 8 | 8 | 18143 | 6 | 84.70% | 77.94% | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 133 | 2.52 ms | on_target | 1.09 ms | 933.00 us | 499.00 us | 481.00 us | 14.00 us | 417.00 us | 501.00 us | 2872 | 6 | 6 | 16734 | 4 | 59.42% | 65.33% | 2 | 2 | 13652 | 3371 | 9788 | 493 | 12862 | 10845 | 10845 | 0 | 0 | 564 | 499 |
| 33 | 3.00 ms | on_target | 1.07 ms | 1.38 ms | 553.00 us | 0 ns | 30.00 us | -26.00 us | 447.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.89% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 109 | 2.73 ms | on_target | 1.07 ms | 1.23 ms | 433.00 us | 266.00 us | 33.00 us | 116.00 us | 567.00 us | 4625 | 5 | 5 | 13762 | 4 | 77.21% | 72.74% | 1 | 0 | 18573 | 5143 | 12939 | 491 | 17743 | 13981 | 13981 | 0 | 0 | 551 | 518 |
| 132 | 2.41 ms | on_target | 1.06 ms | 956.00 us | 390.00 us | 588.00 us | 35.00 us | 394.00 us | 610.00 us | 3074 | 5 | 5 | 13836 | 3 | 51.28% | 57.69% | 2 | 2 | 13915 | 3556 | 9893 | 466 | 13109 | 10893 | 10893 | 0 | 0 | 534 | 482 |
| 152 | 2.81 ms | on_target | 1.06 ms | 1.04 ms | 699.00 us | 195.00 us | 40.00 us | 305.00 us | 301.00 us | 3552 | 8 | 8 | 21858 | 6 | 69.74% | 67.23% | 2 | 1 | 15529 | 4067 | 10974 | 488 | 14709 | 12038 | 12038 | 0 | 0 | 576 | 515 |
| 72 | 2.62 ms | on_target | 1.06 ms | 1.02 ms | 539.00 us | 385.00 us | 44.00 us | 331.00 us | 461.00 us | 3794 | 7 | 7 | 13922 | 5 | 70.20% | 67.53% | 2 | 1 | 15065 | 4215 | 10437 | 413 | 14234 | 11316 | 11316 | 0 | 0 | 466 | 421 |
| 114 | 2.79 ms | on_target | 1.05 ms | 1.26 ms | 477.00 us | 211.00 us | 52.00 us | 87.00 us | 523.00 us | 5362 | 6 | 6 | 15559 | 4 | 58.94% | 65.40% | 2 | 0 | 19517 | 5919 | 13072 | 526 | 18687 | 14197 | 14197 | 0 | 0 | 599 | 557 |
| 172 | 2.92 ms | on_target | 1.04 ms | 1.29 ms | 587.00 us | 82.00 us | 55.00 us | 64.00 us | 413.00 us | 5044 | 7 | 7 | 19249 | 4 | 43.21% | 48.55% | 3 | 1 | 18059 | 5558 | 11969 | 532 | 17264 | 13101 | 13101 | 0 | 0 | 600 | 514 |
| 91 | 2.52 ms | on_target | 1.04 ms | 1.17 ms | 308.00 us | 480.00 us | 58.00 us | 181.00 us | 692.00 us | 4830 | 4 | 4 | 9908 | 2 | 55.65% | 48.05% | 2 | 1 | 17386 | 5258 | 11722 | 406 | 16554 | 12596 | 12596 | 0 | 0 | 468 | 428 |
| 108 | 2.75 ms | on_target | 1.04 ms | 1.13 ms | 581.00 us | 250.00 us | 61.00 us | 221.00 us | 419.00 us | 3930 | 7 | 7 | 18933 | 4 | 50.21% | 52.49% | 3 | 2 | 16881 | 4412 | 12018 | 451 | 16047 | 12990 | 12990 | 0 | 0 | 521 | 482 |
| 112 | 2.99 ms | on_target | 1.04 ms | 1.30 ms | 651.00 us | 12.00 us | 61.00 us | 53.00 us | 349.00 us | 5611 | 5 | 5 | 22176 | 3 | 70.93% | 71.27% | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 66 | 2.63 ms | on_target | 1.03 ms | 1.21 ms | 389.00 us | 365.00 us | 67.00 us | 138.00 us | 611.00 us | 5093 | 6 | 6 | 11299 | 4 | 69.86% | 67.09% | 2 | 0 | 18283 | 5530 | 12323 | 430 | 17466 | 13238 | 13238 | 0 | 0 | 485 | 437 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 36 | 4.19 ms | ccl_bound | 1.02 ms | 2.39 ms | 788.00 us | -1.19 ms | 84.00 us | -1.04 ms | 212.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.82% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 38 | 3.87 ms | mixed | 1.02 ms | 1.66 ms | 1.19 ms | -871.00 us | 79.00 us | -312.00 us | -187.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.74% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.92 ms | on_target | 1.01 ms | 1.50 ms | 416.00 us | 77.00 us | 89.00 us | -146.00 us | 584.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.58% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 37 | 4.50 ms | mixed | 1.00 ms | 1.49 ms | 2.01 ms | -1.50 ms | 96.00 us | -137.00 us | -1.01 ms | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 91.65% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 13 | 3.60 ms | mixed | 994.00 us | 1.48 ms | 1.12 ms | -598.00 us | 106.00 us | -133.00 us | -121.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.63% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 28 | 3.23 ms | ccl_bound | 998.00 us | 1.47 ms | 762.00 us | -232.00 us | 102.00 us | -121.00 us | 238.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.44% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.91 ms | on_target | 981.00 us | 1.45 ms | 479.00 us | 93.00 us | 119.00 us | -96.00 us | 521.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.62% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.96 ms | on_target | 984.00 us | 1.44 ms | 529.00 us | 43.00 us | 116.00 us | -92.00 us | 471.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.34% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.09 ms | ccl_bound | 976.00 us | 1.42 ms | 702.00 us | -94.00 us | 124.00 us | -65.00 us | 298.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.46% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.43 ms | mixed | 1.00 ms | 1.40 ms | 1.03 ms | -432.00 us | 99.00 us | -50.00 us | -30.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.74% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 40 | 2.96 ms | on_target | 991.00 us | 1.40 ms | 576.00 us | 36.00 us | 109.00 us | -46.00 us | 424.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.31% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 35 | 3.06 ms | ccl_bound | 1.01 ms | 1.39 ms | 665.00 us | -62.00 us | 93.00 us | -39.00 us | 335.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.28% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.71 ms | on_target | 976.00 us | 1.39 ms | 346.00 us | 290.00 us | 124.00 us | -37.00 us | 654.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.86% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 33 | 3.00 ms | on_target | 1.07 ms | 1.38 ms | 553.00 us | 0 ns | 30.00 us | -26.00 us | 447.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.89% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 34 | 3.30 ms | ccl_bound | 1.02 ms | 1.37 ms | 910.00 us | -298.00 us | 79.00 us | -17.00 us | 90.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.95% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 997.00 us | 1.34 ms | 931.00 us | -268.00 us | 103.00 us | 11.00 us | 69.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.71% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 991.00 us | 1.34 ms | 946.00 us | -276.00 us | 109.00 us | 12.00 us | 54.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.02% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 123 | 2.90 ms | on_target | 989.00 us | 1.33 ms | 574.00 us | 102.00 us | 111.00 us | 16.00 us | 426.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.58% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 52 | 2.82 ms | on_target | 1.02 ms | 1.33 ms | 466.00 us | 176.00 us | 75.00 us | 18.00 us | 534.00 us | 5111 | 6 | 6 | 10659 | 3 | 57.51% | 49.78% | 3 | 0 | 19970 | 5638 | 13860 | 472 | 19176 | 14902 | 14902 | 0 | 0 | 570 | 527 |
| 120 | 2.90 ms | on_target | 973.00 us | 1.33 ms | 599.00 us | 100.00 us | 127.00 us | 24.00 us | 401.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.64% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 90 | 4.41 ms | roi_bound | 999.00 us | 1.17 ms | 2.24 ms | -1.41 ms | 101.00 us | 184.00 us | -1.24 ms | 3868 | 6 | 6 | 21176 | 4 | 74.22% | 79.90% | 2 | 1 | 15696 | 4295 | 10975 | 426 | 14894 | 11883 | 11883 | 0 | 0 | 482 | 427 |
| 37 | 4.50 ms | mixed | 1.00 ms | 1.49 ms | 2.01 ms | -1.50 ms | 96.00 us | -137.00 us | -1.01 ms | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 91.65% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 3 | 3.71 ms | roi_bound | 1.01 ms | 1.08 ms | 1.61 ms | -708.00 us | 87.00 us | 266.00 us | -610.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.52% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.38 ms | roi_bound | 1.01 ms | 1.15 ms | 1.22 ms | -377.00 us | 87.00 us | 205.00 us | -218.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.54% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.22 ms | roi_bound | 983.00 us | 1.04 ms | 1.20 ms | -222.00 us | 117.00 us | 312.00 us | -200.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.58% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.87 ms | mixed | 1.02 ms | 1.66 ms | 1.19 ms | -871.00 us | 79.00 us | -312.00 us | -187.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.74% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 3.40 ms | roi_bound | 979.00 us | 1.28 ms | 1.14 ms | -401.00 us | 121.00 us | 66.00 us | -137.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.35% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 3.33 ms | roi_bound | 980.00 us | 1.22 ms | 1.14 ms | -331.00 us | 120.00 us | 135.00 us | -135.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.92% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 3.60 ms | mixed | 994.00 us | 1.48 ms | 1.12 ms | -598.00 us | 106.00 us | -133.00 us | -121.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.63% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.29 ms | roi_bound | 1.00 ms | 1.20 ms | 1.08 ms | -286.00 us | 99.00 us | 146.00 us | -80.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.57% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 3.35 ms | roi_bound | 985.00 us | 1.29 ms | 1.07 ms | -348.00 us | 115.00 us | 57.00 us | -70.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.64% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 3.38 ms | roi_bound | 1.01 ms | 1.32 ms | 1.04 ms | -378.00 us | 91.00 us | 26.00 us | -45.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.04% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 153 | 3.29 ms | roi_bound | 1.01 ms | 1.24 ms | 1.04 ms | -291.00 us | 88.00 us | 109.00 us | -37.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 67.50% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 27 | 3.43 ms | mixed | 1.00 ms | 1.40 ms | 1.03 ms | -432.00 us | 99.00 us | -50.00 us | -30.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.74% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 2.98 ms | on_target | 997.00 us | 1.00 ms | 978.00 us | 21.00 us | 103.00 us | 347.00 us | 22.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.09% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 986.00 us | 1.11 ms | 950.00 us | -44.00 us | 114.00 us | 243.00 us | 50.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 60.42% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 116 | 3.18 ms | aggregate_under_stage_targets | 996.00 us | 1.23 ms | 948.00 us | -176.00 us | 104.00 us | 120.00 us | 52.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.49% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 991.00 us | 1.34 ms | 946.00 us | -276.00 us | 109.00 us | 12.00 us | 54.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.02% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 163 | 3.02 ms | aggregate_under_stage_targets | 978.00 us | 1.10 ms | 938.00 us | -18.00 us | 122.00 us | 249.00 us | 62.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 82.19% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 997.00 us | 1.34 ms | 931.00 us | -268.00 us | 103.00 us | 11.00 us | 69.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.71% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.40 ms | roi_bound | 979.00 us | 1.28 ms | 1.14 ms | -401.00 us | 121.00 us | 66.00 us | -137.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.35% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.71 ms | roi_bound | 1.01 ms | 1.08 ms | 1.61 ms | -708.00 us | 87.00 us | 266.00 us | -610.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.52% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.29 ms | roi_bound | 1.00 ms | 1.20 ms | 1.08 ms | -286.00 us | 99.00 us | 146.00 us | -80.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.57% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 991.00 us | 1.34 ms | 946.00 us | -276.00 us | 109.00 us | 12.00 us | 54.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.02% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 3.00 ms | on_target | 1.01 ms | 1.07 ms | 918.00 us | 5.00 us | 94.00 us | 280.00 us | 82.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 65.35% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.97 ms | on_target | 998.00 us | 1.14 ms | 835.00 us | 26.00 us | 102.00 us | 211.00 us | 165.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 57.72% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.18 ms | aggregate_under_stage_targets | 996.00 us | 1.23 ms | 948.00 us | -176.00 us | 104.00 us | 120.00 us | 52.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.49% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.38 ms | roi_bound | 1.01 ms | 1.15 ms | 1.22 ms | -377.00 us | 87.00 us | 205.00 us | -218.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.54% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 3.00 ms | on_target | 1.16 ms | 1.03 ms | 806.00 us | 5.00 us | -59.00 us | 321.00 us | 194.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 61.91% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.22 ms | roi_bound | 983.00 us | 1.04 ms | 1.20 ms | -222.00 us | 117.00 us | 312.00 us | -200.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.58% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.38 ms | roi_bound | 1.01 ms | 1.32 ms | 1.04 ms | -378.00 us | 91.00 us | 26.00 us | -45.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.04% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.60 ms | mixed | 994.00 us | 1.48 ms | 1.12 ms | -598.00 us | 106.00 us | -133.00 us | -121.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.63% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 986.00 us | 1.11 ms | 950.00 us | -44.00 us | 114.00 us | 243.00 us | 50.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 60.42% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.33 ms | roi_bound | 980.00 us | 1.22 ms | 1.14 ms | -331.00 us | 120.00 us | 135.00 us | -135.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.92% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.35 ms | roi_bound | 985.00 us | 1.29 ms | 1.07 ms | -348.00 us | 115.00 us | 57.00 us | -70.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.64% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.87 ms | mixed | 1.02 ms | 1.66 ms | 1.19 ms | -871.00 us | 79.00 us | -312.00 us | -187.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.74% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.90 ms | on_target | 978.00 us | 1.03 ms | 887.00 us | 100.00 us | 122.00 us | 316.00 us | 113.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 86.47% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.98 ms | on_target | 997.00 us | 1.00 ms | 978.00 us | 21.00 us | 103.00 us | 347.00 us | 22.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.09% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.76 ms | on_target | 986.00 us | 1.03 ms | 739.00 us | 243.00 us | 114.00 us | 319.00 us | 261.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 52.90% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 997.00 us | 1.34 ms | 931.00 us | -268.00 us | 103.00 us | 11.00 us | 69.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.71% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.87 ms | mixed | 1.02 ms | 1.66 ms | 1.19 ms | -871.00 us | 79.00 us | -312.00 us | -187.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.74% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.92 ms | on_target | 1.01 ms | 1.50 ms | 416.00 us | 77.00 us | 89.00 us | -146.00 us | 584.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.58% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 998.00 us | 1.47 ms | 762.00 us | -232.00 us | 102.00 us | -121.00 us | 238.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.44% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.91 ms | on_target | 981.00 us | 1.45 ms | 479.00 us | 93.00 us | 119.00 us | -96.00 us | 521.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.62% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 4.50 ms | mixed | 1.00 ms | 1.49 ms | 2.01 ms | -1.50 ms | 96.00 us | -137.00 us | -1.01 ms | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 91.65% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.96 ms | on_target | 984.00 us | 1.44 ms | 529.00 us | 43.00 us | 116.00 us | -92.00 us | 471.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.34% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 997.00 us | 1.34 ms | 931.00 us | -268.00 us | 103.00 us | 11.00 us | 69.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.71% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.09 ms | ccl_bound | 976.00 us | 1.42 ms | 702.00 us | -94.00 us | 124.00 us | -65.00 us | 298.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.46% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.96 ms | on_target | 991.00 us | 1.40 ms | 576.00 us | 36.00 us | 109.00 us | -46.00 us | 424.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.31% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 991.00 us | 1.34 ms | 946.00 us | -276.00 us | 109.00 us | 12.00 us | 54.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.02% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.12 ms | aggregate_under_stage_targets | 987.00 us | 1.30 ms | 825.00 us | -116.00 us | 113.00 us | 47.00 us | 175.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.54% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.71 ms | on_target | 976.00 us | 1.39 ms | 346.00 us | 290.00 us | 124.00 us | -37.00 us | 654.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.86% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.90 ms | on_target | 989.00 us | 1.33 ms | 574.00 us | 102.00 us | 111.00 us | 16.00 us | 426.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.58% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.93 ms | on_target | 986.00 us | 1.30 ms | 643.00 us | 74.00 us | 114.00 us | 54.00 us | 357.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 53.18% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.43 ms | mixed | 1.00 ms | 1.40 ms | 1.03 ms | -432.00 us | 99.00 us | -50.00 us | -30.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.74% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 4.19 ms | ccl_bound | 1.02 ms | 2.39 ms | 788.00 us | -1.19 ms | 84.00 us | -1.04 ms | 212.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.82% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.14 ms | aggregate_under_stage_targets | 1.00 ms | 1.29 ms | 850.00 us | -138.00 us | 98.00 us | 64.00 us | 150.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.64% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.90 ms | on_target | 973.00 us | 1.33 ms | 599.00 us | 100.00 us | 127.00 us | 24.00 us | 401.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.64% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.06 ms | ccl_bound | 1.01 ms | 1.39 ms | 665.00 us | -62.00 us | 93.00 us | -39.00 us | 335.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.28% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 3.00 ms | on_target | 1.07 ms | 1.38 ms | 553.00 us | 0 ns | 30.00 us | -26.00 us | 447.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.89% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.87 ms | mixed | 1.02 ms | 1.66 ms | 1.19 ms | -871.00 us | 79.00 us | -312.00 us | -187.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.74% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.92 ms | on_target | 1.01 ms | 1.50 ms | 416.00 us | 77.00 us | 89.00 us | -146.00 us | 584.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.58% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 998.00 us | 1.47 ms | 762.00 us | -232.00 us | 102.00 us | -121.00 us | 238.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.44% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 4.50 ms | mixed | 1.00 ms | 1.49 ms | 2.01 ms | -1.50 ms | 96.00 us | -137.00 us | -1.01 ms | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 91.65% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.91 ms | on_target | 981.00 us | 1.45 ms | 479.00 us | 93.00 us | 119.00 us | -96.00 us | 521.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.62% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.96 ms | on_target | 984.00 us | 1.44 ms | 529.00 us | 43.00 us | 116.00 us | -92.00 us | 471.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.34% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.09 ms | ccl_bound | 976.00 us | 1.42 ms | 702.00 us | -94.00 us | 124.00 us | -65.00 us | 298.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.46% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.43 ms | mixed | 1.00 ms | 1.40 ms | 1.03 ms | -432.00 us | 99.00 us | -50.00 us | -30.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.74% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.06 ms | ccl_bound | 1.01 ms | 1.39 ms | 665.00 us | -62.00 us | 93.00 us | -39.00 us | 335.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 74.28% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.71 ms | on_target | 976.00 us | 1.39 ms | 346.00 us | 290.00 us | 124.00 us | -37.00 us | 654.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.86% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 4.19 ms | ccl_bound | 1.02 ms | 2.39 ms | 788.00 us | -1.19 ms | 84.00 us | -1.04 ms | 212.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 79.82% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.30 ms | ccl_bound | 1.02 ms | 1.37 ms | 910.00 us | -298.00 us | 79.00 us | -17.00 us | 90.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.95% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 3.00 ms | on_target | 1.07 ms | 1.38 ms | 553.00 us | 0 ns | 30.00 us | -26.00 us | 447.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.89% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.96 ms | on_target | 991.00 us | 1.40 ms | 576.00 us | 36.00 us | 109.00 us | -46.00 us | 424.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.31% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 991.00 us | 1.34 ms | 946.00 us | -276.00 us | 109.00 us | 12.00 us | 54.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.02% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 997.00 us | 1.34 ms | 931.00 us | -268.00 us | 103.00 us | 11.00 us | 69.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.71% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.90 ms | on_target | 989.00 us | 1.33 ms | 574.00 us | 102.00 us | 111.00 us | 16.00 us | 426.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.58% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.79 ms | on_target | 980.00 us | 1.31 ms | 507.00 us | 206.00 us | 120.00 us | 44.00 us | 493.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.35% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.90 ms | on_target | 973.00 us | 1.33 ms | 599.00 us | 100.00 us | 127.00 us | 24.00 us | 401.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.64% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.89 ms | on_target | 991.00 us | 1.30 ms | 605.00 us | 106.00 us | 109.00 us | 53.00 us | 395.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 70.41% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

