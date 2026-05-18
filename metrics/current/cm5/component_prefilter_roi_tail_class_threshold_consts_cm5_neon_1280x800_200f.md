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
| estimated_total | 2.80 ms | 2.78 ms | 3.37 ms | 4.53 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.02 ms | 992.68 us | 1.07 ms | 2.35 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.15 ms | 1.13 ms | 1.39 ms | 2.86 ms |
| run_length_ccl_scan | 1.12 ms | 1.10 ms | 1.35 ms | 2.81 ms |
| run_length_ccl_finalize | 27.67 us | 27.06 us | 37.55 us | 45.45 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 27.67 us | 27.06 us | 37.55 us | 45.45 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 630.73 us | 616.63 us | 1.04 ms | 1.66 ms |
| roi_decode | 10.26 us | 9.57 us | 18.91 us | 55.17 us |
| roi_prefilter_candidate_decode_total | 641.52 us | 626.24 us | 1.07 ms | 1.67 ms |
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
| > 2.50 ms | 162 |
| > 3.00 ms | 38 |
| > 3.50 ms | 5 |
| > 4.00 ms | 3 |
| real max | 4.53 ms |
| diagnostic max without single slowest frame | 4.28 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 3 |
| ccl_bound | 6 |
| roi_bound | 9 |
| mixed | 4 |
| aggregate_under_stage_targets | 16 |
| total | 38 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 3 |
| ccl | 6 |
| roi | 9 |
| mask+ccl | 2 |
| mask+roi | 0 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 16 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 38 |
| avg_zero_quad_area_share | 75.49% |
| avg_zero_quad_time_share | 70.14% |
| frames_zero_quad_area_ge_75pct | 23 |
| frames_zero_quad_time_ge_75pct | 17 |
| avg_zero_quad_rois | 7.32 |

- ROI tail class thresholds: `high_zero_quad` means zero-quad ROI time >= 75.00%; `large_area` means merged ROI area >= 40000 px.

| ROI Tail Class | Over-3ms Frames |
| --- | ---: |
| high_zero_quad | 14 |
| large_area | 3 |
| mixed_high_zero_quad_large_area | 3 |
| mixed_or_moderate | 18 |

| ROI Tail Class | mask_bound | ccl_bound | roi_bound | mixed | aggregate_under_stage_targets |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 1 | 3 | 2 | 3 | 5 |
| large_area | 0 | 1 | 1 | 0 | 1 |
| mixed_high_zero_quad_large_area | 0 | 0 | 2 | 0 | 1 |
| mixed_or_moderate | 2 | 2 | 4 | 1 | 9 |

| ROI Tail Class | Frames | Avg Total | Avg Mask | Avg CCL | Avg ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 14 | 3.32 ms | 1.12 ms | 1.30 ms | 892.00 us |
| large_area | 3 | 3.26 ms | 1.00 ms | 1.26 ms | 993.00 us |
| mixed_high_zero_quad_large_area | 3 | 3.39 ms | 986.00 us | 1.18 ms | 1.23 ms |
| mixed_or_moderate | 18 | 3.31 ms | 1.11 ms | 1.32 ms | 879.00 us |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 3 | 7.33 | 18805.00 | 21944 | 0 | 5.33 | 73.36% | 70.03% | 77.56% | 51 | 1 |
| ccl_bound | 6 | 9.00 | 23067.17 | 44015 | 124 | 6.67 | 74.48% | 67.67% | 89.15% | 30 | 3 |
| roi_bound | 9 | 10.22 | 40895.44 | 57681 | 121 | 7.67 | 71.37% | 66.37% | 85.73% | 3 | 4 |
| mixed | 4 | 11.50 | 24021.00 | 30351 | 38 | 9.50 | 87.84% | 79.50% | 84.83% | 38 | 3 |
| aggregate_under_stage_targets | 16 | 9.75 | 28711.19 | 42000 | 126 | 7.19 | 75.51% | 70.86% | 84.85% | 116 | 6 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound max_area | mixed_or_moderate | 0 | 3.30 ms | 1.25 ms | 1.25 ms | 797.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 73.02% | 3389 |
| mask_bound max_zero_quad_time | high_zero_quad | 51 | 3.49 ms | 1.54 ms | 1.28 ms | 664.00 us | 20016 | 28.05% | 69.53% | 2.40% | 8 | 18143 | 8 | 18143 | 4488 | 6 | 84.70% | 77.56% | 5086 |
| ccl_bound max_area | large_area | 124 | 3.27 ms | 978.00 us | 1.36 ms | 936.00 us | 20882 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 2 | 11.90% | 19.33% | 6118 |
| ccl_bound max_zero_quad_time | high_zero_quad | 30 | 3.14 ms | 1.00 ms | 1.40 ms | 738.00 us | 22296 | 30.74% | 66.91% | 2.34% | 8 | 17452 | 8 | 17452 | 3420 | 8 | 100.00% | 89.15% | 6244 |
| roi_bound max_area | large_area | 121 | 3.41 ms | 1.00 ms | 1.28 ms | 1.12 ms | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 6 | 88.21% | 73.68% | 5549 |
| roi_bound max_zero_quad_time | mixed_high_zero_quad_large_area | 3 | 3.73 ms | 988.00 us | 1.08 ms | 1.66 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.73% | 2748 |
| mixed max_area | high_zero_quad | 38 | 3.86 ms | 995.00 us | 1.69 ms | 1.18 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.83% | 7905 |
| aggregate_under_stage_targets max_area | large_area | 126 | 3.09 ms | 1.02 ms | 1.15 ms | 919.00 us | 17284 | 29.36% | 67.63% | 2.99% | 7 | 42000 | 7 | 42000 | 27144 | 3 | 74.29% | 55.49% | 4549 |
| aggregate_under_stage_targets max_zero_quad_time | mixed_high_zero_quad_large_area | 116 | 3.17 ms | 984.00 us | 1.24 ms | 944.00 us | 18987 | 29.55% | 67.74% | 2.70% | 6 | 40701 | 6 | 40701 | 28270 | 6 | 100.00% | 84.85% | 5045 |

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
| total | 37 | 4.53 ms | 1.01 ms | 2.86 ms | 650.00 us | 23186 | 30.28% | 67.51% | 2.19% | 9 | 17349 | 9 | 17349 | 4371 | 7 | 85.31% | 74.61% | 6489 |
| ccl | 37 | 4.53 ms | 1.01 ms | 2.86 ms | 650.00 us | 23186 | 30.28% | 67.51% | 2.19% | 9 | 17349 | 9 | 17349 | 4371 | 7 | 85.31% | 74.61% | 6489 |
| roi | 3 | 3.73 ms | 988.00 us | 1.08 ms | 1.66 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.73% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 37 | 4.53 ms | 2.86 ms | 650.00 us | 23186 | 7022 | 15655 | 509 | 30.28% | 67.51% | 2.19% | 9 | 17349 | 9 | 17349 | 4371 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 37 | 4.53 ms | 2.86 ms | 650.00 us | 23186 | 7022 | 15655 | 509 | 30.28% | 67.51% | 2.19% | 9 | 17349 | 9 | 17349 | 4371 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.73 ms | 1.08 ms | 1.66 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.73 ms | 988.00 us | 1.08 ms | 1.66 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.73% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.36 ms | 984.00 us | 1.14 ms | 1.24 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 41.29% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.23 ms | 1.01 ms | 1.03 ms | 1.20 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 76.90% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.18 ms | 1.02 ms | 1.05 ms | 1.11 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 67.11% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.66 ms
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
- roi_time: 1.66 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 434.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 26.12% | 31.60% |
| 2 | 345.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 20.77% | 25.59% |
| 3 | 115.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.92% | 7.12% |
| 4 | 90.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.41% | 5.47% |
| 5 | 87.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.23% | 5.21% |
| 6 | 66.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.97% | 4.01% |
| 7 | 61.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.67% | 4.05% |
| 8 | 61.00 us | 1974 | 415 | 21.02% | 92 | 372 | 2 | 40 | 0 | 3.67% | 3.81% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 72.76 ms | 81.68% | 367 | 16.31 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 89.07 ms | 65.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.10 ms | 62.85% | 72 | 5.97 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 16.07 ms | 119.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.35 ms | 70.53% | 2 | 984.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.34 ms | 417.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 491.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 434.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.50% | 1.08% |
| 3 | 430.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 1.59% |
| 4 | 419.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 2.08% |
| 5 | 365.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.42% | 2.51% |
| 6 | 363.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.93% |
| 7 | 345.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 3.34% |
| 8 | 308.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.36% | 3.70% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.73 ms | 1.66 ms | 1.42 ms | 85.73% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 3.86 ms | 1.18 ms | 1.00 ms | 84.83% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 3.23 ms | 1.20 ms | 919.00 us | 76.90% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 3.42 ms | 1.09 ms | 903.00 us | 82.61% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 27 | 3.42 ms | 1.04 ms | 856.00 us | 81.99% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 6 | 20 | 3.35 ms | 1.15 ms | 853.00 us | 74.10% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 7 | 121 | 3.41 ms | 1.12 ms | 829.00 us | 73.68% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 8 | 117 | 3.27 ms | 1.07 ms | 827.00 us | 77.14% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 116 | 3.17 ms | 944.00 us | 801.00 us | 84.85% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 163 | 3.10 ms | 955.00 us | 779.00 us | 81.57% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 11 | 9 | 2.94 ms | 891.00 us | 767.00 us | 86.08% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |
| 12 | 7 | 2.94 ms | 875.00 us | 758.00 us | 86.62% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.42 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 1.00 ms | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 919.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 903.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 27 | 856.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 6 | 20 | 853.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 7 | 121 | 829.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 8 | 117 | 827.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.80 ms | 217.00 us | 85.00 us | 510.00 us |
| 4-7 | 125 | 672 | 1751330 | 54.18 ms | 433.00 us | 80.00 us | 829.00 us |
| 8-11 | 29 | 259 | 639834 | 20.39 ms | 702.00 us | 78.00 us | 1.42 ms |
| 12+ | 1 | 12 | 26041 | 856.00 us | 856.00 us | 71.00 us | 856.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 40.24 us | 36.00 us | 71.00 us | 245.00 us | 42.58 ms |
| background_clear | 3 ns | 0 ns | 0 ns | 1.00 us | 4.00 us |
| background_scan | 39.90 us | 36.00 us | 71.00 us | 244.00 us | 42.22 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 33.69 us | 31.00 us | 55.00 us | 231.00 us | 35.65 ms |
| quad_filter | 2.94 us | 3.00 us | 6.00 us | 15.00 us | 3.11 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2850 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 169 | 3.28 ms | 276.00 us | 1.00 ms | 1.35 ms | 929.00 us | 100.00 us | 3.00 us | 71.00 us | 20835 | 12 | 29067 |
| 116 | 3.17 ms | 171.00 us | 984.00 us | 1.24 ms | 944.00 us | 116.00 us | 109.00 us | 56.00 us | 18987 | 6 | 40701 |
| 164 | 3.17 ms | 171.00 us | 1.04 ms | 1.16 ms | 973.00 us | 61.00 us | 192.00 us | 27.00 us | 16042 | 11 | 28866 |
| 153 | 3.15 ms | 155.00 us | 986.00 us | 1.20 ms | 965.00 us | 114.00 us | 147.00 us | 35.00 us | 18634 | 11 | 28666 |
| 168 | 3.13 ms | 133.00 us | 1.01 ms | 1.30 ms | 825.00 us | 94.00 us | 50.00 us | 175.00 us | 20310 | 10 | 25278 |
| 45 | 3.11 ms | 107.00 us | 988.00 us | 1.26 ms | 857.00 us | 112.00 us | 90.00 us | 143.00 us | 19890 | 11 | 24303 |
| 163 | 3.10 ms | 95.00 us | 1.04 ms | 1.09 ms | 955.00 us | 55.00 us | 256.00 us | 45.00 us | 16354 | 10 | 28709 |
| 126 | 3.09 ms | 92.00 us | 1.02 ms | 1.15 ms | 919.00 us | 78.00 us | 201.00 us | 81.00 us | 17284 | 7 | 42000 |
| 171 | 3.09 ms | 87.00 us | 988.00 us | 1.27 ms | 825.00 us | 112.00 us | 77.00 us | 175.00 us | 19474 | 9 | 23900 |
| 17 | 3.08 ms | 80.00 us | 1.03 ms | 1.20 ms | 856.00 us | 74.00 us | 154.00 us | 144.00 us | 17587 | 8 | 24167 |
| 19 | 3.07 ms | 73.00 us | 1.01 ms | 1.20 ms | 861.00 us | 88.00 us | 151.00 us | 139.00 us | 19270 | 9 | 26825 |
| 70 | 3.06 ms | 57.00 us | 1.02 ms | 1.13 ms | 904.00 us | 78.00 us | 220.00 us | 96.00 us | 17116 | 10 | 25338 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 29 | 315.84 | 1527 |
| mask_excess_over_stage_target_us | 0 | 80.24 | 1249 |
| ccl_excess_over_stage_target_us | 0 | 60.29 | 1511 |
| roi_excess_over_stage_target_us | 0 | 50.16 | 661 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 12 |
| ccl | 11 |
| roi | 15 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 37 | 4.53 ms | ccl_bound | 1.01 ms | 2.86 ms | 650.00 us | -1.53 ms | 86.00 us | -1.51 ms | 350.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.61% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 33 | 4.28 ms | mixed | 2.35 ms | 1.38 ms | 551.00 us | -1.28 ms | -1.25 ms | -32.00 us | 449.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.78% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 36 | 4.19 ms | mixed | 2.04 ms | 1.38 ms | 763.00 us | -1.19 ms | -942.00 us | -33.00 us | 237.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.43% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 38 | 3.86 ms | mixed | 995.00 us | 1.69 ms | 1.18 ms | -863.00 us | 105.00 us | -337.00 us | -180.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.83% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.73 ms | roi_bound | 988.00 us | 1.08 ms | 1.66 ms | -731.00 us | 112.00 us | 268.00 us | -661.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.73% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 51 | 3.49 ms | mask_bound | 1.54 ms | 1.28 ms | 664.00 us | -487.00 us | -438.00 us | 67.00 us | 336.00 us | 5086 | 8 | 8 | 18143 | 6 | 84.70% | 77.56% | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 27 | 3.42 ms | mixed | 989.00 us | 1.39 ms | 1.04 ms | -423.00 us | 111.00 us | -40.00 us | -44.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.99% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 49 | 3.42 ms | roi_bound | 1.01 ms | 1.31 ms | 1.09 ms | -416.00 us | 91.00 us | 37.00 us | -93.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 82.61% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 121 | 3.41 ms | roi_bound | 1.00 ms | 1.28 ms | 1.12 ms | -411.00 us | 97.00 us | 68.00 us | -125.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.68% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 34 | 3.37 ms | ccl_bound | 1.06 ms | 1.48 ms | 824.00 us | -374.00 us | 35.00 us | -134.00 us | 176.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.71% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 161 | 3.36 ms | roi_bound | 984.00 us | 1.14 ms | 1.24 ms | -361.00 us | 116.00 us | 209.00 us | -235.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.29% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 3.35 ms | roi_bound | 989.00 us | 1.21 ms | 1.15 ms | -351.00 us | 111.00 us | 140.00 us | -151.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 74.10% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 0 | 3.30 ms | mask_bound | 1.25 ms | 1.25 ms | 797.00 us | -297.00 us | -149.00 us | 100.00 us | 203.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.02% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 169 | 3.28 ms | aggregate_under_stage_targets | 1.00 ms | 1.35 ms | 929.00 us | -276.00 us | 100.00 us | 3.00 us | 71.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.15% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 117 | 3.27 ms | roi_bound | 988.00 us | 1.21 ms | 1.07 ms | -273.00 us | 112.00 us | 139.00 us | -72.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 77.14% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.27 ms | ccl_bound | 978.00 us | 1.36 ms | 936.00 us | -273.00 us | 122.00 us | -7.00 us | 64.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.33% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 199 | 3.23 ms | roi_bound | 1.01 ms | 1.03 ms | 1.20 ms | -235.00 us | 90.00 us | 321.00 us | -195.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.90% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 28 | 3.20 ms | ccl_bound | 980.00 us | 1.46 ms | 758.00 us | -203.00 us | 120.00 us | -114.00 us | 242.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.60% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 160 | 3.19 ms | roi_bound | 984.00 us | 1.16 ms | 1.04 ms | -185.00 us | 116.00 us | 193.00 us | -43.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.79% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.18 ms | roi_bound | 1.02 ms | 1.05 ms | 1.11 ms | -177.00 us | 79.00 us | 302.00 us | -107.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 67.11% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 33 | 4.28 ms | mixed | 2.35 ms | 1.38 ms | 551.00 us | -1.28 ms | -1.25 ms | -32.00 us | 449.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.78% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 36 | 4.19 ms | mixed | 2.04 ms | 1.38 ms | 763.00 us | -1.19 ms | -942.00 us | -33.00 us | 237.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.43% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 51 | 3.49 ms | mask_bound | 1.54 ms | 1.28 ms | 664.00 us | -487.00 us | -438.00 us | 67.00 us | 336.00 us | 5086 | 8 | 8 | 18143 | 6 | 84.70% | 77.56% | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 138 | 3.06 ms | mask_bound | 1.37 ms | 1.19 ms | 494.00 us | -58.00 us | -271.00 us | 157.00 us | 506.00 us | 5040 | 5 | 5 | 16328 | 3 | 54.00% | 59.51% | 2 | 1 | 18109 | 5517 | 12121 | 471 | 17305 | 13124 | 13124 | 0 | 0 | 532 | 477 |
| 0 | 3.30 ms | mask_bound | 1.25 ms | 1.25 ms | 797.00 us | -297.00 us | -149.00 us | 100.00 us | 203.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.02% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 109 | 2.94 ms | on_target | 1.23 ms | 1.29 ms | 425.00 us | 63.00 us | -125.00 us | 64.00 us | 575.00 us | 4625 | 5 | 5 | 13762 | 4 | 77.21% | 72.70% | 1 | 0 | 18573 | 5143 | 12939 | 491 | 17743 | 13981 | 13981 | 0 | 0 | 551 | 518 |
| 125 | 2.80 ms | on_target | 1.09 ms | 1.22 ms | 492.00 us | 201.00 us | 9.00 us | 135.00 us | 508.00 us | 4891 | 7 | 7 | 16518 | 3 | 41.13% | 44.30% | 4 | 0 | 18036 | 5437 | 12060 | 539 | 17196 | 13207 | 13207 | 0 | 0 | 608 | 546 |
| 89 | 2.66 ms | on_target | 1.09 ms | 1.09 ms | 478.00 us | 341.00 us | 11.00 us | 260.00 us | 522.00 us | 3515 | 6 | 6 | 15225 | 4 | 65.16% | 66.73% | 2 | 2 | 15013 | 3927 | 10704 | 382 | 14207 | 11537 | 11537 | 0 | 0 | 451 | 412 |
| 68 | 2.96 ms | on_target | 1.08 ms | 1.21 ms | 677.00 us | 40.00 us | 23.00 us | 145.00 us | 323.00 us | 5284 | 9 | 9 | 19327 | 7 | 81.28% | 75.62% | 2 | 1 | 18358 | 5732 | 12184 | 442 | 17522 | 13124 | 13124 | 0 | 0 | 498 | 448 |
| 34 | 3.37 ms | ccl_bound | 1.06 ms | 1.48 ms | 824.00 us | -374.00 us | 35.00 us | -134.00 us | 176.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.71% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 35 | 3.08 ms | ccl_bound | 1.06 ms | 1.38 ms | 632.00 us | -80.00 us | 36.00 us | -34.00 us | 368.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.63% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 181 | 2.56 ms | on_target | 1.05 ms | 1.15 ms | 362.00 us | 440.00 us | 48.00 us | 205.00 us | 638.00 us | 4253 | 5 | 5 | 13534 | 3 | 39.19% | 44.19% | 2 | 1 | 17880 | 4799 | 12527 | 554 | 17047 | 13712 | 13712 | 0 | 0 | 631 | 546 |
| 107 | 2.39 ms | on_target | 1.05 ms | 1.05 ms | 285.00 us | 609.00 us | 50.00 us | 295.00 us | 715.00 us | 3742 | 3 | 3 | 9519 | 2 | 62.81% | 63.85% | 1 | 1 | 15932 | 4191 | 11324 | 417 | 15082 | 12216 | 12216 | 0 | 0 | 475 | 449 |
| 163 | 3.10 ms | aggregate_under_stage_targets | 1.04 ms | 1.09 ms | 955.00 us | -95.00 us | 55.00 us | 256.00 us | 45.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 81.57% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 84 | 2.37 ms | on_target | 1.04 ms | 924.00 us | 405.00 us | 627.00 us | 56.00 us | 426.00 us | 595.00 us | 3447 | 6 | 6 | 12975 | 4 | 62.23% | 67.16% | 2 | 2 | 13697 | 3891 | 9384 | 422 | 12895 | 10305 | 10305 | 0 | 0 | 499 | 444 |
| 164 | 3.17 ms | aggregate_under_stage_targets | 1.04 ms | 1.16 ms | 973.00 us | -171.00 us | 61.00 us | 192.00 us | 27.00 us | 4197 | 11 | 11 | 28866 | 9 | 81.06% | 74.30% | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |
| 131 | 2.84 ms | on_target | 1.04 ms | 1.01 ms | 786.00 us | 163.00 us | 62.00 us | 337.00 us | 214.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 63.10% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 88 | 2.60 ms | on_target | 1.04 ms | 960.00 us | 602.00 us | 400.00 us | 63.00 us | 390.00 us | 398.00 us | 3313 | 7 | 7 | 18019 | 5 | 71.14% | 72.92% | 2 | 1 | 14476 | 3749 | 10331 | 396 | 13683 | 11207 | 11207 | 0 | 0 | 480 | 436 |
| 7 | 2.94 ms | on_target | 1.03 ms | 1.03 ms | 875.00 us | 60.00 us | 69.00 us | 317.00 us | 125.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 86.62% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 14 | 2.88 ms | on_target | 1.03 ms | 1.02 ms | 823.00 us | 124.00 us | 69.00 us | 328.00 us | 177.00 us | 2919 | 9 | 9 | 26186 | 8 | 77.14% | 76.42% | 1 | 0 | 16538 | 3396 | 12706 | 436 | 15723 | 13676 | 13676 | 0 | 0 | 534 | 477 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 37 | 4.53 ms | ccl_bound | 1.01 ms | 2.86 ms | 650.00 us | -1.53 ms | 86.00 us | -1.51 ms | 350.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.61% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 38 | 3.86 ms | mixed | 995.00 us | 1.69 ms | 1.18 ms | -863.00 us | 105.00 us | -337.00 us | -180.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.83% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.91 ms | on_target | 994.00 us | 1.50 ms | 415.00 us | 92.00 us | 106.00 us | -148.00 us | 585.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 67.46% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 34 | 3.37 ms | ccl_bound | 1.06 ms | 1.48 ms | 824.00 us | -374.00 us | 35.00 us | -134.00 us | 176.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.71% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 28 | 3.20 ms | ccl_bound | 980.00 us | 1.46 ms | 758.00 us | -203.00 us | 120.00 us | -114.00 us | 242.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.60% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 31 | 3.00 ms | on_target | 1.02 ms | 1.45 ms | 525.00 us | 1.00 us | 75.00 us | -98.00 us | 475.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.76% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 2.90 ms | on_target | 987.00 us | 1.43 ms | 478.00 us | 105.00 us | 113.00 us | -79.00 us | 522.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.38% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 30 | 3.14 ms | ccl_bound | 1.00 ms | 1.40 ms | 738.00 us | -138.00 us | 99.00 us | -49.00 us | 262.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 89.15% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 32 | 2.72 ms | on_target | 996.00 us | 1.40 ms | 324.00 us | 283.00 us | 104.00 us | -46.00 us | 676.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 88.27% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 27 | 3.42 ms | mixed | 989.00 us | 1.39 ms | 1.04 ms | -423.00 us | 111.00 us | -40.00 us | -44.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.99% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 40 | 2.95 ms | on_target | 991.00 us | 1.39 ms | 575.00 us | 49.00 us | 109.00 us | -35.00 us | 425.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.43% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 35 | 3.08 ms | ccl_bound | 1.06 ms | 1.38 ms | 632.00 us | -80.00 us | 36.00 us | -34.00 us | 368.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.63% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 36 | 4.19 ms | mixed | 2.04 ms | 1.38 ms | 763.00 us | -1.19 ms | -942.00 us | -33.00 us | 237.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.43% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 60 | 2.91 ms | on_target | 986.00 us | 1.38 ms | 543.00 us | 87.00 us | 114.00 us | -33.00 us | 457.00 us | 4761 | 6 | 6 | 15492 | 4 | 78.01% | 73.29% | 2 | 0 | 18562 | 5319 | 12719 | 524 | 17750 | 13844 | 13844 | 0 | 0 | 601 | 558 |
| 33 | 4.28 ms | mixed | 2.35 ms | 1.38 ms | 551.00 us | -1.28 ms | -1.25 ms | -32.00 us | 449.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.78% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 124 | 3.27 ms | ccl_bound | 978.00 us | 1.36 ms | 936.00 us | -273.00 us | 122.00 us | -7.00 us | 64.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.33% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.28 ms | aggregate_under_stage_targets | 1.00 ms | 1.35 ms | 929.00 us | -276.00 us | 100.00 us | 3.00 us | 71.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.15% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.91 ms | on_target | 988.00 us | 1.34 ms | 575.00 us | 94.00 us | 112.00 us | 8.00 us | 425.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.82% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 49 | 3.42 ms | roi_bound | 1.01 ms | 1.31 ms | 1.09 ms | -416.00 us | 91.00 us | 37.00 us | -93.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 82.61% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 50 | 2.85 ms | on_target | 1.03 ms | 1.31 ms | 513.00 us | 148.00 us | 73.00 us | 39.00 us | 487.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 73.68% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.73 ms | roi_bound | 988.00 us | 1.08 ms | 1.66 ms | -731.00 us | 112.00 us | 268.00 us | -661.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.73% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.36 ms | roi_bound | 984.00 us | 1.14 ms | 1.24 ms | -361.00 us | 116.00 us | 209.00 us | -235.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.29% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.23 ms | roi_bound | 1.01 ms | 1.03 ms | 1.20 ms | -235.00 us | 90.00 us | 321.00 us | -195.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.90% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.86 ms | mixed | 995.00 us | 1.69 ms | 1.18 ms | -863.00 us | 105.00 us | -337.00 us | -180.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.83% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 3.35 ms | roi_bound | 989.00 us | 1.21 ms | 1.15 ms | -351.00 us | 111.00 us | 140.00 us | -151.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 74.10% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 3.41 ms | roi_bound | 1.00 ms | 1.28 ms | 1.12 ms | -411.00 us | 97.00 us | 68.00 us | -125.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.68% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 3.18 ms | roi_bound | 1.02 ms | 1.05 ms | 1.11 ms | -177.00 us | 79.00 us | 302.00 us | -107.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 67.11% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 49 | 3.42 ms | roi_bound | 1.01 ms | 1.31 ms | 1.09 ms | -416.00 us | 91.00 us | 37.00 us | -93.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 82.61% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 117 | 3.27 ms | roi_bound | 988.00 us | 1.21 ms | 1.07 ms | -273.00 us | 112.00 us | 139.00 us | -72.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 77.14% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 27 | 3.42 ms | mixed | 989.00 us | 1.39 ms | 1.04 ms | -423.00 us | 111.00 us | -40.00 us | -44.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.99% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 160 | 3.19 ms | roi_bound | 984.00 us | 1.16 ms | 1.04 ms | -185.00 us | 116.00 us | 193.00 us | -43.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.79% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 150 | 2.98 ms | on_target | 1.00 ms | 1.00 ms | 977.00 us | 19.00 us | 98.00 us | 350.00 us | 23.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.27% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 164 | 3.17 ms | aggregate_under_stage_targets | 1.04 ms | 1.16 ms | 973.00 us | -171.00 us | 61.00 us | 192.00 us | 27.00 us | 4197 | 11 | 11 | 28866 | 9 | 81.06% | 74.30% | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |
| 153 | 3.15 ms | aggregate_under_stage_targets | 986.00 us | 1.20 ms | 965.00 us | -155.00 us | 114.00 us | 147.00 us | 35.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 69.74% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 163 | 3.10 ms | aggregate_under_stage_targets | 1.04 ms | 1.09 ms | 955.00 us | -95.00 us | 55.00 us | 256.00 us | 45.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 81.57% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 116 | 3.17 ms | aggregate_under_stage_targets | 984.00 us | 1.24 ms | 944.00 us | -171.00 us | 116.00 us | 109.00 us | 56.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.85% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 124 | 3.27 ms | ccl_bound | 978.00 us | 1.36 ms | 936.00 us | -273.00 us | 122.00 us | -7.00 us | 64.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.33% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 157 | 3.03 ms | aggregate_under_stage_targets | 980.00 us | 1.11 ms | 934.00 us | -29.00 us | 120.00 us | 235.00 us | 66.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.95% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 169 | 3.28 ms | aggregate_under_stage_targets | 1.00 ms | 1.35 ms | 929.00 us | -276.00 us | 100.00 us | 3.00 us | 71.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.15% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 126 | 3.09 ms | aggregate_under_stage_targets | 1.02 ms | 1.15 ms | 919.00 us | -92.00 us | 78.00 us | 201.00 us | 81.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 55.49% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.41 ms | roi_bound | 1.00 ms | 1.28 ms | 1.12 ms | -411.00 us | 97.00 us | 68.00 us | -125.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.68% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.73 ms | roi_bound | 988.00 us | 1.08 ms | 1.66 ms | -731.00 us | 112.00 us | 268.00 us | -661.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.73% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.27 ms | roi_bound | 988.00 us | 1.21 ms | 1.07 ms | -273.00 us | 112.00 us | 139.00 us | -72.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 77.14% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.27 ms | ccl_bound | 978.00 us | 1.36 ms | 936.00 us | -273.00 us | 122.00 us | -7.00 us | 64.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.33% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.99 ms | on_target | 1.01 ms | 1.07 ms | 913.00 us | 12.00 us | 93.00 us | 283.00 us | 87.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 65.49% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 3.09 ms | aggregate_under_stage_targets | 1.02 ms | 1.15 ms | 919.00 us | -92.00 us | 78.00 us | 201.00 us | 81.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 55.49% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.17 ms | aggregate_under_stage_targets | 984.00 us | 1.24 ms | 944.00 us | -171.00 us | 116.00 us | 109.00 us | 56.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.85% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.36 ms | roi_bound | 984.00 us | 1.14 ms | 1.24 ms | -361.00 us | 116.00 us | 209.00 us | -235.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.29% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.84 ms | on_target | 1.04 ms | 1.01 ms | 786.00 us | 163.00 us | 62.00 us | 337.00 us | 214.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 63.10% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.23 ms | roi_bound | 1.01 ms | 1.03 ms | 1.20 ms | -235.00 us | 90.00 us | 321.00 us | -195.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.90% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.19 ms | roi_bound | 984.00 us | 1.16 ms | 1.04 ms | -185.00 us | 116.00 us | 193.00 us | -43.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.79% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.18 ms | roi_bound | 1.02 ms | 1.05 ms | 1.11 ms | -177.00 us | 79.00 us | 302.00 us | -107.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 67.11% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.03 ms | aggregate_under_stage_targets | 980.00 us | 1.11 ms | 934.00 us | -29.00 us | 120.00 us | 235.00 us | 66.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.95% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.35 ms | roi_bound | 989.00 us | 1.21 ms | 1.15 ms | -351.00 us | 111.00 us | 140.00 us | -151.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 74.10% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.42 ms | roi_bound | 1.01 ms | 1.31 ms | 1.09 ms | -416.00 us | 91.00 us | 37.00 us | -93.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 82.61% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.86 ms | mixed | 995.00 us | 1.69 ms | 1.18 ms | -863.00 us | 105.00 us | -337.00 us | -180.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.83% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.94 ms | on_target | 1.03 ms | 1.03 ms | 875.00 us | 60.00 us | 69.00 us | 317.00 us | 125.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 86.62% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.98 ms | on_target | 1.00 ms | 1.00 ms | 977.00 us | 19.00 us | 98.00 us | 350.00 us | 23.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.27% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.76 ms | on_target | 986.00 us | 1.04 ms | 736.00 us | 236.00 us | 114.00 us | 308.00 us | 264.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 52.85% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.28 ms | aggregate_under_stage_targets | 1.00 ms | 1.35 ms | 929.00 us | -276.00 us | 100.00 us | 3.00 us | 71.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.15% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.86 ms | mixed | 995.00 us | 1.69 ms | 1.18 ms | -863.00 us | 105.00 us | -337.00 us | -180.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.83% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.91 ms | on_target | 994.00 us | 1.50 ms | 415.00 us | 92.00 us | 106.00 us | -148.00 us | 585.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 67.46% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.20 ms | ccl_bound | 980.00 us | 1.46 ms | 758.00 us | -203.00 us | 120.00 us | -114.00 us | 242.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.60% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.90 ms | on_target | 987.00 us | 1.43 ms | 478.00 us | 105.00 us | 113.00 us | -79.00 us | 522.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.38% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 4.53 ms | ccl_bound | 1.01 ms | 2.86 ms | 650.00 us | -1.53 ms | 86.00 us | -1.51 ms | 350.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.61% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 3.00 ms | on_target | 1.02 ms | 1.45 ms | 525.00 us | 1.00 us | 75.00 us | -98.00 us | 475.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.76% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.28 ms | aggregate_under_stage_targets | 1.00 ms | 1.35 ms | 929.00 us | -276.00 us | 100.00 us | 3.00 us | 71.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.15% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.14 ms | ccl_bound | 1.00 ms | 1.40 ms | 738.00 us | -138.00 us | 99.00 us | -49.00 us | 262.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 89.15% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.95 ms | on_target | 991.00 us | 1.39 ms | 575.00 us | 49.00 us | 109.00 us | -35.00 us | 425.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.43% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.27 ms | ccl_bound | 978.00 us | 1.36 ms | 936.00 us | -273.00 us | 122.00 us | -7.00 us | 64.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.33% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.13 ms | aggregate_under_stage_targets | 1.01 ms | 1.30 ms | 825.00 us | -133.00 us | 94.00 us | 50.00 us | 175.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 67.03% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.72 ms | on_target | 996.00 us | 1.40 ms | 324.00 us | 283.00 us | 104.00 us | -46.00 us | 676.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 88.27% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.91 ms | on_target | 988.00 us | 1.34 ms | 575.00 us | 94.00 us | 112.00 us | 8.00 us | 425.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.82% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.91 ms | on_target | 993.00 us | 1.30 ms | 617.00 us | 90.00 us | 107.00 us | 51.00 us | 383.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 55.42% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.42 ms | mixed | 989.00 us | 1.39 ms | 1.04 ms | -423.00 us | 111.00 us | -40.00 us | -44.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.99% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 4.19 ms | mixed | 2.04 ms | 1.38 ms | 763.00 us | -1.19 ms | -942.00 us | -33.00 us | 237.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.43% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.09 ms | aggregate_under_stage_targets | 988.00 us | 1.27 ms | 825.00 us | -87.00 us | 112.00 us | 77.00 us | 175.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 70.30% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.89 ms | on_target | 979.00 us | 1.31 ms | 596.00 us | 113.00 us | 121.00 us | 39.00 us | 404.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 87.08% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.08 ms | ccl_bound | 1.06 ms | 1.38 ms | 632.00 us | -80.00 us | 36.00 us | -34.00 us | 368.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.63% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 4.28 ms | mixed | 2.35 ms | 1.38 ms | 551.00 us | -1.28 ms | -1.25 ms | -32.00 us | 449.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.78% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.86 ms | mixed | 995.00 us | 1.69 ms | 1.18 ms | -863.00 us | 105.00 us | -337.00 us | -180.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.83% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.91 ms | on_target | 994.00 us | 1.50 ms | 415.00 us | 92.00 us | 106.00 us | -148.00 us | 585.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 67.46% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.20 ms | ccl_bound | 980.00 us | 1.46 ms | 758.00 us | -203.00 us | 120.00 us | -114.00 us | 242.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.60% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 4.53 ms | ccl_bound | 1.01 ms | 2.86 ms | 650.00 us | -1.53 ms | 86.00 us | -1.51 ms | 350.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 74.61% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.90 ms | on_target | 987.00 us | 1.43 ms | 478.00 us | 105.00 us | 113.00 us | -79.00 us | 522.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.38% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 3.00 ms | on_target | 1.02 ms | 1.45 ms | 525.00 us | 1.00 us | 75.00 us | -98.00 us | 475.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.76% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.14 ms | ccl_bound | 1.00 ms | 1.40 ms | 738.00 us | -138.00 us | 99.00 us | -49.00 us | 262.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 89.15% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.42 ms | mixed | 989.00 us | 1.39 ms | 1.04 ms | -423.00 us | 111.00 us | -40.00 us | -44.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.99% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.08 ms | ccl_bound | 1.06 ms | 1.38 ms | 632.00 us | -80.00 us | 36.00 us | -34.00 us | 368.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.63% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.72 ms | on_target | 996.00 us | 1.40 ms | 324.00 us | 283.00 us | 104.00 us | -46.00 us | 676.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 88.27% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 4.19 ms | mixed | 2.04 ms | 1.38 ms | 763.00 us | -1.19 ms | -942.00 us | -33.00 us | 237.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.43% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.37 ms | ccl_bound | 1.06 ms | 1.48 ms | 824.00 us | -374.00 us | 35.00 us | -134.00 us | 176.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 63.71% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 4.28 ms | mixed | 2.35 ms | 1.38 ms | 551.00 us | -1.28 ms | -1.25 ms | -32.00 us | 449.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.78% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.95 ms | on_target | 991.00 us | 1.39 ms | 575.00 us | 49.00 us | 109.00 us | -35.00 us | 425.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.43% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.27 ms | ccl_bound | 978.00 us | 1.36 ms | 936.00 us | -273.00 us | 122.00 us | -7.00 us | 64.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.33% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.28 ms | aggregate_under_stage_targets | 1.00 ms | 1.35 ms | 929.00 us | -276.00 us | 100.00 us | 3.00 us | 71.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.15% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.91 ms | on_target | 988.00 us | 1.34 ms | 575.00 us | 94.00 us | 112.00 us | 8.00 us | 425.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.82% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.85 ms | on_target | 1.03 ms | 1.31 ms | 513.00 us | 148.00 us | 73.00 us | 39.00 us | 487.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 73.68% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.89 ms | on_target | 979.00 us | 1.31 ms | 596.00 us | 113.00 us | 121.00 us | 39.00 us | 404.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 87.08% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.93 ms | on_target | 1.01 ms | 1.29 ms | 623.00 us | 74.00 us | 89.00 us | 59.00 us | 377.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 71.58% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

