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
| estimated_total | 2.78 ms | 2.75 ms | 3.37 ms | 3.89 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.00 ms | 990.09 us | 1.06 ms | 1.29 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.15 ms | 1.12 ms | 1.41 ms | 2.03 ms |
| run_length_ccl_scan | 1.12 ms | 1.09 ms | 1.37 ms | 1.98 ms |
| run_length_ccl_finalize | 26.71 us | 26.15 us | 35.91 us | 46.11 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.71 us | 26.15 us | 35.91 us | 46.11 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 632.93 us | 609.63 us | 1.09 ms | 1.61 ms |
| roi_decode | 10.65 us | 9.87 us | 19.98 us | 42.41 us |
| roi_prefilter_candidate_decode_total | 644.12 us | 619.98 us | 1.10 ms | 1.62 ms |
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
| > 2.50 ms | 161 |
| > 3.00 ms | 43 |
| > 3.50 ms | 3 |
| > 4.00 ms | 0 |
| real max | 3.89 ms |
| diagnostic max without single slowest frame | 3.80 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 2 |
| ccl_bound | 9 |
| roi_bound | 11 |
| mixed | 3 |
| aggregate_under_stage_targets | 18 |
| total | 43 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 2 |
| ccl | 9 |
| roi | 11 |
| mask+ccl | 1 |
| mask+roi | 0 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 18 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 43 |
| avg_zero_quad_area_share | 76.10% |
| avg_zero_quad_time_share | 70.70% |
| frames_zero_quad_area_ge_75pct | 27 |
| frames_zero_quad_time_ge_75pct | 22 |
| avg_zero_quad_rois | 7.44 |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 2 | 9.00 | 20635.50 | 21944 | 0 | 7.00 | 81.33% | 74.48% | 75.14% | 68 | 1 |
| ccl_bound | 9 | 9.00 | 18787.22 | 29067 | 169 | 7.00 | 82.66% | 74.86% | 82.00% | 36 | 7 |
| roi_bound | 11 | 10.36 | 38363.55 | 57681 | 121 | 8.00 | 74.24% | 69.24% | 90.04% | 9 | 5 |
| mixed | 3 | 11.67 | 25469.67 | 30351 | 38 | 10.33 | 94.69% | 84.26% | 86.78% | 30 | 3 |
| aggregate_under_stage_targets | 18 | 9.72 | 28537.33 | 44015 | 124 | 6.89 | 70.29% | 66.83% | 84.42% | 116 | 6 |

## Per-Cause Max Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound max_area | 0 | 3.23 ms | 1.25 ms | 1.19 ms | 791.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 73.83% | 3389 |
| mask_bound max_zero_quad_time | 68 | 3.05 ms | 1.10 ms | 1.27 ms | 676.00 us | 18358 | 31.22% | 66.36% | 2.40% | 9 | 19327 | 9 | 19327 | 3600 | 7 | 81.28% | 75.14% | 5284 |
| ccl_bound max_area | 169 | 3.44 ms | 1.02 ms | 1.46 ms | 961.00 us | 20835 | 32.91% | 64.43% | 2.64% | 12 | 29067 | 12 | 29067 | 4828 | 7 | 51.43% | 55.77% | 6277 |
| ccl_bound max_zero_quad_time | 36 | 3.14 ms | 993.00 us | 1.38 ms | 767.00 us | 21869 | 28.91% | 68.73% | 2.35% | 11 | 21632 | 11 | 21632 | 3081 | 10 | 93.55% | 82.00% | 5786 |
| roi_bound max_area | 121 | 3.41 ms | 1.00 ms | 1.28 ms | 1.13 ms | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 6 | 88.21% | 73.29% | 5549 |
| roi_bound max_zero_quad_time | 9 | 3.49 ms | 998.00 us | 1.06 ms | 1.43 ms | 17250 | 20.67% | 76.50% | 2.82% | 10 | 24264 | 10 | 24264 | 3780 | 9 | 95.93% | 90.04% | 3014 |
| mixed max_area | 38 | 3.89 ms | 989.00 us | 1.72 ms | 1.18 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.40% | 7905 |
| mixed max_zero_quad_time | 30 | 3.47 ms | 1.29 ms | 1.46 ms | 719.00 us | 22296 | 30.74% | 66.91% | 2.34% | 8 | 17452 | 8 | 17452 | 3420 | 8 | 100.00% | 86.78% | 6244 |
| aggregate_under_stage_targets max_area | 124 | 3.27 ms | 988.00 us | 1.34 ms | 940.00 us | 20882 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 2 | 11.90% | 19.25% | 6118 |
| aggregate_under_stage_targets max_zero_quad_time | 116 | 3.17 ms | 986.00 us | 1.23 ms | 950.00 us | 18987 | 29.55% | 67.74% | 2.70% | 6 | 40701 | 6 | 40701 | 28270 | 6 | 100.00% | 84.42% | 5045 |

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
| total | 38 | 3.89 ms | 989.00 us | 1.72 ms | 1.18 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.40% | 7905 |
| ccl | 28 | 3.80 ms | 976.00 us | 2.02 ms | 802.00 us | 23457 | 31.15% | 66.42% | 2.41% | 11 | 20305 | 11 | 20305 | 3354 | 9 | 88.97% | 78.80% | 6691 |
| roi | 3 | 3.70 ms | 1.01 ms | 1.08 ms | 1.61 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.77% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.89 ms | 1.72 ms | 1.18 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 28 | 3.80 ms | 2.02 ms | 802.00 us | 23457 | 7308 | 15582 | 567 | 31.15% | 66.42% | 2.41% | 11 | 20305 | 11 | 20305 | 3354 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.70 ms | 1.08 ms | 1.61 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.70 ms | 1.01 ms | 1.08 ms | 1.61 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.77% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 9 | 3.49 ms | 998.00 us | 1.06 ms | 1.43 ms | 10 | 24264 | 10 | 24264 | 2426 | 3780 | 9 | 95.93% | 90.04% | 1 | 3014 | 17250 | 20.67% | 76.50% | 2.82% |
| 161 | 3.35 ms | 983.00 us | 1.14 ms | 1.23 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 42.28% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.23 ms | 984.00 us | 1.02 ms | 1.22 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 76.89% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.21 ms | 1.05 ms | 1.05 ms | 1.11 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 66.63% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 150 | 3.05 ms | 1.02 ms | 1.00 ms | 1.03 ms | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 74.48% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |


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
| 1 | 395.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.53% | 31.60% |
| 2 | 342.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.24% | 25.59% |
| 3 | 115.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.14% | 7.12% |
| 4 | 90.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.59% | 5.47% |
| 5 | 87.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.40% | 5.21% |
| 6 | 66.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.09% | 4.01% |
| 7 | 62.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.85% | 4.05% |
| 8 | 60.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.72% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 73.09 ms | 81.84% | 367 | 16.21 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 89.31 ms | 65.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.07 ms | 63.11% | 72 | 5.88 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 15.96 ms | 119.00 us | 20 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.33 ms | 70.90% | 2 | 957.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.29 ms | 411.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 625.00 us | 2650 | 625 | 23.58% | 160 | 705 | 1 | 52 | 0.73% | 0.73% |
| 2 | 491.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 1.30% |
| 3 | 430.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 1.80% |
| 4 | 418.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.48% | 2.29% |
| 5 | 395.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.75% |
| 6 | 364.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 3.18% |
| 7 | 342.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 3.58% |
| 8 | 341.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.39% | 3.98% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.70 ms | 1.61 ms | 1.38 ms | 85.77% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 9 | 3.49 ms | 1.43 ms | 1.28 ms | 90.04% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |
| 3 | 38 | 3.89 ms | 1.18 ms | 996.00 us | 84.40% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 199 | 3.23 ms | 1.22 ms | 935.00 us | 76.89% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 5 | 49 | 3.41 ms | 1.11 ms | 922.00 us | 83.06% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 6 | 27 | 3.42 ms | 1.03 ms | 844.00 us | 81.62% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 20 | 3.35 ms | 1.13 ms | 837.00 us | 73.93% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 8 | 121 | 3.41 ms | 1.13 ms | 829.00 us | 73.29% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 117 | 3.29 ms | 1.09 ms | 829.00 us | 76.33% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 10 | 116 | 3.17 ms | 950.00 us | 802.00 us | 84.42% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 163 | 3.01 ms | 935.00 us | 767.00 us | 82.03% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 150 | 3.05 ms | 1.03 ms | 765.00 us | 74.48% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.38 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 9 | 1.28 ms | 9 | 23278 | 9 | 0 | 0 | small |
| 3 | 38 | 996.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 199 | 935.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 5 | 49 | 922.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 6 | 27 | 844.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 20 | 837.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 8 | 121 | 829.00 us | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.73 ms | 216.00 us | 84.00 us | 497.00 us |
| 4-7 | 125 | 672 | 1751330 | 54.13 ms | 433.00 us | 80.00 us | 829.00 us |
| 8-11 | 29 | 259 | 639834 | 20.79 ms | 716.00 us | 80.00 us | 1.38 ms |
| 12+ | 1 | 12 | 26041 | 844.00 us | 844.00 us | 70.00 us | 844.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 40.68 us | 36.00 us | 70.00 us | 566.00 us | 43.04 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 40.34 us | 36.00 us | 69.00 us | 565.00 us | 42.68 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 33.57 us | 31.00 us | 55.00 us | 230.00 us | 35.52 ms |
| quad_filter | 2.91 us | 3.00 us | 5.00 us | 17.00 us | 3.08 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2813 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 3.27 ms | 273.00 us | 988.00 us | 1.34 ms | 940.00 us | 112.00 us | 7.00 us | 60.00 us | 20882 | 8 | 44015 |
| 168 | 3.23 ms | 226.00 us | 1.06 ms | 1.32 ms | 840.00 us | 37.00 us | 28.00 us | 160.00 us | 20310 | 10 | 25278 |
| 153 | 3.19 ms | 185.00 us | 998.00 us | 1.21 ms | 976.00 us | 102.00 us | 140.00 us | 24.00 us | 18634 | 11 | 28666 |
| 116 | 3.17 ms | 169.00 us | 986.00 us | 1.23 ms | 950.00 us | 114.00 us | 118.00 us | 50.00 us | 18987 | 6 | 40701 |
| 11 | 3.15 ms | 147.00 us | 1.09 ms | 1.18 ms | 880.00 us | 12.00 us | 173.00 us | 120.00 us | 17709 | 9 | 25207 |
| 171 | 3.12 ms | 118.00 us | 1.01 ms | 1.28 ms | 832.00 us | 93.00 us | 71.00 us | 168.00 us | 19474 | 9 | 23900 |
| 45 | 3.09 ms | 89.00 us | 978.00 us | 1.24 ms | 866.00 us | 122.00 us | 106.00 us | 134.00 us | 19890 | 11 | 24303 |
| 70 | 3.06 ms | 58.00 us | 1.03 ms | 1.13 ms | 897.00 us | 68.00 us | 222.00 us | 103.00 us | 17116 | 10 | 25338 |
| 155 | 3.05 ms | 47.00 us | 979.00 us | 1.22 ms | 849.00 us | 121.00 us | 133.00 us | 151.00 us | 18632 | 10 | 27279 |
| 48 | 3.04 ms | 45.00 us | 1.03 ms | 1.35 ms | 668.00 us | 72.00 us | 2.00 us | 332.00 us | 20139 | 8 | 18476 |
| 157 | 3.04 ms | 39.00 us | 994.00 us | 1.11 ms | 936.00 us | 106.00 us | 243.00 us | 64.00 us | 16723 | 12 | 34474 |
| 47 | 3.03 ms | 31.00 us | 1.03 ms | 1.25 ms | 742.00 us | 67.00 us | 95.00 us | 258.00 us | 19770 | 8 | 20622 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 1 | 216.56 | 886 |
| mask_excess_over_stage_target_us | 0 | 7.95 | 194 |
| ccl_excess_over_stage_target_us | 0 | 48.88 | 675 |
| roi_excess_over_stage_target_us | 0 | 54.49 | 610 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 12 |
| ccl | 16 |
| roi | 15 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.89 ms | mixed | 989.00 us | 1.72 ms | 1.18 ms | -886.00 us | 111.00 us | -366.00 us | -180.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.40% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 28 | 3.80 ms | ccl_bound | 976.00 us | 2.02 ms | 802.00 us | -804.00 us | 124.00 us | -675.00 us | 198.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 78.80% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 3 | 3.70 ms | roi_bound | 1.01 ms | 1.08 ms | 1.61 ms | -703.00 us | 88.00 us | 269.00 us | -610.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.77% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 9 | 3.49 ms | roi_bound | 998.00 us | 1.06 ms | 1.43 ms | -489.00 us | 102.00 us | 286.00 us | -426.00 us | 3014 | 10 | 10 | 24264 | 9 | 95.93% | 90.04% | 1 | 0 | 17250 | 3566 | 13197 | 487 | 16419 | 14290 | 14290 | 0 | 0 | 606 | 552 |
| 30 | 3.47 ms | mixed | 1.29 ms | 1.46 ms | 719.00 us | -470.00 us | -194.00 us | -107.00 us | 281.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 86.78% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 169 | 3.44 ms | ccl_bound | 1.02 ms | 1.46 ms | 961.00 us | -443.00 us | 75.00 us | -106.00 us | 39.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.77% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 27 | 3.42 ms | mixed | 988.00 us | 1.40 ms | 1.03 ms | -422.00 us | 112.00 us | -49.00 us | -34.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.62% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 3.41 ms | roi_bound | 1.00 ms | 1.28 ms | 1.13 ms | -411.00 us | 99.00 us | 72.00 us | -131.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.29% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 3.41 ms | roi_bound | 1.00 ms | 1.29 ms | 1.11 ms | -407.00 us | 98.00 us | 56.00 us | -110.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.06% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 46 | 3.37 ms | ccl_bound | 983.00 us | 1.77 ms | 610.00 us | -369.00 us | 117.00 us | -424.00 us | 390.00 us | 4640 | 7 | 7 | 16349 | 5 | 85.69% | 77.54% | 2 | 0 | 19906 | 5183 | 14196 | 527 | 19106 | 15316 | 15316 | 0 | 0 | 593 | 543 |
| 161 | 3.35 ms | roi_bound | 983.00 us | 1.14 ms | 1.23 ms | -355.00 us | 117.00 us | 212.00 us | -232.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 42.28% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 3.35 ms | roi_bound | 1.00 ms | 1.21 ms | 1.13 ms | -345.00 us | 97.00 us | 141.00 us | -132.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.93% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 117 | 3.29 ms | roi_bound | 980.00 us | 1.23 ms | 1.09 ms | -293.00 us | 120.00 us | 124.00 us | -86.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.33% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 988.00 us | 1.34 ms | 940.00 us | -273.00 us | 112.00 us | 7.00 us | 60.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.25% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.23 ms | aggregate_under_stage_targets | 1.06 ms | 1.32 ms | 840.00 us | -226.00 us | 37.00 us | 28.00 us | 160.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 65.95% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 0 | 3.23 ms | mask_bound | 1.25 ms | 1.19 ms | 791.00 us | -225.00 us | -145.00 us | 163.00 us | 209.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.83% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 199 | 3.23 ms | roi_bound | 984.00 us | 1.02 ms | 1.22 ms | -225.00 us | 116.00 us | 327.00 us | -216.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.89% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 34 | 3.22 ms | ccl_bound | 1.03 ms | 1.38 ms | 799.00 us | -216.00 us | 65.00 us | -31.00 us | 201.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.08% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 13 | 3.21 ms | roi_bound | 1.05 ms | 1.05 ms | 1.11 ms | -215.00 us | 50.00 us | 300.00 us | -115.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.63% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 160 | 3.20 ms | roi_bound | 983.00 us | 1.17 ms | 1.04 ms | -196.00 us | 117.00 us | 182.00 us | -44.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.96% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 30 | 3.47 ms | mixed | 1.29 ms | 1.46 ms | 719.00 us | -470.00 us | -194.00 us | -107.00 us | 281.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 86.78% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 32 | 3.00 ms | on_target | 1.26 ms | 1.41 ms | 334.00 us | 0 ns | -157.00 us | -57.00 us | 666.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.92% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 0 | 3.23 ms | mask_bound | 1.25 ms | 1.19 ms | 791.00 us | -225.00 us | -145.00 us | 163.00 us | 209.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.83% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 68 | 3.05 ms | mask_bound | 1.10 ms | 1.27 ms | 676.00 us | -48.00 us | -3.00 us | 82.00 us | 324.00 us | 5284 | 9 | 9 | 19327 | 7 | 81.28% | 75.14% | 2 | 1 | 18358 | 5732 | 12184 | 442 | 17522 | 13124 | 13124 | 0 | 0 | 498 | 448 |
| 128 | 2.64 ms | on_target | 1.10 ms | 1.08 ms | 464.00 us | 358.00 us | 4.00 us | 269.00 us | 536.00 us | 4123 | 5 | 5 | 14079 | 4 | 73.15% | 72.62% | 1 | 1 | 16119 | 4606 | 11055 | 458 | 15301 | 12055 | 12055 | 0 | 0 | 542 | 483 |
| 11 | 3.15 ms | aggregate_under_stage_targets | 1.09 ms | 1.18 ms | 880.00 us | -147.00 us | 12.00 us | 173.00 us | 120.00 us | 3123 | 9 | 9 | 25207 | 7 | 69.29% | 65.34% | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 188 | 2.42 ms | on_target | 1.07 ms | 1.05 ms | 296.00 us | 585.00 us | 29.00 us | 303.00 us | 704.00 us | 3792 | 4 | 4 | 11980 | 2 | 30.93% | 40.20% | 2 | 2 | 16131 | 4335 | 11275 | 521 | 15307 | 12422 | 12422 | 0 | 0 | 626 | 543 |
| 129 | 2.82 ms | on_target | 1.07 ms | 1.09 ms | 671.00 us | 176.00 us | 34.00 us | 264.00 us | 329.00 us | 3975 | 8 | 8 | 19659 | 5 | 58.85% | 63.48% | 3 | 2 | 16175 | 4483 | 11198 | 494 | 15348 | 12265 | 12265 | 0 | 0 | 573 | 508 |
| 29 | 3.00 ms | ccl_bound | 1.06 ms | 1.44 ms | 494.00 us | -4.00 us | 35.00 us | -93.00 us | 506.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 79.95% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 111 | 2.97 ms | on_target | 1.06 ms | 1.29 ms | 609.00 us | 33.00 us | 37.00 us | 56.00 us | 391.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 70.27% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |
| 168 | 3.23 ms | aggregate_under_stage_targets | 1.06 ms | 1.32 ms | 840.00 us | -226.00 us | 37.00 us | 28.00 us | 160.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 65.95% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 109 | 2.68 ms | on_target | 1.06 ms | 1.20 ms | 421.00 us | 321.00 us | 38.00 us | 155.00 us | 579.00 us | 4625 | 5 | 5 | 13762 | 4 | 77.21% | 73.63% | 1 | 0 | 18573 | 5143 | 12939 | 491 | 17743 | 13981 | 13981 | 0 | 0 | 551 | 518 |
| 10 | 3.02 ms | aggregate_under_stage_targets | 1.06 ms | 1.12 ms | 840.00 us | -23.00 us | 39.00 us | 228.00 us | 160.00 us | 3236 | 9 | 9 | 24033 | 7 | 67.44% | 66.19% | 2 | 0 | 17833 | 3834 | 13444 | 555 | 17012 | 14665 | 14665 | 0 | 0 | 666 | 598 |
| 88 | 2.64 ms | on_target | 1.06 ms | 973.00 us | 605.00 us | 363.00 us | 42.00 us | 377.00 us | 395.00 us | 3313 | 7 | 7 | 18019 | 5 | 71.14% | 72.39% | 2 | 1 | 14476 | 3749 | 10331 | 396 | 13683 | 11207 | 11207 | 0 | 0 | 480 | 436 |
| 13 | 3.21 ms | roi_bound | 1.05 ms | 1.05 ms | 1.11 ms | -215.00 us | 50.00 us | 300.00 us | -115.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.63% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 149 | 2.71 ms | on_target | 1.05 ms | 1.01 ms | 642.00 us | 295.00 us | 51.00 us | 338.00 us | 358.00 us | 3189 | 7 | 7 | 22281 | 4 | 59.64% | 57.78% | 3 | 1 | 14648 | 3812 | 10259 | 577 | 13838 | 11529 | 11529 | 0 | 0 | 693 | 623 |
| 31 | 3.01 ms | ccl_bound | 1.05 ms | 1.43 ms | 534.00 us | -13.00 us | 53.00 us | -81.00 us | 466.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 79.21% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 4 | 2.70 ms | on_target | 1.04 ms | 1.07 ms | 587.00 us | 302.00 us | 56.00 us | 284.00 us | 413.00 us | 2664 | 8 | 8 | 15958 | 6 | 88.60% | 80.23% | 2 | 0 | 17673 | 3174 | 14009 | 490 | 16826 | 15081 | 15081 | 0 | 0 | 582 | 510 |
| 192 | 2.44 ms | on_target | 1.04 ms | 1.04 ms | 357.00 us | 561.00 us | 59.00 us | 310.00 us | 643.00 us | 3474 | 5 | 5 | 14664 | 3 | 36.86% | 48.45% | 2 | 2 | 16089 | 4005 | 11578 | 506 | 15249 | 12692 | 12692 | 0 | 0 | 608 | 531 |
| 34 | 3.22 ms | ccl_bound | 1.03 ms | 1.38 ms | 799.00 us | -216.00 us | 65.00 us | -31.00 us | 201.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.08% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 28 | 3.80 ms | ccl_bound | 976.00 us | 2.02 ms | 802.00 us | -804.00 us | 124.00 us | -675.00 us | 198.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 78.80% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 46 | 3.37 ms | ccl_bound | 983.00 us | 1.77 ms | 610.00 us | -369.00 us | 117.00 us | -424.00 us | 390.00 us | 4640 | 7 | 7 | 16349 | 5 | 85.69% | 77.54% | 2 | 0 | 19906 | 5183 | 14196 | 527 | 19106 | 15316 | 15316 | 0 | 0 | 593 | 543 |
| 38 | 3.89 ms | mixed | 989.00 us | 1.72 ms | 1.18 ms | -886.00 us | 111.00 us | -366.00 us | -180.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.40% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.89 ms | on_target | 978.00 us | 1.49 ms | 415.00 us | 112.00 us | 122.00 us | -144.00 us | 585.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.98% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 30 | 3.47 ms | mixed | 1.29 ms | 1.46 ms | 719.00 us | -470.00 us | -194.00 us | -107.00 us | 281.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 86.78% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 169 | 3.44 ms | ccl_bound | 1.02 ms | 1.46 ms | 961.00 us | -443.00 us | 75.00 us | -106.00 us | 39.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.77% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 37 | 3.07 ms | ccl_bound | 987.00 us | 1.45 ms | 629.00 us | -71.00 us | 113.00 us | -104.00 us | 371.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.78% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 3.00 ms | ccl_bound | 1.06 ms | 1.44 ms | 494.00 us | -4.00 us | 35.00 us | -93.00 us | 506.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 79.95% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 3.01 ms | ccl_bound | 1.05 ms | 1.43 ms | 534.00 us | -13.00 us | 53.00 us | -81.00 us | 466.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 79.21% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 32 | 3.00 ms | on_target | 1.26 ms | 1.41 ms | 334.00 us | 0 ns | -157.00 us | -57.00 us | 666.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.92% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 27 | 3.42 ms | mixed | 988.00 us | 1.40 ms | 1.03 ms | -422.00 us | 112.00 us | -49.00 us | -34.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.62% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.00 ms | ccl_bound | 989.00 us | 1.38 ms | 629.00 us | -4.00 us | 111.00 us | -34.00 us | 371.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.69% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 36 | 3.14 ms | ccl_bound | 993.00 us | 1.38 ms | 767.00 us | -143.00 us | 107.00 us | -32.00 us | 233.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.00% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.22 ms | ccl_bound | 1.03 ms | 1.38 ms | 799.00 us | -216.00 us | 65.00 us | -31.00 us | 201.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.08% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.93 ms | on_target | 997.00 us | 1.38 ms | 557.00 us | 67.00 us | 103.00 us | -28.00 us | 443.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.22% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.96 ms | on_target | 993.00 us | 1.37 ms | 588.00 us | 45.00 us | 107.00 us | -23.00 us | 412.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 71.25% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 48 | 3.04 ms | aggregate_under_stage_targets | 1.03 ms | 1.35 ms | 668.00 us | -45.00 us | 72.00 us | 2.00 us | 332.00 us | 5097 | 8 | 8 | 18476 | 6 | 86.20% | 77.09% | 2 | 1 | 20139 | 5620 | 14033 | 486 | 19331 | 15093 | 15093 | 0 | 0 | 574 | 523 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 988.00 us | 1.34 ms | 940.00 us | -273.00 us | 112.00 us | 7.00 us | 60.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.25% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 123 | 2.89 ms | on_target | 985.00 us | 1.33 ms | 574.00 us | 108.00 us | 115.00 us | 17.00 us | 426.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.40% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 168 | 3.23 ms | aggregate_under_stage_targets | 1.06 ms | 1.32 ms | 840.00 us | -226.00 us | 37.00 us | 28.00 us | 160.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 65.95% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.70 ms | roi_bound | 1.01 ms | 1.08 ms | 1.61 ms | -703.00 us | 88.00 us | 269.00 us | -610.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.77% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 9 | 3.49 ms | roi_bound | 998.00 us | 1.06 ms | 1.43 ms | -489.00 us | 102.00 us | 286.00 us | -426.00 us | 3014 | 10 | 10 | 24264 | 9 | 95.93% | 90.04% | 1 | 0 | 17250 | 3566 | 13197 | 487 | 16419 | 14290 | 14290 | 0 | 0 | 606 | 552 |
| 161 | 3.35 ms | roi_bound | 983.00 us | 1.14 ms | 1.23 ms | -355.00 us | 117.00 us | 212.00 us | -232.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 42.28% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.23 ms | roi_bound | 984.00 us | 1.02 ms | 1.22 ms | -225.00 us | 116.00 us | 327.00 us | -216.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.89% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.89 ms | mixed | 989.00 us | 1.72 ms | 1.18 ms | -886.00 us | 111.00 us | -366.00 us | -180.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.40% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 3.35 ms | roi_bound | 1.00 ms | 1.21 ms | 1.13 ms | -345.00 us | 97.00 us | 141.00 us | -132.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.93% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 3.41 ms | roi_bound | 1.00 ms | 1.28 ms | 1.13 ms | -411.00 us | 99.00 us | 72.00 us | -131.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.29% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 3.21 ms | roi_bound | 1.05 ms | 1.05 ms | 1.11 ms | -215.00 us | 50.00 us | 300.00 us | -115.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.63% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 49 | 3.41 ms | roi_bound | 1.00 ms | 1.29 ms | 1.11 ms | -407.00 us | 98.00 us | 56.00 us | -110.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.06% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 117 | 3.29 ms | roi_bound | 980.00 us | 1.23 ms | 1.09 ms | -293.00 us | 120.00 us | 124.00 us | -86.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.33% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 3.20 ms | roi_bound | 983.00 us | 1.17 ms | 1.04 ms | -196.00 us | 117.00 us | 182.00 us | -44.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.96% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.42 ms | mixed | 988.00 us | 1.40 ms | 1.03 ms | -422.00 us | 112.00 us | -49.00 us | -34.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.62% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 3.05 ms | roi_bound | 1.02 ms | 1.00 ms | 1.03 ms | -47.00 us | 84.00 us | 348.00 us | -27.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 74.48% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 3.19 ms | aggregate_under_stage_targets | 998.00 us | 1.21 ms | 976.00 us | -185.00 us | 102.00 us | 140.00 us | 24.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 67.11% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 169 | 3.44 ms | ccl_bound | 1.02 ms | 1.46 ms | 961.00 us | -443.00 us | 75.00 us | -106.00 us | 39.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.77% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 116 | 3.17 ms | aggregate_under_stage_targets | 986.00 us | 1.23 ms | 950.00 us | -169.00 us | 114.00 us | 118.00 us | 50.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.42% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 988.00 us | 1.34 ms | 940.00 us | -273.00 us | 112.00 us | 7.00 us | 60.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.25% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 994.00 us | 1.11 ms | 936.00 us | -39.00 us | 106.00 us | 243.00 us | 64.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.82% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 163 | 3.01 ms | aggregate_under_stage_targets | 987.00 us | 1.08 ms | 935.00 us | -7.00 us | 113.00 us | 265.00 us | 65.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 82.03% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 130 | 3.03 ms | aggregate_under_stage_targets | 1.03 ms | 1.07 ms | 925.00 us | -30.00 us | 69.00 us | 277.00 us | 75.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 64.75% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.41 ms | roi_bound | 1.00 ms | 1.28 ms | 1.13 ms | -411.00 us | 99.00 us | 72.00 us | -131.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.29% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.70 ms | roi_bound | 1.01 ms | 1.08 ms | 1.61 ms | -703.00 us | 88.00 us | 269.00 us | -610.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.77% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.29 ms | roi_bound | 980.00 us | 1.23 ms | 1.09 ms | -293.00 us | 120.00 us | 124.00 us | -86.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.33% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 988.00 us | 1.34 ms | 940.00 us | -273.00 us | 112.00 us | 7.00 us | 60.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.25% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 3.03 ms | aggregate_under_stage_targets | 1.03 ms | 1.07 ms | 925.00 us | -30.00 us | 69.00 us | 277.00 us | 75.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 64.75% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.96 ms | on_target | 976.00 us | 1.14 ms | 847.00 us | 41.00 us | 124.00 us | 215.00 us | 153.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 56.67% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.17 ms | aggregate_under_stage_targets | 986.00 us | 1.23 ms | 950.00 us | -169.00 us | 114.00 us | 118.00 us | 50.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.42% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.35 ms | roi_bound | 983.00 us | 1.14 ms | 1.23 ms | -355.00 us | 117.00 us | 212.00 us | -232.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 42.28% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.85 ms | on_target | 1.02 ms | 1.02 ms | 799.00 us | 152.00 us | 77.00 us | 326.00 us | 201.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 62.20% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.23 ms | roi_bound | 984.00 us | 1.02 ms | 1.22 ms | -225.00 us | 116.00 us | 327.00 us | -216.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.89% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.20 ms | roi_bound | 983.00 us | 1.17 ms | 1.04 ms | -196.00 us | 117.00 us | 182.00 us | -44.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.96% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.21 ms | roi_bound | 1.05 ms | 1.05 ms | 1.11 ms | -215.00 us | 50.00 us | 300.00 us | -115.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.63% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 994.00 us | 1.11 ms | 936.00 us | -39.00 us | 106.00 us | 243.00 us | 64.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.82% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.35 ms | roi_bound | 1.00 ms | 1.21 ms | 1.13 ms | -345.00 us | 97.00 us | 141.00 us | -132.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.93% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.41 ms | roi_bound | 1.00 ms | 1.29 ms | 1.11 ms | -407.00 us | 98.00 us | 56.00 us | -110.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.06% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.89 ms | mixed | 989.00 us | 1.72 ms | 1.18 ms | -886.00 us | 111.00 us | -366.00 us | -180.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.40% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.90 ms | on_target | 984.00 us | 1.03 ms | 881.00 us | 103.00 us | 116.00 us | 319.00 us | 119.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 86.15% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 3.05 ms | roi_bound | 1.02 ms | 1.00 ms | 1.03 ms | -47.00 us | 84.00 us | 348.00 us | -27.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 74.48% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.76 ms | on_target | 997.00 us | 1.03 ms | 737.00 us | 237.00 us | 103.00 us | 321.00 us | 263.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 52.91% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.44 ms | ccl_bound | 1.02 ms | 1.46 ms | 961.00 us | -443.00 us | 75.00 us | -106.00 us | 39.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.77% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.89 ms | mixed | 989.00 us | 1.72 ms | 1.18 ms | -886.00 us | 111.00 us | -366.00 us | -180.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.40% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.89 ms | on_target | 978.00 us | 1.49 ms | 415.00 us | 112.00 us | 122.00 us | -144.00 us | 585.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.98% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.80 ms | ccl_bound | 976.00 us | 2.02 ms | 802.00 us | -804.00 us | 124.00 us | -675.00 us | 198.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 78.80% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 3.00 ms | ccl_bound | 1.06 ms | 1.44 ms | 494.00 us | -4.00 us | 35.00 us | -93.00 us | 506.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 79.95% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.07 ms | ccl_bound | 987.00 us | 1.45 ms | 629.00 us | -71.00 us | 113.00 us | -104.00 us | 371.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.78% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 3.01 ms | ccl_bound | 1.05 ms | 1.43 ms | 534.00 us | -13.00 us | 53.00 us | -81.00 us | 466.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 79.21% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.44 ms | ccl_bound | 1.02 ms | 1.46 ms | 961.00 us | -443.00 us | 75.00 us | -106.00 us | 39.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.77% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.47 ms | mixed | 1.29 ms | 1.46 ms | 719.00 us | -470.00 us | -194.00 us | -107.00 us | 281.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 86.78% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.96 ms | on_target | 993.00 us | 1.37 ms | 588.00 us | 45.00 us | 107.00 us | -23.00 us | 412.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 71.25% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 988.00 us | 1.34 ms | 940.00 us | -273.00 us | 112.00 us | 7.00 us | 60.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.25% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.23 ms | aggregate_under_stage_targets | 1.06 ms | 1.32 ms | 840.00 us | -226.00 us | 37.00 us | 28.00 us | 160.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 65.95% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 3.00 ms | on_target | 1.26 ms | 1.41 ms | 334.00 us | 0 ns | -157.00 us | -57.00 us | 666.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.92% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.89 ms | on_target | 985.00 us | 1.33 ms | 574.00 us | 108.00 us | 115.00 us | 17.00 us | 426.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.40% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.96 ms | on_target | 1.01 ms | 1.32 ms | 629.00 us | 45.00 us | 92.00 us | 33.00 us | 371.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 54.21% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.42 ms | mixed | 988.00 us | 1.40 ms | 1.03 ms | -422.00 us | 112.00 us | -49.00 us | -34.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.62% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.14 ms | ccl_bound | 993.00 us | 1.38 ms | 767.00 us | -143.00 us | 107.00 us | -32.00 us | 233.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.00% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.12 ms | aggregate_under_stage_targets | 1.01 ms | 1.28 ms | 832.00 us | -118.00 us | 93.00 us | 71.00 us | 168.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.83% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.90 ms | on_target | 984.00 us | 1.31 ms | 596.00 us | 104.00 us | 116.00 us | 36.00 us | 404.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.74% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.00 ms | ccl_bound | 989.00 us | 1.38 ms | 629.00 us | -4.00 us | 111.00 us | -34.00 us | 371.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.69% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.93 ms | on_target | 997.00 us | 1.38 ms | 557.00 us | 67.00 us | 103.00 us | -28.00 us | 443.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.22% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.89 ms | mixed | 989.00 us | 1.72 ms | 1.18 ms | -886.00 us | 111.00 us | -366.00 us | -180.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.40% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.89 ms | on_target | 978.00 us | 1.49 ms | 415.00 us | 112.00 us | 122.00 us | -144.00 us | 585.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.98% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.80 ms | ccl_bound | 976.00 us | 2.02 ms | 802.00 us | -804.00 us | 124.00 us | -675.00 us | 198.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 78.80% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.07 ms | ccl_bound | 987.00 us | 1.45 ms | 629.00 us | -71.00 us | 113.00 us | -104.00 us | 371.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.78% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 3.00 ms | ccl_bound | 1.06 ms | 1.44 ms | 494.00 us | -4.00 us | 35.00 us | -93.00 us | 506.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 79.95% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 3.01 ms | ccl_bound | 1.05 ms | 1.43 ms | 534.00 us | -13.00 us | 53.00 us | -81.00 us | 466.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 79.21% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.47 ms | mixed | 1.29 ms | 1.46 ms | 719.00 us | -470.00 us | -194.00 us | -107.00 us | 281.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 86.78% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.42 ms | mixed | 988.00 us | 1.40 ms | 1.03 ms | -422.00 us | 112.00 us | -49.00 us | -34.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.62% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.00 ms | ccl_bound | 989.00 us | 1.38 ms | 629.00 us | -4.00 us | 111.00 us | -34.00 us | 371.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.69% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 3.00 ms | on_target | 1.26 ms | 1.41 ms | 334.00 us | 0 ns | -157.00 us | -57.00 us | 666.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.92% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.14 ms | ccl_bound | 993.00 us | 1.38 ms | 767.00 us | -143.00 us | 107.00 us | -32.00 us | 233.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.00% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.22 ms | ccl_bound | 1.03 ms | 1.38 ms | 799.00 us | -216.00 us | 65.00 us | -31.00 us | 201.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.08% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.93 ms | on_target | 997.00 us | 1.38 ms | 557.00 us | 67.00 us | 103.00 us | -28.00 us | 443.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.22% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.96 ms | on_target | 993.00 us | 1.37 ms | 588.00 us | 45.00 us | 107.00 us | -23.00 us | 412.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 71.25% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.27 ms | aggregate_under_stage_targets | 988.00 us | 1.34 ms | 940.00 us | -273.00 us | 112.00 us | 7.00 us | 60.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.25% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.44 ms | ccl_bound | 1.02 ms | 1.46 ms | 961.00 us | -443.00 us | 75.00 us | -106.00 us | 39.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.77% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.89 ms | on_target | 985.00 us | 1.33 ms | 574.00 us | 108.00 us | 115.00 us | 17.00 us | 426.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.40% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.85 ms | on_target | 1.02 ms | 1.30 ms | 529.00 us | 148.00 us | 83.00 us | 45.00 us | 471.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.48% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.90 ms | on_target | 984.00 us | 1.31 ms | 596.00 us | 104.00 us | 116.00 us | 36.00 us | 404.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.74% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.97 ms | on_target | 1.06 ms | 1.29 ms | 609.00 us | 33.00 us | 37.00 us | 56.00 us | 391.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 70.27% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

