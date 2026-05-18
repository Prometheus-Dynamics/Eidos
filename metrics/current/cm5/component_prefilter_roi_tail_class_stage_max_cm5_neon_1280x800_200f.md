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
| estimated_total | 2.81 ms | 2.80 ms | 3.34 ms | 4.15 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.03 ms | 1.01 ms | 1.11 ms | 2.10 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.14 ms | 1.12 ms | 1.39 ms | 1.75 ms |
| run_length_ccl_scan | 1.11 ms | 1.09 ms | 1.35 ms | 1.70 ms |
| run_length_ccl_finalize | 26.39 us | 26.00 us | 35.28 us | 44.78 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.39 us | 26.00 us | 35.28 us | 44.78 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 631.79 us | 610.96 us | 1.04 ms | 1.66 ms |
| roi_decode | 10.95 us | 10.13 us | 20.70 us | 46.00 us |
| roi_prefilter_candidate_decode_total | 643.11 us | 625.35 us | 1.06 ms | 1.68 ms |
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
| > 2.50 ms | 167 |
| > 3.00 ms | 42 |
| > 3.50 ms | 3 |
| > 4.00 ms | 1 |
| real max | 4.15 ms |
| diagnostic max without single slowest frame | 3.97 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 5 |
| ccl_bound | 8 |
| roi_bound | 9 |
| mixed | 4 |
| aggregate_under_stage_targets | 16 |
| total | 42 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 5 |
| ccl | 8 |
| roi | 9 |
| mask+ccl | 2 |
| mask+roi | 0 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 16 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 42 |
| avg_zero_quad_area_share | 74.94% |
| avg_zero_quad_time_share | 69.75% |
| frames_zero_quad_area_ge_75pct | 24 |
| frames_zero_quad_time_ge_75pct | 18 |
| avg_zero_quad_rois | 7.26 |

- ROI tail class thresholds: `high_zero_quad` means zero-quad ROI time >= 75.00%; `large_area` means merged ROI area >= 40000 px.

| ROI Tail Class | Over-3ms Frames |
| --- | ---: |
| high_zero_quad | 15 |
| large_area | 3 |
| mixed_high_zero_quad_large_area | 3 |
| mixed_or_moderate | 21 |

| ROI Tail Class | mask_bound | ccl_bound | roi_bound | mixed | aggregate_under_stage_targets |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 0 | 5 | 2 | 2 | 6 |
| large_area | 0 | 0 | 1 | 0 | 2 |
| mixed_high_zero_quad_large_area | 0 | 0 | 2 | 0 | 1 |
| mixed_or_moderate | 5 | 3 | 4 | 2 | 7 |

| ROI Tail Class | Frames | Avg Total | Avg Mask | Avg CCL | Avg ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 15 | 3.20 ms | 1.01 ms | 1.31 ms | 871.00 us |
| large_area | 3 | 3.25 ms | 1.01 ms | 1.23 ms | 1.00 ms |
| mixed_high_zero_quad_large_area | 3 | 3.48 ms | 1.04 ms | 1.21 ms | 1.24 ms |
| mixed_or_moderate | 21 | 3.25 ms | 1.16 ms | 1.23 ms | 854.00 us |

| ROI Tail Class | Frames | P95 Total | P95 Mask | P95 CCL | P95 ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 15 | 3.97 ms | 1.09 ms | 1.75 ms | 1.22 ms |
| large_area | 3 | 3.43 ms | 1.02 ms | 1.35 ms | 1.13 ms |
| mixed_high_zero_quad_large_area | 3 | 3.81 ms | 1.06 ms | 1.31 ms | 1.66 ms |
| mixed_or_moderate | 21 | 3.37 ms | 1.52 ms | 1.37 ms | 1.16 ms |

| ROI Tail Class | Frames | Max Total | Max Mask | Max CCL | Max ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 15 | 3.97 ms | 1.09 ms | 1.75 ms | 1.22 ms |
| large_area | 3 | 3.43 ms | 1.02 ms | 1.35 ms | 1.13 ms |
| mixed_high_zero_quad_large_area | 3 | 3.81 ms | 1.06 ms | 1.31 ms | 1.66 ms |
| mixed_or_moderate | 21 | 4.15 ms | 2.10 ms | 1.39 ms | 1.22 ms |

| ROI Tail Class | Diagnostic Implementation Implication |
| --- | --- |
| high_zero_quad | Prioritize no-candidate ROI scan/setup reduction; preserve all ROIs and contour outputs. |
| large_area | Prioritize broad ROI row-scan cost and area-proportional work; do not cap or shrink valid ROI coverage. |
| mixed_high_zero_quad_large_area | Prioritize reusable ROI scratch/setup plus row-scan reduction before run-list input experiments. |
| mixed_or_moderate | Treat as distributed pressure; look for common overhead and mask/CCL/ROI shaving rather than class-specific shortcuts. |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 5 | 8.40 | 22432.60 | 27959 | 173 | 5.80 | 67.77% | 65.29% | 73.17% | 0 | 0 |
| ccl_bound | 8 | 9.75 | 21123.38 | 29067 | 169 | 7.75 | 80.71% | 74.64% | 87.37% | 30 | 5 |
| roi_bound | 9 | 10.22 | 40895.44 | 57681 | 121 | 7.67 | 71.37% | 66.19% | 84.78% | 3 | 4 |
| mixed | 4 | 10.25 | 22794.25 | 30351 | 38 | 8.00 | 84.88% | 76.59% | 83.53% | 38 | 2 |
| aggregate_under_stage_targets | 16 | 9.75 | 29042.56 | 44015 | 124 | 7.06 | 73.81% | 68.99% | 83.62% | 116 | 7 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound max_area | mixed_or_moderate | 173 | 4.15 ms | 2.10 ms | 1.16 ms | 886.00 us | 17435 | 29.73% | 67.38% | 2.88% | 12 | 27959 | 12 | 27959 | 4970 | 7 | 50.42% | 53.27% | 4671 |
| mask_bound max_zero_quad_time | mixed_or_moderate | 0 | 3.27 ms | 1.29 ms | 1.19 ms | 794.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 73.17% | 3389 |
| ccl_bound max_area | mixed_or_moderate | 169 | 3.34 ms | 999.00 us | 1.37 ms | 971.00 us | 20835 | 32.91% | 64.43% | 2.64% | 12 | 29067 | 12 | 29067 | 4828 | 7 | 51.43% | 55.92% | 6277 |
| ccl_bound max_zero_quad_time | high_zero_quad | 30 | 3.10 ms | 992.00 us | 1.40 ms | 713.00 us | 22296 | 30.74% | 66.91% | 2.34% | 8 | 17452 | 8 | 17452 | 3420 | 8 | 100.00% | 87.37% | 6244 |
| roi_bound max_area | large_area | 121 | 3.43 ms | 1.02 ms | 1.28 ms | 1.13 ms | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 6 | 88.21% | 73.25% | 5549 |
| roi_bound max_zero_quad_time | mixed_high_zero_quad_large_area | 3 | 3.81 ms | 1.03 ms | 1.11 ms | 1.66 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 84.78% | 2748 |
| mixed max_area | high_zero_quad | 38 | 3.97 ms | 1.00 ms | 1.75 ms | 1.22 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 83.53% | 7905 |
| aggregate_under_stage_targets max_area | large_area | 124 | 3.28 ms | 989.00 us | 1.35 ms | 941.00 us | 20882 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 2 | 11.90% | 19.12% | 6118 |
| aggregate_under_stage_targets max_zero_quad_time | mixed_high_zero_quad_large_area | 116 | 3.33 ms | 1.06 ms | 1.31 ms | 965.00 us | 18987 | 29.55% | 67.74% | 2.70% | 6 | 40701 | 6 | 40701 | 28270 | 6 | 100.00% | 83.62% | 5045 |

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
| total | 173 | 4.15 ms | 2.10 ms | 1.16 ms | 886.00 us | 17435 | 29.73% | 67.38% | 2.88% | 12 | 27959 | 12 | 27959 | 4970 | 7 | 50.42% | 53.27% | 4671 |
| ccl | 38 | 3.97 ms | 1.00 ms | 1.75 ms | 1.22 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 83.53% | 7905 |
| roi | 3 | 3.81 ms | 1.03 ms | 1.11 ms | 1.66 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 84.78% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 173 | 4.15 ms | 1.16 ms | 886.00 us | 17435 | 5184 | 11748 | 503 | 29.73% | 67.38% | 2.88% | 12 | 27959 | 12 | 27959 | 4970 | 5 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.97 ms | 1.75 ms | 1.22 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.81 ms | 1.11 ms | 1.66 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.81 ms | 1.03 ms | 1.11 ms | 1.66 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 84.78% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.37 ms | 992.00 us | 1.15 ms | 1.22 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 41.60% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.22 ms | 999.00 us | 1.02 ms | 1.20 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 76.64% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.15 ms | 1.00 ms | 1.04 ms | 1.11 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 66.57% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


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
| 1 | 396.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 23.81% | 31.60% |
| 2 | 362.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.76% | 25.59% |
| 3 | 115.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.91% | 7.12% |
| 4 | 90.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.41% | 5.47% |
| 5 | 87.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.23% | 5.21% |
| 6 | 66.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.96% | 4.01% |
| 7 | 61.00 us | 1530 | 378 | 24.70% | 80 | 344 | 2 | 32 | 0 | 3.66% | 2.95% |
| 8 | 61.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.66% | 4.05% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 72.55 ms | 81.63% | 367 | 16.32 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 88.88 ms | 65.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.08 ms | 62.83% | 72 | 5.96 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 16.04 ms | 119.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.36 ms | 71.21% | 2 | 954.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.31 ms | 414.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 492.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 436.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.51% | 1.09% |
| 3 | 419.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 1.58% |
| 4 | 396.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.05% |
| 5 | 364.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.47% |
| 6 | 362.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.42% | 2.90% |
| 7 | 346.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.31% |
| 8 | 311.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.36% | 3.67% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.81 ms | 1.66 ms | 1.41 ms | 84.78% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 3.97 ms | 1.22 ms | 1.01 ms | 83.53% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 3.22 ms | 1.20 ms | 919.00 us | 76.64% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 3.35 ms | 1.06 ms | 884.00 us | 83.47% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 20 | 3.37 ms | 1.16 ms | 859.00 us | 74.24% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 6 | 27 | 3.44 ms | 1.03 ms | 843.00 us | 81.52% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 121 | 3.43 ms | 1.13 ms | 830.00 us | 73.25% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 8 | 117 | 3.32 ms | 1.09 ms | 829.00 us | 76.12% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 116 | 3.33 ms | 965.00 us | 807.00 us | 83.62% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 163 | 3.04 ms | 953.00 us | 786.00 us | 82.47% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 11 | 150 | 2.99 ms | 991.00 us | 764.00 us | 77.09% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |
| 12 | 7 | 2.95 ms | 880.00 us | 756.00 us | 85.90% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.41 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 1.01 ms | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 919.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 884.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 20 | 859.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 6 | 27 | 843.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 121 | 830.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 8 | 117 | 829.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.77 ms | 217.00 us | 84.00 us | 498.00 us |
| 4-7 | 125 | 672 | 1751330 | 54.10 ms | 432.00 us | 80.00 us | 830.00 us |
| 8-11 | 29 | 259 | 639834 | 20.29 ms | 699.00 us | 78.00 us | 1.41 ms |
| 12+ | 1 | 12 | 26041 | 843.00 us | 843.00 us | 70.00 us | 843.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 40.52 us | 36.00 us | 69.00 us | 246.00 us | 42.88 ms |
| background_clear | 1 ns | 0 ns | 0 ns | 2.00 us | 2.00 us |
| background_scan | 40.15 us | 36.00 us | 69.00 us | 245.00 us | 42.48 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 33.08 us | 30.00 us | 54.00 us | 231.00 us | 35.00 ms |
| quad_filter | 3.05 us | 3.00 us | 6.00 us | 18.00 us | 3.23 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2866 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 116 | 3.33 ms | 330.00 us | 1.06 ms | 1.31 ms | 965.00 us | 44.00 us | 42.00 us | 35.00 us | 18987 | 6 | 40701 |
| 124 | 3.28 ms | 277.00 us | 989.00 us | 1.35 ms | 941.00 us | 111.00 us | 4.00 us | 59.00 us | 20882 | 8 | 44015 |
| 153 | 3.24 ms | 238.00 us | 1.06 ms | 1.22 ms | 963.00 us | 43.00 us | 132.00 us | 37.00 us | 18634 | 11 | 28666 |
| 168 | 3.14 ms | 138.00 us | 1.00 ms | 1.31 ms | 822.00 us | 99.00 us | 36.00 us | 178.00 us | 20310 | 10 | 25278 |
| 56 | 3.12 ms | 118.00 us | 1.06 ms | 1.29 ms | 762.00 us | 35.00 us | 60.00 us | 238.00 us | 19243 | 10 | 20519 |
| 155 | 3.11 ms | 110.00 us | 1.02 ms | 1.23 ms | 861.00 us | 77.00 us | 125.00 us | 139.00 us | 18632 | 10 | 27279 |
| 45 | 3.10 ms | 104.00 us | 1.00 ms | 1.24 ms | 858.00 us | 99.00 us | 106.00 us | 142.00 us | 19890 | 11 | 24303 |
| 167 | 3.08 ms | 79.00 us | 1.03 ms | 1.22 ms | 829.00 us | 74.00 us | 127.00 us | 171.00 us | 18612 | 11 | 23963 |
| 157 | 3.05 ms | 54.00 us | 1.00 ms | 1.11 ms | 941.00 us | 98.00 us | 240.00 us | 59.00 us | 16723 | 12 | 34474 |
| 70 | 3.04 ms | 42.00 us | 1.03 ms | 1.12 ms | 890.00 us | 70.00 us | 229.00 us | 110.00 us | 17116 | 10 | 25338 |
| 163 | 3.04 ms | 42.00 us | 1.00 ms | 1.09 ms | 953.00 us | 99.00 us | 263.00 us | 47.00 us | 16354 | 10 | 28709 |
| 130 | 3.02 ms | 24.00 us | 1.02 ms | 1.07 ms | 934.00 us | 79.00 us | 282.00 us | 66.00 us | 15991 | 9 | 43921 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 3 | 245.81 | 1149 |
| mask_excess_over_stage_target_us | 0 | 61.69 | 999 |
| ccl_excess_over_stage_target_us | 0 | 21.74 | 401 |
| roi_excess_over_stage_target_us | 0 | 45.74 | 663 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 15 |
| ccl | 13 |
| roi | 14 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 173 | 4.15 ms | mask_bound | 2.10 ms | 1.16 ms | 886.00 us | -1.15 ms | -999.00 us | 187.00 us | 114.00 us | 4671 | 12 | 12 | 27959 | 7 | 50.42% | 53.27% | 5 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |
| 38 | 3.97 ms | mixed | 1.00 ms | 1.75 ms | 1.22 ms | -967.00 us | 100.00 us | -401.00 us | -215.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.53% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.81 ms | roi_bound | 1.03 ms | 1.11 ms | 1.66 ms | -807.00 us | 65.00 us | 242.00 us | -663.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 84.78% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 27 | 3.44 ms | mixed | 995.00 us | 1.41 ms | 1.03 ms | -437.00 us | 105.00 us | -57.00 us | -34.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.52% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 3.43 ms | roi_bound | 1.02 ms | 1.28 ms | 1.13 ms | -434.00 us | 83.00 us | 68.00 us | -133.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.25% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 3.37 ms | roi_bound | 994.00 us | 1.22 ms | 1.16 ms | -373.00 us | 106.00 us | 129.00 us | -157.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 74.24% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 161 | 3.37 ms | roi_bound | 992.00 us | 1.15 ms | 1.22 ms | -367.00 us | 108.00 us | 197.00 us | -221.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.60% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 154 | 3.36 ms | mask_bound | 1.47 ms | 1.24 ms | 647.00 us | -357.00 us | -365.00 us | 107.00 us | 353.00 us | 5414 | 7 | 7 | 20709 | 5 | 59.69% | 62.13% | 2 | 1 | 19032 | 5978 | 12498 | 556 | 18213 | 13692 | 13692 | 0 | 0 | 638 | 564 |
| 49 | 3.35 ms | roi_bound | 992.00 us | 1.30 ms | 1.06 ms | -351.00 us | 108.00 us | 51.00 us | -59.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.47% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 169 | 3.34 ms | ccl_bound | 999.00 us | 1.37 ms | 971.00 us | -341.00 us | 101.00 us | -20.00 us | 29.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.92% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 60 | 3.34 ms | mixed | 1.43 ms | 1.36 ms | 546.00 us | -336.00 us | -331.00 us | -8.00 us | 454.00 us | 4761 | 6 | 6 | 15492 | 4 | 78.01% | 72.34% | 2 | 0 | 18562 | 5319 | 12719 | 524 | 17750 | 13844 | 13844 | 0 | 0 | 601 | 558 |
| 116 | 3.33 ms | aggregate_under_stage_targets | 1.06 ms | 1.31 ms | 965.00 us | -330.00 us | 44.00 us | 42.00 us | 35.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 83.62% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 117 | 3.32 ms | roi_bound | 1.02 ms | 1.21 ms | 1.09 ms | -317.00 us | 82.00 us | 141.00 us | -89.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.12% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 989.00 us | 1.35 ms | 941.00 us | -277.00 us | 111.00 us | 4.00 us | 59.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.12% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 0 | 3.27 ms | mask_bound | 1.29 ms | 1.19 ms | 794.00 us | -274.00 us | -190.00 us | 161.00 us | 206.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.17% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 171 | 3.26 ms | ccl_bound | 1.04 ms | 1.37 ms | 843.00 us | -259.00 us | 57.00 us | -22.00 us | 157.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.15% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 153 | 3.24 ms | aggregate_under_stage_targets | 1.06 ms | 1.22 ms | 963.00 us | -238.00 us | 43.00 us | 132.00 us | 37.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.32% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 28 | 3.23 ms | ccl_bound | 997.00 us | 1.48 ms | 759.00 us | -233.00 us | 103.00 us | -126.00 us | 241.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.36% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 199 | 3.22 ms | roi_bound | 999.00 us | 1.02 ms | 1.20 ms | -224.00 us | 101.00 us | 325.00 us | -199.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.64% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 36 | 3.22 ms | ccl_bound | 1.02 ms | 1.40 ms | 791.00 us | -216.00 us | 79.00 us | -54.00 us | 209.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.55% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 173 | 4.15 ms | mask_bound | 2.10 ms | 1.16 ms | 886.00 us | -1.15 ms | -999.00 us | 187.00 us | 114.00 us | 4671 | 12 | 12 | 27959 | 7 | 50.42% | 53.27% | 5 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |
| 76 | 3.17 ms | mask_bound | 1.52 ms | 1.02 ms | 636.00 us | -170.00 us | -416.00 us | 333.00 us | 364.00 us | 3682 | 8 | 8 | 17426 | 6 | 74.09% | 66.82% | 2 | 2 | 14557 | 4146 | 9972 | 439 | 13754 | 10926 | 10926 | 0 | 0 | 515 | 464 |
| 154 | 3.36 ms | mask_bound | 1.47 ms | 1.24 ms | 647.00 us | -357.00 us | -365.00 us | 107.00 us | 353.00 us | 5414 | 7 | 7 | 20709 | 5 | 59.69% | 62.13% | 2 | 1 | 19032 | 5978 | 12498 | 556 | 18213 | 13692 | 13692 | 0 | 0 | 638 | 564 |
| 60 | 3.34 ms | mixed | 1.43 ms | 1.36 ms | 546.00 us | -336.00 us | -331.00 us | -8.00 us | 454.00 us | 4761 | 6 | 6 | 15492 | 4 | 78.01% | 72.34% | 2 | 0 | 18562 | 5319 | 12719 | 524 | 17750 | 13844 | 13844 | 0 | 0 | 601 | 558 |
| 97 | 3.00 ms | on_target | 1.33 ms | 974.00 us | 691.00 us | 2.00 us | -232.00 us | 376.00 us | 309.00 us | 3542 | 9 | 9 | 21375 | 7 | 72.72% | 72.06% | 2 | 1 | 14285 | 3991 | 9871 | 423 | 13473 | 10786 | 10786 | 0 | 0 | 492 | 449 |
| 0 | 3.27 ms | mask_bound | 1.29 ms | 1.19 ms | 794.00 us | -274.00 us | -190.00 us | 161.00 us | 206.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.17% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 190 | 2.84 ms | on_target | 1.28 ms | 1.08 ms | 484.00 us | 160.00 us | -176.00 us | 271.00 us | 516.00 us | 3520 | 5 | 5 | 16176 | 3 | 47.27% | 60.33% | 2 | 2 | 15737 | 4050 | 11165 | 522 | 14912 | 12302 | 12302 | 0 | 0 | 615 | 530 |
| 115 | 3.18 ms | mask_bound | 1.25 ms | 1.25 ms | 678.00 us | -179.00 us | -146.00 us | 97.00 us | 322.00 us | 5110 | 6 | 6 | 24125 | 4 | 73.28% | 71.09% | 2 | 2 | 19216 | 5677 | 13005 | 534 | 18392 | 14145 | 14145 | 0 | 0 | 606 | 567 |
| 40 | 3.21 ms | mixed | 1.24 ms | 1.39 ms | 584.00 us | -214.00 us | -144.00 us | -35.00 us | 416.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.00% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 95 | 2.88 ms | on_target | 1.11 ms | 1.13 ms | 632.00 us | 123.00 us | -14.00 us | 220.00 us | 368.00 us | 4777 | 9 | 9 | 20419 | 6 | 58.74% | 59.49% | 3 | 2 | 16662 | 5227 | 11007 | 428 | 15841 | 11924 | 11924 | 0 | 0 | 489 | 450 |
| 75 | 2.60 ms | on_target | 1.11 ms | 1.01 ms | 476.00 us | 400.00 us | -13.00 us | 339.00 us | 524.00 us | 3722 | 6 | 6 | 13668 | 5 | 83.15% | 78.36% | 1 | 1 | 15065 | 4224 | 10374 | 467 | 14243 | 11393 | 11393 | 0 | 0 | 552 | 502 |
| 21 | 3.01 ms | aggregate_under_stage_targets | 1.09 ms | 1.17 ms | 753.00 us | -13.00 us | 6.00 us | 185.00 us | 247.00 us | 3923 | 9 | 9 | 20225 | 8 | 92.24% | 80.47% | 1 | 0 | 18320 | 4481 | 13335 | 504 | 17511 | 14438 | 14438 | 0 | 0 | 599 | 558 |
| 72 | 2.62 ms | on_target | 1.08 ms | 1.04 ms | 488.00 us | 383.00 us | 17.00 us | 305.00 us | 512.00 us | 3794 | 7 | 7 | 13922 | 5 | 70.20% | 67.82% | 2 | 1 | 15065 | 4215 | 10437 | 413 | 14234 | 11316 | 11316 | 0 | 0 | 466 | 421 |
| 134 | 2.42 ms | on_target | 1.08 ms | 935.00 us | 403.00 us | 579.00 us | 18.00 us | 415.00 us | 597.00 us | 2775 | 5 | 5 | 11931 | 2 | 31.35% | 42.43% | 3 | 2 | 13647 | 3280 | 9872 | 495 | 12845 | 10935 | 10935 | 0 | 0 | 568 | 505 |
| 133 | 2.51 ms | on_target | 1.08 ms | 930.00 us | 501.00 us | 489.00 us | 20.00 us | 420.00 us | 499.00 us | 2872 | 6 | 6 | 16734 | 4 | 59.42% | 64.67% | 2 | 2 | 13652 | 3371 | 9788 | 493 | 12862 | 10845 | 10845 | 0 | 0 | 564 | 499 |
| 4 | 2.77 ms | on_target | 1.08 ms | 1.08 ms | 608.00 us | 230.00 us | 22.00 us | 268.00 us | 392.00 us | 2664 | 8 | 8 | 15958 | 6 | 88.60% | 79.27% | 2 | 0 | 17673 | 3174 | 14009 | 490 | 16826 | 15081 | 15081 | 0 | 0 | 582 | 510 |
| 56 | 3.12 ms | aggregate_under_stage_targets | 1.06 ms | 1.29 ms | 762.00 us | -118.00 us | 35.00 us | 60.00 us | 238.00 us | 5157 | 10 | 10 | 20519 | 9 | 92.03% | 82.54% | 1 | 0 | 19243 | 5694 | 13058 | 491 | 18412 | 14135 | 14135 | 0 | 0 | 586 | 537 |
| 78 | 2.60 ms | on_target | 1.06 ms | 1.01 ms | 517.00 us | 403.00 us | 36.00 us | 335.00 us | 483.00 us | 3990 | 7 | 7 | 16200 | 5 | 70.03% | 69.05% | 2 | 1 | 15185 | 4407 | 10383 | 395 | 14372 | 11246 | 11246 | 0 | 0 | 468 | 417 |
| 58 | 2.66 ms | on_target | 1.06 ms | 1.16 ms | 436.00 us | 344.00 us | 43.00 us | 188.00 us | 564.00 us | 4394 | 6 | 6 | 11564 | 4 | 71.28% | 69.95% | 2 | 1 | 17710 | 4902 | 12327 | 481 | 16913 | 13370 | 13370 | 0 | 0 | 562 | 508 |
| 153 | 3.24 ms | aggregate_under_stage_targets | 1.06 ms | 1.22 ms | 963.00 us | -238.00 us | 43.00 us | 132.00 us | 37.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.32% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.97 ms | mixed | 1.00 ms | 1.75 ms | 1.22 ms | -967.00 us | 100.00 us | -401.00 us | -215.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.53% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 3.00 ms | on_target | 1.05 ms | 1.52 ms | 426.00 us | 5.00 us | 49.00 us | -167.00 us | 574.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.43% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 997.00 us | 1.48 ms | 759.00 us | -233.00 us | 103.00 us | -126.00 us | 241.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.36% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.09 ms | ccl_bound | 997.00 us | 1.46 ms | 639.00 us | -92.00 us | 103.00 us | -105.00 us | 361.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.62% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.93 ms | on_target | 1.01 ms | 1.44 ms | 480.00 us | 73.00 us | 94.00 us | -90.00 us | 520.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.45% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.95 ms | on_target | 1.00 ms | 1.42 ms | 523.00 us | 53.00 us | 96.00 us | -69.00 us | 477.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.30% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 27 | 3.44 ms | mixed | 995.00 us | 1.41 ms | 1.03 ms | -437.00 us | 105.00 us | -57.00 us | -34.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.52% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.22 ms | ccl_bound | 1.02 ms | 1.40 ms | 791.00 us | -216.00 us | 79.00 us | -54.00 us | 209.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.55% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 30 | 3.10 ms | ccl_bound | 992.00 us | 1.40 ms | 713.00 us | -104.00 us | 108.00 us | -48.00 us | 287.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 87.37% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 3.21 ms | mixed | 1.24 ms | 1.39 ms | 584.00 us | -214.00 us | -144.00 us | -35.00 us | 416.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.00% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 35 | 3.00 ms | ccl_bound | 991.00 us | 1.38 ms | 627.00 us | -3.00 us | 109.00 us | -34.00 us | 373.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.62% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.70 ms | on_target | 990.00 us | 1.38 ms | 327.00 us | 300.00 us | 110.00 us | -32.00 us | 673.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.46% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 171 | 3.26 ms | ccl_bound | 1.04 ms | 1.37 ms | 843.00 us | -259.00 us | 57.00 us | -22.00 us | 157.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.15% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 169 | 3.34 ms | ccl_bound | 999.00 us | 1.37 ms | 971.00 us | -341.00 us | 101.00 us | -20.00 us | 29.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.92% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 60 | 3.34 ms | mixed | 1.43 ms | 1.36 ms | 546.00 us | -336.00 us | -331.00 us | -8.00 us | 454.00 us | 4761 | 6 | 6 | 15492 | 4 | 78.01% | 72.34% | 2 | 0 | 18562 | 5319 | 12719 | 524 | 17750 | 13844 | 13844 | 0 | 0 | 601 | 558 |
| 33 | 2.91 ms | on_target | 1.02 ms | 1.35 ms | 539.00 us | 87.00 us | 80.00 us | -3.00 us | 461.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.57% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 34 | 3.16 ms | ccl_bound | 1.01 ms | 1.35 ms | 793.00 us | -158.00 us | 89.00 us | -3.00 us | 207.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.57% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 989.00 us | 1.35 ms | 941.00 us | -277.00 us | 111.00 us | 4.00 us | 59.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.12% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 123 | 2.90 ms | on_target | 985.00 us | 1.34 ms | 575.00 us | 98.00 us | 115.00 us | 10.00 us | 425.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.47% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 41 | 2.68 ms | on_target | 1.02 ms | 1.32 ms | 342.00 us | 317.00 us | 79.00 us | 32.00 us | 658.00 us | 5428 | 5 | 5 | 8385 | 5 | 100.00% | 86.54% | 0 | 0 | 20105 | 5976 | 13624 | 505 | 19281 | 14713 | 14713 | 0 | 0 | 584 | 548 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.81 ms | roi_bound | 1.03 ms | 1.11 ms | 1.66 ms | -807.00 us | 65.00 us | 242.00 us | -663.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 84.78% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.37 ms | roi_bound | 992.00 us | 1.15 ms | 1.22 ms | -367.00 us | 108.00 us | 197.00 us | -221.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.60% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 3.97 ms | mixed | 1.00 ms | 1.75 ms | 1.22 ms | -967.00 us | 100.00 us | -401.00 us | -215.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.53% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 199 | 3.22 ms | roi_bound | 999.00 us | 1.02 ms | 1.20 ms | -224.00 us | 101.00 us | 325.00 us | -199.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.64% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 20 | 3.37 ms | roi_bound | 994.00 us | 1.22 ms | 1.16 ms | -373.00 us | 106.00 us | 129.00 us | -157.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 74.24% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 3.43 ms | roi_bound | 1.02 ms | 1.28 ms | 1.13 ms | -434.00 us | 83.00 us | 68.00 us | -133.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.25% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 3.15 ms | roi_bound | 1.00 ms | 1.04 ms | 1.11 ms | -154.00 us | 98.00 us | 310.00 us | -110.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.57% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.32 ms | roi_bound | 1.02 ms | 1.21 ms | 1.09 ms | -317.00 us | 82.00 us | 141.00 us | -89.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.12% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 3.35 ms | roi_bound | 992.00 us | 1.30 ms | 1.06 ms | -351.00 us | 108.00 us | 51.00 us | -59.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.47% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 3.21 ms | roi_bound | 997.00 us | 1.18 ms | 1.04 ms | -213.00 us | 103.00 us | 175.00 us | -41.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.11% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.44 ms | mixed | 995.00 us | 1.41 ms | 1.03 ms | -437.00 us | 105.00 us | -57.00 us | -34.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.52% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 2.99 ms | on_target | 1.00 ms | 997.00 us | 991.00 us | 8.00 us | 97.00 us | 353.00 us | 9.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.09% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 169 | 3.34 ms | ccl_bound | 999.00 us | 1.37 ms | 971.00 us | -341.00 us | 101.00 us | -20.00 us | 29.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.92% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 116 | 3.33 ms | aggregate_under_stage_targets | 1.06 ms | 1.31 ms | 965.00 us | -330.00 us | 44.00 us | 42.00 us | 35.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 83.62% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 3.24 ms | aggregate_under_stage_targets | 1.06 ms | 1.22 ms | 963.00 us | -238.00 us | 43.00 us | 132.00 us | 37.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.32% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 163 | 3.04 ms | aggregate_under_stage_targets | 1.00 ms | 1.09 ms | 953.00 us | -42.00 us | 99.00 us | 263.00 us | 47.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 82.47% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 989.00 us | 1.35 ms | 941.00 us | -277.00 us | 111.00 us | 4.00 us | 59.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.12% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 157 | 3.05 ms | aggregate_under_stage_targets | 1.00 ms | 1.11 ms | 941.00 us | -54.00 us | 98.00 us | 240.00 us | 59.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.82% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 130 | 3.02 ms | aggregate_under_stage_targets | 1.02 ms | 1.07 ms | 934.00 us | -24.00 us | 79.00 us | 282.00 us | 66.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 65.84% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 77 | 2.97 ms | on_target | 1.05 ms | 987.00 us | 931.00 us | 31.00 us | 49.00 us | 363.00 us | 69.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 77.55% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.43 ms | roi_bound | 1.02 ms | 1.28 ms | 1.13 ms | -434.00 us | 83.00 us | 68.00 us | -133.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.25% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.81 ms | roi_bound | 1.03 ms | 1.11 ms | 1.66 ms | -807.00 us | 65.00 us | 242.00 us | -663.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 84.78% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.32 ms | roi_bound | 1.02 ms | 1.21 ms | 1.09 ms | -317.00 us | 82.00 us | 141.00 us | -89.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.12% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 989.00 us | 1.35 ms | 941.00 us | -277.00 us | 111.00 us | 4.00 us | 59.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.12% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 3.02 ms | aggregate_under_stage_targets | 1.02 ms | 1.07 ms | 934.00 us | -24.00 us | 79.00 us | 282.00 us | 66.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 65.84% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.97 ms | on_target | 991.00 us | 1.14 ms | 838.00 us | 32.00 us | 109.00 us | 212.00 us | 162.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 57.75% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.33 ms | aggregate_under_stage_targets | 1.06 ms | 1.31 ms | 965.00 us | -330.00 us | 44.00 us | 42.00 us | 35.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 83.62% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.37 ms | roi_bound | 992.00 us | 1.15 ms | 1.22 ms | -367.00 us | 108.00 us | 197.00 us | -221.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.60% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.82 ms | on_target | 1.00 ms | 1.01 ms | 804.00 us | 183.00 us | 100.00 us | 338.00 us | 196.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 61.94% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.22 ms | roi_bound | 999.00 us | 1.02 ms | 1.20 ms | -224.00 us | 101.00 us | 325.00 us | -199.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.64% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.21 ms | roi_bound | 997.00 us | 1.18 ms | 1.04 ms | -213.00 us | 103.00 us | 175.00 us | -41.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.11% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.15 ms | roi_bound | 1.00 ms | 1.04 ms | 1.11 ms | -154.00 us | 98.00 us | 310.00 us | -110.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.57% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.05 ms | aggregate_under_stage_targets | 1.00 ms | 1.11 ms | 941.00 us | -54.00 us | 98.00 us | 240.00 us | 59.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.82% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.37 ms | roi_bound | 994.00 us | 1.22 ms | 1.16 ms | -373.00 us | 106.00 us | 129.00 us | -157.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 74.24% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.35 ms | roi_bound | 992.00 us | 1.30 ms | 1.06 ms | -351.00 us | 108.00 us | 51.00 us | -59.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.47% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.97 ms | mixed | 1.00 ms | 1.75 ms | 1.22 ms | -967.00 us | 100.00 us | -401.00 us | -215.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.53% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.95 ms | on_target | 1.03 ms | 1.03 ms | 880.00 us | 53.00 us | 67.00 us | 317.00 us | 120.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 85.90% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.99 ms | on_target | 1.00 ms | 997.00 us | 991.00 us | 8.00 us | 97.00 us | 353.00 us | 9.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.09% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.79 ms | on_target | 998.00 us | 1.05 ms | 745.00 us | 205.00 us | 102.00 us | 300.00 us | 255.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 52.48% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.34 ms | ccl_bound | 999.00 us | 1.37 ms | 971.00 us | -341.00 us | 101.00 us | -20.00 us | 29.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.92% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.97 ms | mixed | 1.00 ms | 1.75 ms | 1.22 ms | -967.00 us | 100.00 us | -401.00 us | -215.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.53% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 3.00 ms | on_target | 1.05 ms | 1.52 ms | 426.00 us | 5.00 us | 49.00 us | -167.00 us | 574.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.43% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 997.00 us | 1.48 ms | 759.00 us | -233.00 us | 103.00 us | -126.00 us | 241.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.36% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.93 ms | on_target | 1.01 ms | 1.44 ms | 480.00 us | 73.00 us | 94.00 us | -90.00 us | 520.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.45% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.09 ms | ccl_bound | 997.00 us | 1.46 ms | 639.00 us | -92.00 us | 103.00 us | -105.00 us | 361.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.62% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.95 ms | on_target | 1.00 ms | 1.42 ms | 523.00 us | 53.00 us | 96.00 us | -69.00 us | 477.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.30% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.34 ms | ccl_bound | 999.00 us | 1.37 ms | 971.00 us | -341.00 us | 101.00 us | -20.00 us | 29.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.92% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.10 ms | ccl_bound | 992.00 us | 1.40 ms | 713.00 us | -104.00 us | 108.00 us | -48.00 us | 287.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 87.37% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 3.21 ms | mixed | 1.24 ms | 1.39 ms | 584.00 us | -214.00 us | -144.00 us | -35.00 us | 416.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.00% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 989.00 us | 1.35 ms | 941.00 us | -277.00 us | 111.00 us | 4.00 us | 59.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.12% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.14 ms | aggregate_under_stage_targets | 1.00 ms | 1.31 ms | 822.00 us | -138.00 us | 99.00 us | 36.00 us | 178.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.42% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.70 ms | on_target | 990.00 us | 1.38 ms | 327.00 us | 300.00 us | 110.00 us | -32.00 us | 673.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.46% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.90 ms | on_target | 985.00 us | 1.34 ms | 575.00 us | 98.00 us | 115.00 us | 10.00 us | 425.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.47% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.99 ms | on_target | 1.04 ms | 1.31 ms | 634.00 us | 8.00 us | 57.00 us | 37.00 us | 366.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 53.94% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.44 ms | mixed | 995.00 us | 1.41 ms | 1.03 ms | -437.00 us | 105.00 us | -57.00 us | -34.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.52% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.22 ms | ccl_bound | 1.02 ms | 1.40 ms | 791.00 us | -216.00 us | 79.00 us | -54.00 us | 209.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.55% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.26 ms | ccl_bound | 1.04 ms | 1.37 ms | 843.00 us | -259.00 us | 57.00 us | -22.00 us | 157.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.15% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.95 ms | on_target | 1.03 ms | 1.31 ms | 600.00 us | 51.00 us | 65.00 us | 37.00 us | 400.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.50% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.00 ms | ccl_bound | 991.00 us | 1.38 ms | 627.00 us | -3.00 us | 109.00 us | -34.00 us | 373.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.62% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.91 ms | on_target | 1.02 ms | 1.35 ms | 539.00 us | 87.00 us | 80.00 us | -3.00 us | 461.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.57% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.97 ms | mixed | 1.00 ms | 1.75 ms | 1.22 ms | -967.00 us | 100.00 us | -401.00 us | -215.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 83.53% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 3.00 ms | on_target | 1.05 ms | 1.52 ms | 426.00 us | 5.00 us | 49.00 us | -167.00 us | 574.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.43% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.23 ms | ccl_bound | 997.00 us | 1.48 ms | 759.00 us | -233.00 us | 103.00 us | -126.00 us | 241.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.36% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.09 ms | ccl_bound | 997.00 us | 1.46 ms | 639.00 us | -92.00 us | 103.00 us | -105.00 us | 361.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.62% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.93 ms | on_target | 1.01 ms | 1.44 ms | 480.00 us | 73.00 us | 94.00 us | -90.00 us | 520.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.45% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.95 ms | on_target | 1.00 ms | 1.42 ms | 523.00 us | 53.00 us | 96.00 us | -69.00 us | 477.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.30% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.10 ms | ccl_bound | 992.00 us | 1.40 ms | 713.00 us | -104.00 us | 108.00 us | -48.00 us | 287.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 87.37% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.44 ms | mixed | 995.00 us | 1.41 ms | 1.03 ms | -437.00 us | 105.00 us | -57.00 us | -34.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.52% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.00 ms | ccl_bound | 991.00 us | 1.38 ms | 627.00 us | -3.00 us | 109.00 us | -34.00 us | 373.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.62% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.70 ms | on_target | 990.00 us | 1.38 ms | 327.00 us | 300.00 us | 110.00 us | -32.00 us | 673.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.46% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.22 ms | ccl_bound | 1.02 ms | 1.40 ms | 791.00 us | -216.00 us | 79.00 us | -54.00 us | 209.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.55% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.16 ms | ccl_bound | 1.01 ms | 1.35 ms | 793.00 us | -158.00 us | 89.00 us | -3.00 us | 207.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.57% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.91 ms | on_target | 1.02 ms | 1.35 ms | 539.00 us | 87.00 us | 80.00 us | -3.00 us | 461.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.57% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 3.21 ms | mixed | 1.24 ms | 1.39 ms | 584.00 us | -214.00 us | -144.00 us | -35.00 us | 416.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.00% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.28 ms | aggregate_under_stage_targets | 989.00 us | 1.35 ms | 941.00 us | -277.00 us | 111.00 us | 4.00 us | 59.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.12% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.34 ms | ccl_bound | 999.00 us | 1.37 ms | 971.00 us | -341.00 us | 101.00 us | -20.00 us | 29.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.92% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.90 ms | on_target | 985.00 us | 1.34 ms | 575.00 us | 98.00 us | 115.00 us | 10.00 us | 425.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.47% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.82 ms | on_target | 1.00 ms | 1.31 ms | 502.00 us | 184.00 us | 99.00 us | 37.00 us | 498.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.30% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.95 ms | on_target | 1.03 ms | 1.31 ms | 600.00 us | 51.00 us | 65.00 us | 37.00 us | 400.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.50% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.88 ms | on_target | 984.00 us | 1.30 ms | 598.00 us | 118.00 us | 116.00 us | 51.00 us | 402.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 70.73% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

