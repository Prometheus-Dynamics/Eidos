# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- size: 1280x800
- frames: 200
- prefilter: roi_ccl=run_length, mask_mode=box_local_high_pass, roi_contour_algorithm=suzuki_external, roi_report_mode=fast_no_report, roi_timing_diagnostics=false, min_width=20, min_height=20, min_area=300, max_area=4294967295, min_extent_percent=15, max_extent_percent=90, min_aspect_x100=0, max_aspect_x100=300, roi_pad=2, roi_pad_max=2, roi_pad_divisor=8, merge_gap=0, max_rois=18446744073709551615, mask_row_bands=1, ccl_bands=4

| Diagnostic Feature | Active |
| --- | ---: |
| ccl-substage-timing | false |
| ccl-root-hit-diagnostics | false |
| threshold-substage-timing | false |
| roi-timing-diagnostics | false |
| require-production-comparable | true |
| production-comparable | true |

| Acceleration Feature | Active |
| --- | ---: |
| x86 | false |
| neon | true |
| simd | false |
| rayon | false |

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| estimated_total | 2.69 ms | 2.68 ms | 3.16 ms | 3.68 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 987.63 us | 1.08 ms | 1.48 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.15 ms | 1.14 ms | 1.39 ms | 1.66 ms |
| run_length_ccl_scan | 1.12 ms | 1.11 ms | 1.35 ms | 1.61 ms |
| run_length_ccl_finalize | 29.15 us | 28.81 us | 39.46 us | 51.26 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 29.15 us | 28.81 us | 39.46 us | 51.26 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 538.67 us | 525.28 us | 931.93 us | 1.40 ms |
| roi_decode | 10.79 us | 10.22 us | 19.18 us | 33.85 us |
| roi_prefilter_candidate_decode_total | 549.95 us | 537.22 us | 942.02 us | 1.41 ms |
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
| > 2.50 ms | 147 |
| > 3.00 ms | 29 |
| > 3.50 ms | 1 |
| > 4.00 ms | 0 |
| real max | 3.68 ms |
| diagnostic max without single slowest frame | 3.49 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 6 |
| ccl_bound | 6 |
| roi_bound | 3 |
| mixed | 1 |
| aggregate_under_stage_targets | 13 |
| total | 29 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 6 |
| ccl | 6 |
| roi | 3 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 1 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 13 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 29 |
| avg_zero_quad_area_share | 0.00% |
| avg_zero_quad_time_share | 0.00% |
| frames_zero_quad_area_ge_75pct | 0 |
| frames_zero_quad_time_ge_75pct | 0 |
| avg_zero_quad_rois | 0.00 |

- ROI tail class thresholds: `high_zero_quad` means zero-quad ROI time >= 75.00%; `large_area` means merged ROI area >= 40000 px.

| ROI Tail Class | Over-3ms Frames |
| --- | ---: |
| high_zero_quad | 0 |
| large_area | 5 |
| mixed_high_zero_quad_large_area | 0 |
| mixed_or_moderate | 24 |

| ROI Tail Class | mask_bound | ccl_bound | roi_bound | mixed | aggregate_under_stage_targets |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 0 | 0 | 0 | 0 | 0 |
| large_area | 0 | 0 | 1 | 0 | 4 |
| mixed_high_zero_quad_large_area | 0 | 0 | 0 | 0 | 0 |
| mixed_or_moderate | 6 | 6 | 2 | 1 | 9 |

| ROI Tail Class | Frames | Avg Total | Avg Mask | Avg CCL | Avg ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 0 | 0 ns | 0 ns | 0 ns | 0 ns |
| large_area | 5 | 3.19 ms | 986.00 us | 1.23 ms | 965.00 us |
| mixed_high_zero_quad_large_area | 0 | 0 ns | 0 ns | 0 ns | 0 ns |
| mixed_or_moderate | 24 | 3.14 ms | 1.09 ms | 1.28 ms | 773.00 us |

| ROI Tail Class | Frames | P95 Total | P95 Mask | P95 CCL | P95 ROI | Dominant P95 Stage |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| high_zero_quad | 0 | 0 ns | 0 ns | 0 ns | 0 ns | mask |
| large_area | 5 | 3.47 ms | 1.02 ms | 1.35 ms | 1.40 ms | roi |
| mixed_high_zero_quad_large_area | 0 | 0 ns | 0 ns | 0 ns | 0 ns | mask |
| mixed_or_moderate | 24 | 3.49 ms | 1.42 ms | 1.51 ms | 1.05 ms | ccl |

| ROI Tail Class | Frames | Max Total | Total Frame | Max Mask | Mask Frame | Max CCL | CCL Frame | Max ROI | ROI Frame | Dominant Max Stage |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| high_zero_quad | 0 | 0 ns | 0 | 0 ns | 0 | 0 ns | 0 | 0 ns | 0 | mask |
| large_area | 5 | 3.47 ms | 3 | 1.02 ms | 121 | 1.35 ms | 124 | 1.40 ms | 3 | roi |
| mixed_high_zero_quad_large_area | 0 | 0 ns | 0 | 0 ns | 0 | 0 ns | 0 | 0 ns | 0 | mask |
| mixed_or_moderate | 24 | 3.68 ms | 38 | 1.48 ms | 71 | 1.66 ms | 38 | 1.05 ms | 199 | ccl |

| Stable Dominant Stage | Matching ROI Tail Classes |
| --- | --- |
| mask | high_zero_quad, mixed_high_zero_quad_large_area |
| ccl | mixed_or_moderate |
| roi | large_area |

| ROI Tail Class | Dominant P95 Stage | Dominant Max Stage | Mismatch |
| --- | --- | --- | --- |
| high_zero_quad | mask | mask | no |
| large_area | roi | roi | no |
| mixed_high_zero_quad_large_area | mask | mask | no |
| mixed_or_moderate | ccl | ccl | no |

| ROI Tail Class | Diagnostic Implementation Implication |
| --- | --- |
| high_zero_quad | Prioritize no-candidate ROI scan/setup reduction; preserve all ROIs and contour outputs. |
| large_area | Prioritize broad ROI row-scan cost and area-proportional work; do not cap or shrink valid ROI coverage. |
| mixed_high_zero_quad_large_area | Prioritize reusable ROI scratch/setup plus row-scan reduction before run-list input experiments. |
| mixed_or_moderate | Treat as distributed pressure; look for common overhead and mask/CCL/ROI shaving rather than class-specific shortcuts. |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 6 | 8.67 | 23046.17 | 35425 | 13 | 0.00 | 0.00% | 0.00% | 0.00% | 0 | 0 |
| ccl_bound | 6 | 10.00 | 21779.17 | 28606 | 27 | 0.00 | 0.00% | 0.00% | 0.00% | 0 | 0 |
| roi_bound | 3 | 11.67 | 43226.00 | 51782 | 3 | 0.00 | 0.00% | 0.00% | 0.00% | 0 | 0 |
| mixed | 1 | 13.00 | 30351.00 | 30351 | 38 | 0.00 | 0.00% | 0.00% | 0.00% | 0 | 0 |
| aggregate_under_stage_targets | 13 | 9.77 | 34071.38 | 57681 | 121 | 0.00 | 0.00% | 0.00% | 0.00% | 0 | 0 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound max_area | mixed_or_moderate | 13 | 3.49 ms | 1.41 ms | 1.08 ms | 992.00 us | 16921 | 20.46% | 76.92% | 2.61% | 9 | 35425 | 9 | 35425 | 11934 | 0 | 0.00% | 0.00% | 2970 |
| mask_bound max_zero_quad_time | mixed_or_moderate | 180 | 3.06 ms | 1.42 ms | 1.23 ms | 413.00 us | 18469 | 27.93% | 68.80% | 3.26% | 7 | 16894 | 7 | 16894 | 4761 | 0 | 0.00% | 0.00% | 4521 |
| ccl_bound max_area | mixed_or_moderate | 27 | 3.38 ms | 1.01 ms | 1.42 ms | 944.00 us | 22255 | 29.43% | 68.13% | 2.43% | 14 | 28606 | 14 | 28606 | 3306 | 0 | 0.00% | 0.00% | 5958 |
| ccl_bound max_zero_quad_time | mixed_or_moderate | 166 | 3.01 ms | 996.00 us | 1.46 ms | 556.00 us | 16937 | 28.36% | 68.90% | 2.72% | 9 | 21492 | 8 | 20277 | 4020 | 0 | 0.00% | 0.00% | 4317 |
| roi_bound max_area | large_area | 3 | 3.47 ms | 982.00 us | 1.08 ms | 1.40 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 0 | 0.00% | 0.00% | 2748 |
| roi_bound max_zero_quad_time | mixed_or_moderate | 199 | 3.07 ms | 985.00 us | 1.03 ms | 1.05 ms | 15871 | 24.93% | 71.85% | 3.21% | 12 | 38466 | 12 | 38466 | 7176 | 0 | 0.00% | 0.00% | 3426 |
| mixed max_area | mixed_or_moderate | 38 | 3.68 ms | 975.00 us | 1.66 ms | 1.05 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 0 | 0.00% | 0.00% | 7905 |
| aggregate_under_stage_targets max_area | large_area | 121 | 3.24 ms | 1.02 ms | 1.29 ms | 931.00 us | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 0 | 0.00% | 0.00% | 5549 |
| aggregate_under_stage_targets max_zero_quad_time | mixed_or_moderate | 169 | 3.14 ms | 993.00 us | 1.34 ms | 809.00 us | 20835 | 32.91% | 64.43% | 2.64% | 12 | 29067 | 12 | 29067 | 4828 | 0 | 0.00% | 0.00% | 6277 |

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
| total | 38 | 3.68 ms | 975.00 us | 1.66 ms | 1.05 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 0 | 0.00% | 0.00% | 7905 |
| ccl | 38 | 3.68 ms | 975.00 us | 1.66 ms | 1.05 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 0 | 0.00% | 0.00% | 7905 |
| roi | 3 | 3.47 ms | 982.00 us | 1.08 ms | 1.40 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 0 | 0.00% | 0.00% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.68 ms | 1.66 ms | 1.05 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.68 ms | 1.66 ms | 1.05 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.47 ms | 1.08 ms | 1.40 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.47 ms | 982.00 us | 1.08 ms | 1.40 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 0 | 0.00% | 0.00% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 199 | 3.07 ms | 985.00 us | 1.03 ms | 1.05 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 0 | 0.00% | 0.00% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.40 ms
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


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.24 ms | 236.00 us | 1.02 ms | 1.29 ms | 931.00 us | 83.00 us | 64.00 us | 69.00 us | 19949 | 8 | 57681 |
| 49 | 3.21 ms | 213.00 us | 983.00 us | 1.29 ms | 940.00 us | 117.00 us | 62.00 us | 60.00 us | 20388 | 11 | 30573 |
| 20 | 3.19 ms | 188.00 us | 979.00 us | 1.23 ms | 981.00 us | 121.00 us | 124.00 us | 19.00 us | 19706 | 13 | 34001 |
| 169 | 3.14 ms | 140.00 us | 993.00 us | 1.34 ms | 809.00 us | 107.00 us | 13.00 us | 191.00 us | 20835 | 12 | 29067 |
| 117 | 3.14 ms | 138.00 us | 979.00 us | 1.22 ms | 938.00 us | 121.00 us | 130.00 us | 62.00 us | 18552 | 8 | 45267 |
| 124 | 3.09 ms | 91.00 us | 983.00 us | 1.35 ms | 761.00 us | 117.00 us | 4.00 us | 239.00 us | 20882 | 8 | 44015 |
| 56 | 3.05 ms | 46.00 us | 1.09 ms | 1.29 ms | 662.00 us | 6.00 us | 62.00 us | 338.00 us | 19243 | 10 | 20519 |
| 45 | 3.04 ms | 40.00 us | 993.00 us | 1.28 ms | 762.00 us | 107.00 us | 67.00 us | 238.00 us | 19890 | 11 | 24303 |
| 153 | 3.04 ms | 38.00 us | 992.00 us | 1.22 ms | 826.00 us | 108.00 us | 131.00 us | 174.00 us | 18634 | 11 | 28666 |
| 160 | 3.04 ms | 38.00 us | 977.00 us | 1.16 ms | 902.00 us | 123.00 us | 192.00 us | 98.00 us | 17533 | 8 | 35434 |
| 168 | 3.03 ms | 31.00 us | 1.00 ms | 1.32 ms | 707.00 us | 100.00 us | 27.00 us | 293.00 us | 20310 | 10 | 25278 |
| 165 | 3.00 ms | 3.00 us | 1.01 ms | 1.18 ms | 815.00 us | 90.00 us | 173.00 us | 185.00 us | 15847 | 11 | 27423 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 2 | 152.03 | 678 |
| mask_excess_over_stage_target_us | 0 | 55.86 | 384 |
| ccl_excess_over_stage_target_us | 0 | 26.07 | 307 |
| roi_excess_over_stage_target_us | 0 | 18.69 | 402 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 9 |
| ccl | 13 |
| roi | 7 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.68 ms | mixed | 975.00 us | 1.66 ms | 1.05 ms | -678.00 us | 125.00 us | -307.00 us | -46.00 us | 7905 | 13 | 13 | 30351 | 0 | 0.00% | 0.00% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 13 | 3.49 ms | mask_bound | 1.41 ms | 1.08 ms | 992.00 us | -486.00 us | -309.00 us | 265.00 us | 8.00 us | 2970 | 9 | 9 | 35425 | 0 | 0.00% | 0.00% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 3 | 3.47 ms | roi_bound | 982.00 us | 1.08 ms | 1.40 ms | -470.00 us | 118.00 us | 265.00 us | -402.00 us | 2748 | 13 | 13 | 51782 | 0 | 0.00% | 0.00% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 27 | 3.38 ms | ccl_bound | 1.01 ms | 1.42 ms | 944.00 us | -377.00 us | 85.00 us | -67.00 us | 56.00 us | 5958 | 14 | 14 | 28606 | 0 | 0.00% | 0.00% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 28 | 3.29 ms | ccl_bound | 1.10 ms | 1.51 ms | 677.00 us | -285.00 us | 4.00 us | -161.00 us | 323.00 us | 6691 | 11 | 11 | 20305 | 0 | 0.00% | 0.00% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 121 | 3.24 ms | aggregate_under_stage_targets | 1.02 ms | 1.29 ms | 931.00 us | -236.00 us | 83.00 us | 64.00 us | 69.00 us | 5549 | 12 | 8 | 57681 | 0 | 0.00% | 0.00% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 3.21 ms | aggregate_under_stage_targets | 983.00 us | 1.29 ms | 940.00 us | -213.00 us | 117.00 us | 62.00 us | 60.00 us | 5247 | 11 | 11 | 30573 | 0 | 0.00% | 0.00% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 0 | 3.21 ms | mask_bound | 1.27 ms | 1.25 ms | 689.00 us | -208.00 us | -174.00 us | 105.00 us | 311.00 us | 3389 | 9 | 9 | 21944 | 0 | 0.00% | 0.00% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 20 | 3.19 ms | aggregate_under_stage_targets | 979.00 us | 1.23 ms | 981.00 us | -188.00 us | 121.00 us | 124.00 us | 19.00 us | 4377 | 13 | 13 | 34001 | 0 | 0.00% | 0.00% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 161 | 3.16 ms | roi_bound | 974.00 us | 1.14 ms | 1.04 ms | -159.00 us | 126.00 us | 209.00 us | -44.00 us | 4787 | 10 | 10 | 39430 | 0 | 0.00% | 0.00% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 169 | 3.14 ms | aggregate_under_stage_targets | 993.00 us | 1.34 ms | 809.00 us | -140.00 us | 107.00 us | 13.00 us | 191.00 us | 6277 | 12 | 12 | 29067 | 0 | 0.00% | 0.00% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 71 | 3.14 ms | mask_bound | 1.48 ms | 1.09 ms | 566.00 us | -139.00 us | -384.00 us | 262.00 us | 434.00 us | 4170 | 8 | 8 | 18936 | 0 | 0.00% | 0.00% | 1 | 0 | 15944 | 4591 | 10960 | 393 | 15120 | 11809 | 11809 | 0 | 0 | 456 | 421 |
| 117 | 3.14 ms | aggregate_under_stage_targets | 979.00 us | 1.22 ms | 938.00 us | -138.00 us | 121.00 us | 130.00 us | 62.00 us | 4876 | 9 | 8 | 45267 | 0 | 0.00% | 0.00% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 151 | 3.10 ms | mask_bound | 1.40 ms | 1.02 ms | 685.00 us | -104.00 us | -300.00 us | 333.00 us | 315.00 us | 3166 | 12 | 12 | 26367 | 0 | 0.00% | 0.00% | 4 | 1 | 14787 | 3689 | 10583 | 515 | 13977 | 11698 | 11698 | 0 | 0 | 600 | 523 |
| 124 | 3.09 ms | aggregate_under_stage_targets | 983.00 us | 1.35 ms | 761.00 us | -91.00 us | 117.00 us | 4.00 us | 239.00 us | 6118 | 8 | 8 | 44015 | 0 | 0.00% | 0.00% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 119 | 3.08 ms | mask_bound | 1.23 ms | 1.34 ms | 504.00 us | -82.00 us | -134.00 us | 7.00 us | 496.00 us | 5449 | 7 | 7 | 18711 | 0 | 0.00% | 0.00% | 2 | 0 | 19623 | 6055 | 12995 | 573 | 18787 | 14233 | 14233 | 0 | 0 | 665 | 606 |
| 199 | 3.07 ms | roi_bound | 985.00 us | 1.03 ms | 1.05 ms | -66.00 us | 115.00 us | 320.00 us | -50.00 us | 3426 | 12 | 12 | 38466 | 0 | 0.00% | 0.00% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 180 | 3.06 ms | mask_bound | 1.42 ms | 1.23 ms | 413.00 us | -60.00 us | -319.00 us | 123.00 us | 587.00 us | 4521 | 7 | 7 | 16894 | 0 | 0.00% | 0.00% | 2 | 2 | 18469 | 5159 | 12707 | 603 | 17646 | 14023 | 14023 | 0 | 0 | 713 | 638 |
| 34 | 3.05 ms | ccl_bound | 975.00 us | 1.38 ms | 695.00 us | -48.00 us | 125.00 us | -26.00 us | 305.00 us | 5598 | 8 | 8 | 22403 | 0 | 0.00% | 0.00% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 56 | 3.05 ms | aggregate_under_stage_targets | 1.09 ms | 1.29 ms | 662.00 us | -46.00 us | 6.00 us | 62.00 us | 338.00 us | 5157 | 10 | 10 | 20519 | 0 | 0.00% | 0.00% | 1 | 0 | 19243 | 5694 | 13058 | 491 | 18412 | 14135 | 14135 | 0 | 0 | 586 | 537 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 71 | 3.14 ms | mask_bound | 1.48 ms | 1.09 ms | 566.00 us | -139.00 us | -384.00 us | 262.00 us | 434.00 us | 4170 | 8 | 8 | 18936 | 0 | 0.00% | 0.00% | 1 | 0 | 15944 | 4591 | 10960 | 393 | 15120 | 11809 | 11809 | 0 | 0 | 456 | 421 |
| 104 | 2.87 ms | on_target | 1.46 ms | 995.00 us | 419.00 us | 130.00 us | -355.00 us | 355.00 us | 581.00 us | 3583 | 6 | 6 | 16331 | 0 | 0.00% | 0.00% | 3 | 1 | 14762 | 3981 | 10401 | 380 | 13942 | 11217 | 11217 | 0 | 0 | 436 | 398 |
| 180 | 3.06 ms | mask_bound | 1.42 ms | 1.23 ms | 413.00 us | -60.00 us | -319.00 us | 123.00 us | 587.00 us | 4521 | 7 | 7 | 16894 | 0 | 0.00% | 0.00% | 2 | 2 | 18469 | 5159 | 12707 | 603 | 17646 | 14023 | 14023 | 0 | 0 | 713 | 638 |
| 13 | 3.49 ms | mask_bound | 1.41 ms | 1.08 ms | 992.00 us | -486.00 us | -309.00 us | 265.00 us | 8.00 us | 2970 | 9 | 9 | 35425 | 0 | 0.00% | 0.00% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 151 | 3.10 ms | mask_bound | 1.40 ms | 1.02 ms | 685.00 us | -104.00 us | -300.00 us | 333.00 us | 315.00 us | 3166 | 12 | 12 | 26367 | 0 | 0.00% | 0.00% | 4 | 1 | 14787 | 3689 | 10583 | 515 | 13977 | 11698 | 11698 | 0 | 0 | 600 | 523 |
| 0 | 3.21 ms | mask_bound | 1.27 ms | 1.25 ms | 689.00 us | -208.00 us | -174.00 us | 105.00 us | 311.00 us | 3389 | 9 | 9 | 21944 | 0 | 0.00% | 0.00% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 119 | 3.08 ms | mask_bound | 1.23 ms | 1.34 ms | 504.00 us | -82.00 us | -134.00 us | 7.00 us | 496.00 us | 5449 | 7 | 7 | 18711 | 0 | 0.00% | 0.00% | 2 | 0 | 19623 | 6055 | 12995 | 573 | 18787 | 14233 | 14233 | 0 | 0 | 665 | 606 |
| 28 | 3.29 ms | ccl_bound | 1.10 ms | 1.51 ms | 677.00 us | -285.00 us | 4.00 us | -161.00 us | 323.00 us | 6691 | 11 | 11 | 20305 | 0 | 0.00% | 0.00% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 56 | 3.05 ms | aggregate_under_stage_targets | 1.09 ms | 1.29 ms | 662.00 us | -46.00 us | 6.00 us | 62.00 us | 338.00 us | 5157 | 10 | 10 | 20519 | 0 | 0.00% | 0.00% | 1 | 0 | 19243 | 5694 | 13058 | 491 | 18412 | 14135 | 14135 | 0 | 0 | 586 | 537 |
| 102 | 2.22 ms | on_target | 1.07 ms | 956.00 us | 188.00 us | 780.00 us | 25.00 us | 394.00 us | 812.00 us | 3167 | 3 | 3 | 8758 | 0 | 0.00% | 0.00% | 2 | 2 | 14286 | 3561 | 10354 | 371 | 13454 | 11150 | 11150 | 0 | 0 | 425 | 394 |
| 40 | 2.96 ms | on_target | 1.06 ms | 1.39 ms | 506.00 us | 43.00 us | 36.00 us | -36.00 us | 494.00 us | 6196 | 8 | 8 | 16728 | 0 | 0.00% | 0.00% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 44 | 2.85 ms | on_target | 1.06 ms | 1.19 ms | 601.00 us | 145.00 us | 40.00 us | 158.00 us | 399.00 us | 4328 | 7 | 7 | 18036 | 0 | 0.00% | 0.00% | 0 | 0 | 18720 | 4818 | 13443 | 459 | 17903 | 14431 | 14431 | 0 | 0 | 529 | 490 |
| 87 | 2.38 ms | on_target | 1.06 ms | 927.00 us | 392.00 us | 622.00 us | 43.00 us | 423.00 us | 608.00 us | 3023 | 5 | 5 | 11522 | 0 | 0.00% | 0.00% | 1 | 1 | 13505 | 3449 | 9670 | 386 | 12692 | 10526 | 10526 | 0 | 0 | 470 | 426 |
| 86 | 2.58 ms | on_target | 1.05 ms | 927.00 us | 598.00 us | 418.00 us | 45.00 us | 423.00 us | 402.00 us | 3141 | 10 | 10 | 21648 | 0 | 0.00% | 0.00% | 3 | 1 | 13689 | 3643 | 9592 | 454 | 12888 | 10598 | 10598 | 0 | 0 | 552 | 502 |
| 196 | 2.59 ms | on_target | 1.05 ms | 1.20 ms | 332.00 us | 413.00 us | 47.00 us | 149.00 us | 668.00 us | 4200 | 4 | 4 | 13609 | 0 | 0.00% | 0.00% | 2 | 2 | 17430 | 4748 | 12139 | 543 | 16596 | 13328 | 13328 | 0 | 0 | 646 | 548 |
| 11 | 2.91 ms | on_target | 1.05 ms | 1.14 ms | 726.00 us | 89.00 us | 53.00 us | 213.00 us | 274.00 us | 3123 | 9 | 9 | 25207 | 0 | 0.00% | 0.00% | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 26 | 2.65 ms | on_target | 1.04 ms | 1.23 ms | 376.00 us | 355.00 us | 63.00 us | 119.00 us | 624.00 us | 4563 | 5 | 5 | 11035 | 0 | 0.00% | 0.00% | 1 | 0 | 19289 | 5125 | 13663 | 501 | 18460 | 14776 | 14776 | 0 | 0 | 612 | 562 |
| 195 | 2.76 ms | on_target | 1.03 ms | 1.15 ms | 572.00 us | 244.00 us | 65.00 us | 202.00 us | 428.00 us | 4303 | 8 | 8 | 23796 | 0 | 0.00% | 0.00% | 3 | 2 | 17697 | 4852 | 12302 | 543 | 16857 | 13485 | 13485 | 0 | 0 | 640 | 549 |
| 164 | 2.88 ms | on_target | 1.03 ms | 1.08 ms | 774.00 us | 115.00 us | 71.00 us | 269.00 us | 226.00 us | 4197 | 11 | 11 | 28866 | 0 | 0.00% | 0.00% | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |
| 149 | 2.56 ms | on_target | 1.03 ms | 996.00 us | 537.00 us | 437.00 us | 72.00 us | 354.00 us | 463.00 us | 3189 | 7 | 7 | 22281 | 0 | 0.00% | 0.00% | 3 | 1 | 14648 | 3812 | 10259 | 577 | 13838 | 11529 | 11529 | 0 | 0 | 693 | 623 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.68 ms | mixed | 975.00 us | 1.66 ms | 1.05 ms | -678.00 us | 125.00 us | -307.00 us | -46.00 us | 7905 | 13 | 13 | 30351 | 0 | 0.00% | 0.00% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 28 | 3.29 ms | ccl_bound | 1.10 ms | 1.51 ms | 677.00 us | -285.00 us | 4.00 us | -161.00 us | 323.00 us | 6691 | 11 | 11 | 20305 | 0 | 0.00% | 0.00% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 39 | 2.86 ms | on_target | 982.00 us | 1.49 ms | 391.00 us | 138.00 us | 118.00 us | -138.00 us | 609.00 us | 7041 | 6 | 6 | 11430 | 0 | 0.00% | 0.00% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 29 | 2.88 ms | on_target | 996.00 us | 1.46 ms | 424.00 us | 117.00 us | 104.00 us | -112.00 us | 576.00 us | 6541 | 6 | 6 | 12074 | 0 | 0.00% | 0.00% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 166 | 3.01 ms | ccl_bound | 996.00 us | 1.46 ms | 556.00 us | -11.00 us | 104.00 us | -108.00 us | 444.00 us | 4317 | 9 | 8 | 20277 | 0 | 0.00% | 0.00% | 4 | 1 | 16937 | 4804 | 11671 | 462 | 16140 | 12686 | 12686 | 0 | 0 | 553 | 487 |
| 37 | 2.98 ms | on_target | 972.00 us | 1.45 ms | 556.00 us | 25.00 us | 128.00 us | -96.00 us | 444.00 us | 6489 | 9 | 9 | 17349 | 0 | 0.00% | 0.00% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.86 ms | on_target | 979.00 us | 1.43 ms | 455.00 us | 137.00 us | 121.00 us | -79.00 us | 545.00 us | 6480 | 7 | 7 | 13027 | 0 | 0.00% | 0.00% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 27 | 3.38 ms | ccl_bound | 1.01 ms | 1.42 ms | 944.00 us | -377.00 us | 85.00 us | -67.00 us | 56.00 us | 5958 | 14 | 14 | 28606 | 0 | 0.00% | 0.00% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 30 | 3.02 ms | ccl_bound | 978.00 us | 1.40 ms | 637.00 us | -19.00 us | 122.00 us | -52.00 us | 363.00 us | 6244 | 8 | 8 | 17452 | 0 | 0.00% | 0.00% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 32 | 2.65 ms | on_target | 979.00 us | 1.39 ms | 286.00 us | 347.00 us | 121.00 us | -37.00 us | 714.00 us | 6072 | 3 | 3 | 8390 | 0 | 0.00% | 0.00% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 35 | 2.89 ms | on_target | 969.00 us | 1.39 ms | 536.00 us | 107.00 us | 131.00 us | -37.00 us | 464.00 us | 5691 | 10 | 10 | 16879 | 0 | 0.00% | 0.00% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 40 | 2.96 ms | on_target | 1.06 ms | 1.39 ms | 506.00 us | 43.00 us | 36.00 us | -36.00 us | 494.00 us | 6196 | 8 | 8 | 16728 | 0 | 0.00% | 0.00% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 36 | 3.01 ms | ccl_bound | 976.00 us | 1.39 ms | 651.00 us | -13.00 us | 124.00 us | -35.00 us | 349.00 us | 5786 | 11 | 11 | 21632 | 0 | 0.00% | 0.00% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.05 ms | ccl_bound | 975.00 us | 1.38 ms | 695.00 us | -48.00 us | 125.00 us | -26.00 us | 305.00 us | 5598 | 8 | 8 | 22403 | 0 | 0.00% | 0.00% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.81 ms | on_target | 989.00 us | 1.36 ms | 461.00 us | 190.00 us | 111.00 us | -9.00 us | 539.00 us | 5677 | 8 | 8 | 15495 | 0 | 0.00% | 0.00% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 41 | 2.73 ms | on_target | 1.02 ms | 1.36 ms | 350.00 us | 268.00 us | 76.00 us | -8.00 us | 650.00 us | 5428 | 5 | 5 | 8385 | 0 | 0.00% | 0.00% | 0 | 0 | 20105 | 5976 | 13624 | 505 | 19281 | 14713 | 14713 | 0 | 0 | 584 | 548 |
| 124 | 3.09 ms | aggregate_under_stage_targets | 983.00 us | 1.35 ms | 761.00 us | -91.00 us | 117.00 us | 4.00 us | 239.00 us | 6118 | 8 | 8 | 44015 | 0 | 0.00% | 0.00% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 119 | 3.08 ms | mask_bound | 1.23 ms | 1.34 ms | 504.00 us | -82.00 us | -134.00 us | 7.00 us | 496.00 us | 5449 | 7 | 7 | 18711 | 0 | 0.00% | 0.00% | 2 | 0 | 19623 | 6055 | 12995 | 573 | 18787 | 14233 | 14233 | 0 | 0 | 665 | 606 |
| 169 | 3.14 ms | aggregate_under_stage_targets | 993.00 us | 1.34 ms | 809.00 us | -140.00 us | 107.00 us | 13.00 us | 191.00 us | 6277 | 12 | 12 | 29067 | 0 | 0.00% | 0.00% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.82 ms | on_target | 999.00 us | 1.33 ms | 486.00 us | 181.00 us | 101.00 us | 17.00 us | 514.00 us | 6036 | 8 | 8 | 19225 | 0 | 0.00% | 0.00% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.47 ms | roi_bound | 982.00 us | 1.08 ms | 1.40 ms | -470.00 us | 118.00 us | 265.00 us | -402.00 us | 2748 | 13 | 13 | 51782 | 0 | 0.00% | 0.00% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 199 | 3.07 ms | roi_bound | 985.00 us | 1.03 ms | 1.05 ms | -66.00 us | 115.00 us | 320.00 us | -50.00 us | 3426 | 12 | 12 | 38466 | 0 | 0.00% | 0.00% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.68 ms | mixed | 975.00 us | 1.66 ms | 1.05 ms | -678.00 us | 125.00 us | -307.00 us | -46.00 us | 7905 | 13 | 13 | 30351 | 0 | 0.00% | 0.00% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 161 | 3.16 ms | roi_bound | 974.00 us | 1.14 ms | 1.04 ms | -159.00 us | 126.00 us | 209.00 us | -44.00 us | 4787 | 10 | 10 | 39430 | 0 | 0.00% | 0.00% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 13 | 3.49 ms | mask_bound | 1.41 ms | 1.08 ms | 992.00 us | -486.00 us | -309.00 us | 265.00 us | 8.00 us | 2970 | 9 | 9 | 35425 | 0 | 0.00% | 0.00% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 20 | 3.19 ms | aggregate_under_stage_targets | 979.00 us | 1.23 ms | 981.00 us | -188.00 us | 121.00 us | 124.00 us | 19.00 us | 4377 | 13 | 13 | 34001 | 0 | 0.00% | 0.00% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 27 | 3.38 ms | ccl_bound | 1.01 ms | 1.42 ms | 944.00 us | -377.00 us | 85.00 us | -67.00 us | 56.00 us | 5958 | 14 | 14 | 28606 | 0 | 0.00% | 0.00% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 49 | 3.21 ms | aggregate_under_stage_targets | 983.00 us | 1.29 ms | 940.00 us | -213.00 us | 117.00 us | 62.00 us | 60.00 us | 5247 | 11 | 11 | 30573 | 0 | 0.00% | 0.00% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 117 | 3.14 ms | aggregate_under_stage_targets | 979.00 us | 1.22 ms | 938.00 us | -138.00 us | 121.00 us | 130.00 us | 62.00 us | 4876 | 9 | 8 | 45267 | 0 | 0.00% | 0.00% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 121 | 3.24 ms | aggregate_under_stage_targets | 1.02 ms | 1.29 ms | 931.00 us | -236.00 us | 83.00 us | 64.00 us | 69.00 us | 5549 | 12 | 8 | 57681 | 0 | 0.00% | 0.00% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 160 | 3.04 ms | aggregate_under_stage_targets | 977.00 us | 1.16 ms | 902.00 us | -38.00 us | 123.00 us | 192.00 us | 98.00 us | 4995 | 9 | 8 | 35434 | 0 | 0.00% | 0.00% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 150 | 2.88 ms | on_target | 997.00 us | 1.03 ms | 850.00 us | 121.00 us | 103.00 us | 318.00 us | 150.00 us | 3281 | 12 | 12 | 29676 | 0 | 0.00% | 0.00% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 3.04 ms | aggregate_under_stage_targets | 992.00 us | 1.22 ms | 826.00 us | -38.00 us | 108.00 us | 131.00 us | 174.00 us | 5102 | 11 | 11 | 28666 | 0 | 0.00% | 0.00% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 163 | 2.90 ms | on_target | 987.00 us | 1.09 ms | 820.00 us | 99.00 us | 113.00 us | 257.00 us | 180.00 us | 4382 | 10 | 10 | 28709 | 0 | 0.00% | 0.00% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 165 | 3.00 ms | aggregate_under_stage_targets | 1.01 ms | 1.18 ms | 815.00 us | -3.00 us | 90.00 us | 173.00 us | 185.00 us | 4035 | 11 | 11 | 27423 | 0 | 0.00% | 0.00% | 4 | 2 | 15847 | 4556 | 10787 | 504 | 15028 | 11882 | 11882 | 0 | 0 | 591 | 521 |
| 169 | 3.14 ms | aggregate_under_stage_targets | 993.00 us | 1.34 ms | 809.00 us | -140.00 us | 107.00 us | 13.00 us | 191.00 us | 6277 | 12 | 12 | 29067 | 0 | 0.00% | 0.00% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 77 | 2.76 ms | on_target | 977.00 us | 977.00 us | 807.00 us | 237.00 us | 123.00 us | 373.00 us | 193.00 us | 3676 | 12 | 12 | 27260 | 0 | 0.00% | 0.00% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 116 | 3.00 ms | aggregate_under_stage_targets | 972.00 us | 1.24 ms | 793.00 us | -2.00 us | 128.00 us | 114.00 us | 207.00 us | 5045 | 6 | 6 | 40701 | 0 | 0.00% | 0.00% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 70 | 2.98 ms | on_target | 1.01 ms | 1.17 ms | 792.00 us | 25.00 us | 89.00 us | 180.00 us | 208.00 us | 4667 | 10 | 10 | 25338 | 0 | 0.00% | 0.00% | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 157 | 2.88 ms | on_target | 989.00 us | 1.11 ms | 781.00 us | 115.00 us | 111.00 us | 237.00 us | 219.00 us | 4482 | 12 | 12 | 34474 | 0 | 0.00% | 0.00% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.24 ms | aggregate_under_stage_targets | 1.02 ms | 1.29 ms | 931.00 us | -236.00 us | 83.00 us | 64.00 us | 69.00 us | 5549 | 12 | 8 | 57681 | 0 | 0.00% | 0.00% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.47 ms | roi_bound | 982.00 us | 1.08 ms | 1.40 ms | -470.00 us | 118.00 us | 265.00 us | -402.00 us | 2748 | 13 | 13 | 51782 | 0 | 0.00% | 0.00% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.14 ms | aggregate_under_stage_targets | 979.00 us | 1.22 ms | 938.00 us | -138.00 us | 121.00 us | 130.00 us | 62.00 us | 4876 | 9 | 8 | 45267 | 0 | 0.00% | 0.00% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.09 ms | aggregate_under_stage_targets | 983.00 us | 1.35 ms | 761.00 us | -91.00 us | 117.00 us | 4.00 us | 239.00 us | 6118 | 8 | 8 | 44015 | 0 | 0.00% | 0.00% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.80 ms | on_target | 974.00 us | 1.07 ms | 756.00 us | 202.00 us | 126.00 us | 283.00 us | 244.00 us | 3807 | 9 | 9 | 43921 | 0 | 0.00% | 0.00% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.81 ms | on_target | 975.00 us | 1.14 ms | 690.00 us | 191.00 us | 125.00 us | 207.00 us | 310.00 us | 4549 | 7 | 7 | 42000 | 0 | 0.00% | 0.00% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.00 ms | aggregate_under_stage_targets | 972.00 us | 1.24 ms | 793.00 us | -2.00 us | 128.00 us | 114.00 us | 207.00 us | 5045 | 6 | 6 | 40701 | 0 | 0.00% | 0.00% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.16 ms | roi_bound | 974.00 us | 1.14 ms | 1.04 ms | -159.00 us | 126.00 us | 209.00 us | -44.00 us | 4787 | 10 | 10 | 39430 | 0 | 0.00% | 0.00% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.63 ms | on_target | 968.00 us | 1.01 ms | 648.00 us | 370.00 us | 132.00 us | 337.00 us | 352.00 us | 3487 | 7 | 6 | 38832 | 0 | 0.00% | 0.00% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.07 ms | roi_bound | 985.00 us | 1.03 ms | 1.05 ms | -66.00 us | 115.00 us | 320.00 us | -50.00 us | 3426 | 12 | 12 | 38466 | 0 | 0.00% | 0.00% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.04 ms | aggregate_under_stage_targets | 977.00 us | 1.16 ms | 902.00 us | -38.00 us | 123.00 us | 192.00 us | 98.00 us | 4995 | 9 | 8 | 35434 | 0 | 0.00% | 0.00% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.49 ms | mask_bound | 1.41 ms | 1.08 ms | 992.00 us | -486.00 us | -309.00 us | 265.00 us | 8.00 us | 2970 | 9 | 9 | 35425 | 0 | 0.00% | 0.00% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 2.88 ms | on_target | 989.00 us | 1.11 ms | 781.00 us | 115.00 us | 111.00 us | 237.00 us | 219.00 us | 4482 | 12 | 12 | 34474 | 0 | 0.00% | 0.00% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.19 ms | aggregate_under_stage_targets | 979.00 us | 1.23 ms | 981.00 us | -188.00 us | 121.00 us | 124.00 us | 19.00 us | 4377 | 13 | 13 | 34001 | 0 | 0.00% | 0.00% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.21 ms | aggregate_under_stage_targets | 983.00 us | 1.29 ms | 940.00 us | -213.00 us | 117.00 us | 62.00 us | 60.00 us | 5247 | 11 | 11 | 30573 | 0 | 0.00% | 0.00% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.68 ms | mixed | 975.00 us | 1.66 ms | 1.05 ms | -678.00 us | 125.00 us | -307.00 us | -46.00 us | 7905 | 13 | 13 | 30351 | 0 | 0.00% | 0.00% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.79 ms | on_target | 984.00 us | 1.05 ms | 759.00 us | 210.00 us | 116.00 us | 304.00 us | 241.00 us | 2854 | 10 | 10 | 30125 | 0 | 0.00% | 0.00% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.88 ms | on_target | 997.00 us | 1.03 ms | 850.00 us | 121.00 us | 103.00 us | 318.00 us | 150.00 us | 3281 | 12 | 12 | 29676 | 0 | 0.00% | 0.00% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.61 ms | on_target | 974.00 us | 1.03 ms | 608.00 us | 389.00 us | 126.00 us | 322.00 us | 392.00 us | 3424 | 9 | 9 | 29119 | 0 | 0.00% | 0.00% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.14 ms | aggregate_under_stage_targets | 993.00 us | 1.34 ms | 809.00 us | -140.00 us | 107.00 us | 13.00 us | 191.00 us | 6277 | 12 | 12 | 29067 | 0 | 0.00% | 0.00% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.68 ms | mixed | 975.00 us | 1.66 ms | 1.05 ms | -678.00 us | 125.00 us | -307.00 us | -46.00 us | 7905 | 13 | 13 | 30351 | 0 | 0.00% | 0.00% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.86 ms | on_target | 982.00 us | 1.49 ms | 391.00 us | 138.00 us | 118.00 us | -138.00 us | 609.00 us | 7041 | 6 | 6 | 11430 | 0 | 0.00% | 0.00% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.29 ms | ccl_bound | 1.10 ms | 1.51 ms | 677.00 us | -285.00 us | 4.00 us | -161.00 us | 323.00 us | 6691 | 11 | 11 | 20305 | 0 | 0.00% | 0.00% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.88 ms | on_target | 996.00 us | 1.46 ms | 424.00 us | 117.00 us | 104.00 us | -112.00 us | 576.00 us | 6541 | 6 | 6 | 12074 | 0 | 0.00% | 0.00% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 2.98 ms | on_target | 972.00 us | 1.45 ms | 556.00 us | 25.00 us | 128.00 us | -96.00 us | 444.00 us | 6489 | 9 | 9 | 17349 | 0 | 0.00% | 0.00% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.86 ms | on_target | 979.00 us | 1.43 ms | 455.00 us | 137.00 us | 121.00 us | -79.00 us | 545.00 us | 6480 | 7 | 7 | 13027 | 0 | 0.00% | 0.00% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.14 ms | aggregate_under_stage_targets | 993.00 us | 1.34 ms | 809.00 us | -140.00 us | 107.00 us | 13.00 us | 191.00 us | 6277 | 12 | 12 | 29067 | 0 | 0.00% | 0.00% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.02 ms | ccl_bound | 978.00 us | 1.40 ms | 637.00 us | -19.00 us | 122.00 us | -52.00 us | 363.00 us | 6244 | 8 | 8 | 17452 | 0 | 0.00% | 0.00% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.96 ms | on_target | 1.06 ms | 1.39 ms | 506.00 us | 43.00 us | 36.00 us | -36.00 us | 494.00 us | 6196 | 8 | 8 | 16728 | 0 | 0.00% | 0.00% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.09 ms | aggregate_under_stage_targets | 983.00 us | 1.35 ms | 761.00 us | -91.00 us | 117.00 us | 4.00 us | 239.00 us | 6118 | 8 | 8 | 44015 | 0 | 0.00% | 0.00% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.03 ms | aggregate_under_stage_targets | 1.00 ms | 1.32 ms | 707.00 us | -31.00 us | 100.00 us | 27.00 us | 293.00 us | 6113 | 10 | 10 | 25278 | 0 | 0.00% | 0.00% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.65 ms | on_target | 979.00 us | 1.39 ms | 286.00 us | 347.00 us | 121.00 us | -37.00 us | 714.00 us | 6072 | 3 | 3 | 8390 | 0 | 0.00% | 0.00% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.82 ms | on_target | 999.00 us | 1.33 ms | 486.00 us | 181.00 us | 101.00 us | 17.00 us | 514.00 us | 6036 | 8 | 8 | 19225 | 0 | 0.00% | 0.00% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.79 ms | on_target | 973.00 us | 1.28 ms | 533.00 us | 209.00 us | 127.00 us | 65.00 us | 467.00 us | 6023 | 7 | 7 | 18873 | 0 | 0.00% | 0.00% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.38 ms | ccl_bound | 1.01 ms | 1.42 ms | 944.00 us | -377.00 us | 85.00 us | -67.00 us | 56.00 us | 5958 | 14 | 14 | 28606 | 0 | 0.00% | 0.00% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.01 ms | ccl_bound | 976.00 us | 1.39 ms | 651.00 us | -13.00 us | 124.00 us | -35.00 us | 349.00 us | 5786 | 11 | 11 | 21632 | 0 | 0.00% | 0.00% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 2.95 ms | on_target | 980.00 us | 1.26 ms | 706.00 us | 52.00 us | 120.00 us | 90.00 us | 294.00 us | 5761 | 9 | 9 | 23900 | 0 | 0.00% | 0.00% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.83 ms | on_target | 989.00 us | 1.32 ms | 515.00 us | 175.00 us | 111.00 us | 30.00 us | 485.00 us | 5726 | 8 | 8 | 18190 | 0 | 0.00% | 0.00% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 2.89 ms | on_target | 969.00 us | 1.39 ms | 536.00 us | 107.00 us | 131.00 us | -37.00 us | 464.00 us | 5691 | 10 | 10 | 16879 | 0 | 0.00% | 0.00% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.81 ms | on_target | 989.00 us | 1.36 ms | 461.00 us | 190.00 us | 111.00 us | -9.00 us | 539.00 us | 5677 | 8 | 8 | 15495 | 0 | 0.00% | 0.00% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.68 ms | mixed | 975.00 us | 1.66 ms | 1.05 ms | -678.00 us | 125.00 us | -307.00 us | -46.00 us | 7905 | 13 | 13 | 30351 | 0 | 0.00% | 0.00% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.86 ms | on_target | 982.00 us | 1.49 ms | 391.00 us | 138.00 us | 118.00 us | -138.00 us | 609.00 us | 7041 | 6 | 6 | 11430 | 0 | 0.00% | 0.00% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.29 ms | ccl_bound | 1.10 ms | 1.51 ms | 677.00 us | -285.00 us | 4.00 us | -161.00 us | 323.00 us | 6691 | 11 | 11 | 20305 | 0 | 0.00% | 0.00% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 2.98 ms | on_target | 972.00 us | 1.45 ms | 556.00 us | 25.00 us | 128.00 us | -96.00 us | 444.00 us | 6489 | 9 | 9 | 17349 | 0 | 0.00% | 0.00% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.88 ms | on_target | 996.00 us | 1.46 ms | 424.00 us | 117.00 us | 104.00 us | -112.00 us | 576.00 us | 6541 | 6 | 6 | 12074 | 0 | 0.00% | 0.00% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.86 ms | on_target | 979.00 us | 1.43 ms | 455.00 us | 137.00 us | 121.00 us | -79.00 us | 545.00 us | 6480 | 7 | 7 | 13027 | 0 | 0.00% | 0.00% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.02 ms | ccl_bound | 978.00 us | 1.40 ms | 637.00 us | -19.00 us | 122.00 us | -52.00 us | 363.00 us | 6244 | 8 | 8 | 17452 | 0 | 0.00% | 0.00% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.38 ms | ccl_bound | 1.01 ms | 1.42 ms | 944.00 us | -377.00 us | 85.00 us | -67.00 us | 56.00 us | 5958 | 14 | 14 | 28606 | 0 | 0.00% | 0.00% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 2.89 ms | on_target | 969.00 us | 1.39 ms | 536.00 us | 107.00 us | 131.00 us | -37.00 us | 464.00 us | 5691 | 10 | 10 | 16879 | 0 | 0.00% | 0.00% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.65 ms | on_target | 979.00 us | 1.39 ms | 286.00 us | 347.00 us | 121.00 us | -37.00 us | 714.00 us | 6072 | 3 | 3 | 8390 | 0 | 0.00% | 0.00% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.01 ms | ccl_bound | 976.00 us | 1.39 ms | 651.00 us | -13.00 us | 124.00 us | -35.00 us | 349.00 us | 5786 | 11 | 11 | 21632 | 0 | 0.00% | 0.00% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.05 ms | ccl_bound | 975.00 us | 1.38 ms | 695.00 us | -48.00 us | 125.00 us | -26.00 us | 305.00 us | 5598 | 8 | 8 | 22403 | 0 | 0.00% | 0.00% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.81 ms | on_target | 989.00 us | 1.36 ms | 461.00 us | 190.00 us | 111.00 us | -9.00 us | 539.00 us | 5677 | 8 | 8 | 15495 | 0 | 0.00% | 0.00% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.96 ms | on_target | 1.06 ms | 1.39 ms | 506.00 us | 43.00 us | 36.00 us | -36.00 us | 494.00 us | 6196 | 8 | 8 | 16728 | 0 | 0.00% | 0.00% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.09 ms | aggregate_under_stage_targets | 983.00 us | 1.35 ms | 761.00 us | -91.00 us | 117.00 us | 4.00 us | 239.00 us | 6118 | 8 | 8 | 44015 | 0 | 0.00% | 0.00% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.14 ms | aggregate_under_stage_targets | 993.00 us | 1.34 ms | 809.00 us | -140.00 us | 107.00 us | 13.00 us | 191.00 us | 6277 | 12 | 12 | 29067 | 0 | 0.00% | 0.00% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.82 ms | on_target | 999.00 us | 1.33 ms | 486.00 us | 181.00 us | 101.00 us | 17.00 us | 514.00 us | 6036 | 8 | 8 | 19225 | 0 | 0.00% | 0.00% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.72 ms | on_target | 986.00 us | 1.30 ms | 433.00 us | 281.00 us | 114.00 us | 51.00 us | 567.00 us | 5312 | 7 | 7 | 13156 | 0 | 0.00% | 0.00% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.83 ms | on_target | 989.00 us | 1.32 ms | 515.00 us | 175.00 us | 111.00 us | 30.00 us | 485.00 us | 5726 | 8 | 8 | 18190 | 0 | 0.00% | 0.00% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.80 ms | on_target | 976.00 us | 1.29 ms | 527.00 us | 204.00 us | 124.00 us | 58.00 us | 473.00 us | 5562 | 5 | 5 | 19863 | 0 | 0.00% | 0.00% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

