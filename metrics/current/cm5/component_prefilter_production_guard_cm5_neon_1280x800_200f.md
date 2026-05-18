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

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| estimated_total | 2.68 ms | 2.66 ms | 3.15 ms | 3.69 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 992.31 us | 976.48 us | 1.06 ms | 1.45 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.14 ms | 1.13 ms | 1.39 ms | 1.67 ms |
| run_length_ccl_scan | 1.11 ms | 1.10 ms | 1.35 ms | 1.62 ms |
| run_length_ccl_finalize | 28.30 us | 27.61 us | 37.81 us | 46.67 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 28.30 us | 27.61 us | 37.81 us | 46.67 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 544.90 us | 531.07 us | 908.26 us | 1.44 ms |
| roi_decode | 10.97 us | 10.02 us | 23.00 us | 37.74 us |
| roi_prefilter_candidate_decode_total | 556.40 us | 536.91 us | 924.63 us | 1.45 ms |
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
| > 2.50 ms | 146 |
| > 3.00 ms | 20 |
| > 3.50 ms | 2 |
| > 4.00 ms | 0 |
| real max | 3.69 ms |
| diagnostic max without single slowest frame | 3.51 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 2 |
| ccl_bound | 5 |
| roi_bound | 4 |
| mixed | 1 |
| aggregate_under_stage_targets | 8 |
| total | 20 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 2 |
| ccl | 5 |
| roi | 4 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 1 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 8 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 20 |
| avg_zero_quad_area_share | 0.00% |
| avg_zero_quad_time_share | 0.00% |
| frames_zero_quad_area_ge_75pct | 0 |
| frames_zero_quad_time_ge_75pct | 0 |
| avg_zero_quad_rois | 0.00 |

- ROI tail class thresholds: `high_zero_quad` means zero-quad ROI time >= 75.00%; `large_area` means merged ROI area >= 40000 px.

| ROI Tail Class | Over-3ms Frames |
| --- | ---: |
| high_zero_quad | 0 |
| large_area | 4 |
| mixed_high_zero_quad_large_area | 0 |
| mixed_or_moderate | 16 |

| ROI Tail Class | mask_bound | ccl_bound | roi_bound | mixed | aggregate_under_stage_targets |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 0 | 0 | 0 | 0 | 0 |
| large_area | 0 | 0 | 1 | 0 | 3 |
| mixed_high_zero_quad_large_area | 0 | 0 | 0 | 0 | 0 |
| mixed_or_moderate | 2 | 5 | 3 | 1 | 5 |

| ROI Tail Class | Frames | Avg Total | Avg Mask | Avg CCL | Avg ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 0 | 0 ns | 0 ns | 0 ns | 0 ns |
| large_area | 4 | 3.25 ms | 1.00 ms | 1.23 ms | 1.02 ms |
| mixed_high_zero_quad_large_area | 0 | 0 ns | 0 ns | 0 ns | 0 ns |
| mixed_or_moderate | 16 | 3.18 ms | 1.04 ms | 1.30 ms | 837.00 us |

| ROI Tail Class | Frames | P95 Total | P95 Mask | P95 CCL | P95 ROI | Dominant P95 Stage |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| high_zero_quad | 0 | 0 ns | 0 ns | 0 ns | 0 ns | mask |
| large_area | 4 | 3.51 ms | 1.08 ms | 1.34 ms | 1.44 ms | roi |
| mixed_high_zero_quad_large_area | 0 | 0 ns | 0 ns | 0 ns | 0 ns | mask |
| mixed_or_moderate | 16 | 3.69 ms | 1.45 ms | 1.67 ms | 1.15 ms | ccl |

| ROI Tail Class | Frames | Max Total | Total Frame | Max Mask | Mask Frame | Max CCL | CCL Frame | Max ROI | ROI Frame | Dominant Max Stage |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| high_zero_quad | 0 | 0 ns | 0 | 0 ns | 0 | 0 ns | 0 | 0 ns | 0 | mask |
| large_area | 4 | 3.51 ms | 3 | 1.08 ms | 124 | 1.34 ms | 124 | 1.44 ms | 3 | roi |
| mixed_high_zero_quad_large_area | 0 | 0 ns | 0 | 0 ns | 0 | 0 ns | 0 | 0 ns | 0 | mask |
| mixed_or_moderate | 16 | 3.69 ms | 38 | 1.45 ms | 95 | 1.67 ms | 38 | 1.15 ms | 20 | ccl |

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
| mask_bound | 2 | 9.00 | 21181.50 | 21944 | 0 | 0.00 | 0.00% | 0.00% | 0.00% | 0 | 0 |
| ccl_bound | 5 | 10.40 | 22079.60 | 28606 | 27 | 0.00 | 0.00% | 0.00% | 0.00% | 0 | 0 |
| roi_bound | 4 | 12.00 | 40919.75 | 51782 | 3 | 0.00 | 0.00% | 0.00% | 0.00% | 0 | 0 |
| mixed | 1 | 13.00 | 30351.00 | 30351 | 38 | 0.00 | 0.00% | 0.00% | 0.00% | 0 | 0 |
| aggregate_under_stage_targets | 8 | 9.25 | 36652.00 | 57681 | 121 | 0.00 | 0.00% | 0.00% | 0.00% | 0 | 0 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound max_area | mixed_or_moderate | 0 | 3.12 ms | 1.24 ms | 1.19 ms | 698.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 0 | 0.00% | 0.00% | 3389 |
| mask_bound max_zero_quad_time | mixed_or_moderate | 95 | 3.13 ms | 1.45 ms | 1.14 ms | 540.00 us | 16662 | 31.37% | 66.06% | 2.56% | 9 | 20419 | 9 | 20419 | 2862 | 0 | 0.00% | 0.00% | 4777 |
| ccl_bound max_area | mixed_or_moderate | 27 | 3.27 ms | 970.00 us | 1.38 ms | 915.00 us | 22255 | 29.43% | 68.13% | 2.43% | 14 | 28606 | 14 | 28606 | 3306 | 0 | 0.00% | 0.00% | 5958 |
| ccl_bound max_zero_quad_time | mixed_or_moderate | 36 | 3.03 ms | 979.00 us | 1.39 ms | 666.00 us | 21869 | 28.91% | 68.73% | 2.35% | 11 | 21632 | 11 | 21632 | 3081 | 0 | 0.00% | 0.00% | 5786 |
| roi_bound max_area | large_area | 3 | 3.51 ms | 984.00 us | 1.08 ms | 1.44 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 0 | 0.00% | 0.00% | 2748 |
| roi_bound max_zero_quad_time | mixed_or_moderate | 199 | 3.04 ms | 957.00 us | 1.03 ms | 1.06 ms | 15871 | 24.93% | 71.85% | 3.21% | 12 | 38466 | 12 | 38466 | 7176 | 0 | 0.00% | 0.00% | 3426 |
| mixed max_area | mixed_or_moderate | 38 | 3.69 ms | 972.00 us | 1.67 ms | 1.05 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 0 | 0.00% | 0.00% | 7905 |
| aggregate_under_stage_targets max_area | large_area | 121 | 3.21 ms | 969.00 us | 1.31 ms | 933.00 us | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 0 | 0.00% | 0.00% | 5549 |
| aggregate_under_stage_targets max_zero_quad_time | mixed_or_moderate | 171 | 3.11 ms | 1.00 ms | 1.34 ms | 759.00 us | 19474 | 31.99% | 65.51% | 2.49% | 9 | 23900 | 9 | 23900 | 4830 | 0 | 0.00% | 0.00% | 5761 |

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
| total | 38 | 3.69 ms | 972.00 us | 1.67 ms | 1.05 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 0 | 0.00% | 0.00% | 7905 |
| ccl | 38 | 3.69 ms | 972.00 us | 1.67 ms | 1.05 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 0 | 0.00% | 0.00% | 7905 |
| roi | 3 | 3.51 ms | 984.00 us | 1.08 ms | 1.44 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 0 | 0.00% | 0.00% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.69 ms | 1.67 ms | 1.05 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.69 ms | 1.67 ms | 1.05 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.51 ms | 1.08 ms | 1.44 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.51 ms | 984.00 us | 1.08 ms | 1.44 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 0 | 0.00% | 0.00% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 199 | 3.04 ms | 957.00 us | 1.03 ms | 1.06 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 0 | 0.00% | 0.00% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.44 ms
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
| 49 | 3.37 ms | 365.00 us | 1.10 ms | 1.29 ms | 970.00 us | 0 ns | 57.00 us | 30.00 us | 20388 | 11 | 30573 |
| 121 | 3.21 ms | 213.00 us | 969.00 us | 1.31 ms | 933.00 us | 131.00 us | 40.00 us | 67.00 us | 19949 | 8 | 57681 |
| 124 | 3.20 ms | 204.00 us | 1.08 ms | 1.34 ms | 784.00 us | 20.00 us | 12.00 us | 216.00 us | 20882 | 8 | 44015 |
| 169 | 3.20 ms | 202.00 us | 1.02 ms | 1.35 ms | 834.00 us | 83.00 us | 0 ns | 166.00 us | 20835 | 12 | 29067 |
| 171 | 3.11 ms | 107.00 us | 1.00 ms | 1.34 ms | 759.00 us | 95.00 us | 9.00 us | 241.00 us | 19474 | 9 | 23900 |
| 117 | 3.07 ms | 71.00 us | 967.00 us | 1.20 ms | 908.00 us | 133.00 us | 154.00 us | 92.00 us | 18552 | 8 | 45267 |
| 160 | 3.05 ms | 48.00 us | 991.00 us | 1.16 ms | 900.00 us | 109.00 us | 194.00 us | 100.00 us | 17533 | 8 | 35434 |
| 155 | 3.03 ms | 29.00 us | 1.05 ms | 1.24 ms | 737.00 us | 48.00 us | 110.00 us | 263.00 us | 18632 | 10 | 27279 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 7 | 193.70 | 686 |
| mask_excess_over_stage_target_us | 0 | 24.10 | 346 |
| ccl_excess_over_stage_target_us | 0 | 29.95 | 315 |
| roi_excess_over_stage_target_us | 0 | 37.85 | 444 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 4 |
| ccl | 10 |
| roi | 6 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.69 ms | mixed | 972.00 us | 1.67 ms | 1.05 ms | -686.00 us | 128.00 us | -315.00 us | -48.00 us | 7905 | 13 | 13 | 30351 | 0 | 0.00% | 0.00% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.51 ms | roi_bound | 984.00 us | 1.08 ms | 1.44 ms | -514.00 us | 116.00 us | 265.00 us | -444.00 us | 2748 | 13 | 13 | 51782 | 0 | 0.00% | 0.00% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 20 | 3.39 ms | roi_bound | 1.01 ms | 1.22 ms | 1.15 ms | -386.00 us | 85.00 us | 132.00 us | -152.00 us | 4377 | 13 | 13 | 34001 | 0 | 0.00% | 0.00% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.37 ms | aggregate_under_stage_targets | 1.10 ms | 1.29 ms | 970.00 us | -365.00 us | 0 ns | 57.00 us | 30.00 us | 5247 | 11 | 11 | 30573 | 0 | 0.00% | 0.00% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 3.27 ms | ccl_bound | 970.00 us | 1.38 ms | 915.00 us | -269.00 us | 130.00 us | -33.00 us | 85.00 us | 5958 | 14 | 14 | 28606 | 0 | 0.00% | 0.00% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 3.21 ms | aggregate_under_stage_targets | 969.00 us | 1.31 ms | 933.00 us | -213.00 us | 131.00 us | 40.00 us | 67.00 us | 5549 | 12 | 8 | 57681 | 0 | 0.00% | 0.00% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 124 | 3.20 ms | aggregate_under_stage_targets | 1.08 ms | 1.34 ms | 784.00 us | -204.00 us | 20.00 us | 12.00 us | 216.00 us | 6118 | 8 | 8 | 44015 | 0 | 0.00% | 0.00% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.20 ms | aggregate_under_stage_targets | 1.02 ms | 1.35 ms | 834.00 us | -202.00 us | 83.00 us | 0 ns | 166.00 us | 6277 | 12 | 12 | 29067 | 0 | 0.00% | 0.00% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 161 | 3.18 ms | roi_bound | 972.00 us | 1.15 ms | 1.06 ms | -177.00 us | 128.00 us | 202.00 us | -56.00 us | 4787 | 10 | 10 | 39430 | 0 | 0.00% | 0.00% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 34 | 3.15 ms | ccl_bound | 1.01 ms | 1.39 ms | 759.00 us | -154.00 us | 93.00 us | -38.00 us | 241.00 us | 5598 | 8 | 8 | 22403 | 0 | 0.00% | 0.00% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 95 | 3.13 ms | mask_bound | 1.45 ms | 1.14 ms | 540.00 us | -126.00 us | -346.00 us | 211.00 us | 460.00 us | 4777 | 9 | 9 | 20419 | 0 | 0.00% | 0.00% | 3 | 2 | 16662 | 5227 | 11007 | 428 | 15841 | 11924 | 11924 | 0 | 0 | 489 | 450 |
| 0 | 3.12 ms | mask_bound | 1.24 ms | 1.19 ms | 698.00 us | -122.00 us | -136.00 us | 163.00 us | 302.00 us | 3389 | 9 | 9 | 21944 | 0 | 0.00% | 0.00% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 28 | 3.12 ms | ccl_bound | 973.00 us | 1.46 ms | 683.00 us | -116.00 us | 127.00 us | -109.00 us | 317.00 us | 6691 | 11 | 11 | 20305 | 0 | 0.00% | 0.00% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 171 | 3.11 ms | aggregate_under_stage_targets | 1.00 ms | 1.34 ms | 759.00 us | -107.00 us | 95.00 us | 9.00 us | 241.00 us | 5761 | 9 | 9 | 23900 | 0 | 0.00% | 0.00% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 117 | 3.07 ms | aggregate_under_stage_targets | 967.00 us | 1.20 ms | 908.00 us | -71.00 us | 133.00 us | 154.00 us | 92.00 us | 4876 | 9 | 8 | 45267 | 0 | 0.00% | 0.00% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 3.05 ms | aggregate_under_stage_targets | 991.00 us | 1.16 ms | 900.00 us | -48.00 us | 109.00 us | 194.00 us | 100.00 us | 4995 | 9 | 8 | 35434 | 0 | 0.00% | 0.00% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 199 | 3.04 ms | roi_bound | 957.00 us | 1.03 ms | 1.06 ms | -45.00 us | 143.00 us | 319.00 us | -57.00 us | 3426 | 12 | 12 | 38466 | 0 | 0.00% | 0.00% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 36 | 3.03 ms | ccl_bound | 979.00 us | 1.39 ms | 666.00 us | -33.00 us | 121.00 us | -38.00 us | 334.00 us | 5786 | 11 | 11 | 21632 | 0 | 0.00% | 0.00% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 155 | 3.03 ms | aggregate_under_stage_targets | 1.05 ms | 1.24 ms | 737.00 us | -29.00 us | 48.00 us | 110.00 us | 263.00 us | 5415 | 10 | 10 | 27279 | 0 | 0.00% | 0.00% | 4 | 1 | 18632 | 5995 | 12067 | 570 | 17792 | 13294 | 13294 | 0 | 0 | 657 | 580 |
| 30 | 3.01 ms | ccl_bound | 970.00 us | 1.42 ms | 621.00 us | -7.00 us | 130.00 us | -66.00 us | 379.00 us | 6244 | 8 | 8 | 17452 | 0 | 0.00% | 0.00% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 95 | 3.13 ms | mask_bound | 1.45 ms | 1.14 ms | 540.00 us | -126.00 us | -346.00 us | 211.00 us | 460.00 us | 4777 | 9 | 9 | 20419 | 0 | 0.00% | 0.00% | 3 | 2 | 16662 | 5227 | 11007 | 428 | 15841 | 11924 | 11924 | 0 | 0 | 489 | 450 |
| 64 | 2.79 ms | on_target | 1.41 ms | 1.13 ms | 246.00 us | 213.00 us | -314.00 us | 223.00 us | 754.00 us | 4211 | 4 | 4 | 7817 | 0 | 0.00% | 0.00% | 1 | 1 | 16941 | 4684 | 11801 | 456 | 16109 | 12772 | 12772 | 0 | 0 | 515 | 473 |
| 0 | 3.12 ms | mask_bound | 1.24 ms | 1.19 ms | 698.00 us | -122.00 us | -136.00 us | 163.00 us | 302.00 us | 3389 | 9 | 9 | 21944 | 0 | 0.00% | 0.00% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 4 | 2.70 ms | on_target | 1.10 ms | 1.07 ms | 525.00 us | 303.00 us | -2.00 us | 281.00 us | 475.00 us | 2664 | 8 | 8 | 15958 | 0 | 0.00% | 0.00% | 2 | 0 | 17673 | 3174 | 14009 | 490 | 16826 | 15081 | 15081 | 0 | 0 | 582 | 510 |
| 49 | 3.37 ms | aggregate_under_stage_targets | 1.10 ms | 1.29 ms | 970.00 us | -365.00 us | 0 ns | 57.00 us | 30.00 us | 5247 | 11 | 11 | 30573 | 0 | 0.00% | 0.00% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 111 | 2.96 ms | on_target | 1.10 ms | 1.34 ms | 525.00 us | 37.00 us | 2.00 us | 11.00 us | 475.00 us | 5562 | 5 | 5 | 19863 | 0 | 0.00% | 0.00% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |
| 93 | 2.52 ms | on_target | 1.09 ms | 1.20 ms | 224.00 us | 483.00 us | 8.00 us | 150.00 us | 776.00 us | 5188 | 4 | 4 | 10258 | 0 | 0.00% | 0.00% | 3 | 2 | 18169 | 5662 | 12065 | 442 | 17343 | 13012 | 13012 | 0 | 0 | 505 | 474 |
| 124 | 3.20 ms | aggregate_under_stage_targets | 1.08 ms | 1.34 ms | 784.00 us | -204.00 us | 20.00 us | 12.00 us | 216.00 us | 6118 | 8 | 8 | 44015 | 0 | 0.00% | 0.00% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 77 | 2.90 ms | on_target | 1.07 ms | 998.00 us | 822.00 us | 104.00 us | 25.00 us | 352.00 us | 178.00 us | 3676 | 12 | 12 | 27260 | 0 | 0.00% | 0.00% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 33 | 2.92 ms | on_target | 1.06 ms | 1.38 ms | 479.00 us | 75.00 us | 36.00 us | -31.00 us | 521.00 us | 5677 | 8 | 8 | 15495 | 0 | 0.00% | 0.00% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 140 | 2.65 ms | on_target | 1.06 ms | 1.27 ms | 320.00 us | 345.00 us | 37.00 us | 79.00 us | 680.00 us | 5605 | 4 | 4 | 11681 | 0 | 0.00% | 0.00% | 1 | 1 | 18954 | 6177 | 12229 | 548 | 18182 | 13405 | 13405 | 0 | 0 | 628 | 572 |
| 62 | 2.91 ms | on_target | 1.06 ms | 1.16 ms | 694.00 us | 91.00 us | 44.00 us | 192.00 us | 306.00 us | 4471 | 10 | 10 | 21487 | 0 | 0.00% | 0.00% | 2 | 2 | 17764 | 4928 | 12400 | 436 | 16959 | 13341 | 13341 | 0 | 0 | 505 | 457 |
| 63 | 2.66 ms | on_target | 1.05 ms | 1.17 ms | 443.00 us | 339.00 us | 48.00 us | 185.00 us | 557.00 us | 4479 | 6 | 6 | 13541 | 0 | 0.00% | 0.00% | 2 | 1 | 17805 | 5007 | 12316 | 482 | 16993 | 13368 | 13368 | 0 | 0 | 570 | 528 |
| 155 | 3.03 ms | aggregate_under_stage_targets | 1.05 ms | 1.24 ms | 737.00 us | -29.00 us | 48.00 us | 110.00 us | 263.00 us | 5415 | 10 | 10 | 27279 | 0 | 0.00% | 0.00% | 4 | 1 | 18632 | 5995 | 12067 | 570 | 17792 | 13294 | 13294 | 0 | 0 | 657 | 580 |
| 19 | 3.00 ms | on_target | 1.05 ms | 1.20 ms | 742.00 us | 4.00 us | 51.00 us | 146.00 us | 258.00 us | 4210 | 9 | 9 | 26825 | 0 | 0.00% | 0.00% | 2 | 1 | 19270 | 4697 | 14125 | 448 | 18451 | 15118 | 15118 | 0 | 0 | 545 | 487 |
| 127 | 2.46 ms | on_target | 1.04 ms | 1.09 ms | 330.00 us | 541.00 us | 59.00 us | 263.00 us | 670.00 us | 4076 | 5 | 5 | 13080 | 0 | 0.00% | 0.00% | 2 | 1 | 16233 | 4591 | 11156 | 486 | 15398 | 12215 | 12215 | 0 | 0 | 573 | 515 |
| 184 | 2.52 ms | on_target | 1.04 ms | 1.11 ms | 369.00 us | 477.00 us | 61.00 us | 236.00 us | 631.00 us | 4119 | 5 | 5 | 14137 | 0 | 0.00% | 0.00% | 2 | 1 | 16974 | 4631 | 11844 | 499 | 16148 | 12923 | 12923 | 0 | 0 | 580 | 512 |
| 112 | 2.86 ms | on_target | 1.04 ms | 1.28 ms | 549.00 us | 137.00 us | 64.00 us | 72.00 us | 451.00 us | 5611 | 5 | 5 | 22176 | 0 | 0.00% | 0.00% | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 47 | 2.90 ms | on_target | 1.03 ms | 1.26 ms | 606.00 us | 96.00 us | 67.00 us | 87.00 us | 394.00 us | 4780 | 8 | 8 | 20622 | 0 | 0.00% | 0.00% | 2 | 1 | 19770 | 5274 | 14038 | 458 | 18978 | 15042 | 15042 | 0 | 0 | 546 | 494 |
| 157 | 2.94 ms | on_target | 1.03 ms | 1.11 ms | 798.00 us | 57.00 us | 67.00 us | 239.00 us | 202.00 us | 4482 | 12 | 12 | 34474 | 0 | 0.00% | 0.00% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.69 ms | mixed | 972.00 us | 1.67 ms | 1.05 ms | -686.00 us | 128.00 us | -315.00 us | -48.00 us | 7905 | 13 | 13 | 30351 | 0 | 0.00% | 0.00% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.83 ms | on_target | 972.00 us | 1.49 ms | 362.00 us | 175.00 us | 128.00 us | -140.00 us | 638.00 us | 7041 | 6 | 6 | 11430 | 0 | 0.00% | 0.00% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.12 ms | ccl_bound | 973.00 us | 1.46 ms | 683.00 us | -116.00 us | 127.00 us | -109.00 us | 317.00 us | 6691 | 11 | 11 | 20305 | 0 | 0.00% | 0.00% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 2.98 ms | on_target | 975.00 us | 1.46 ms | 551.00 us | 16.00 us | 125.00 us | -107.00 us | 449.00 us | 6489 | 9 | 9 | 17349 | 0 | 0.00% | 0.00% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.81 ms | on_target | 966.00 us | 1.42 ms | 421.00 us | 190.00 us | 134.00 us | -72.00 us | 579.00 us | 6541 | 6 | 6 | 12074 | 0 | 0.00% | 0.00% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.87 ms | on_target | 992.00 us | 1.42 ms | 458.00 us | 128.00 us | 108.00 us | -71.00 us | 542.00 us | 6480 | 7 | 7 | 13027 | 0 | 0.00% | 0.00% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.01 ms | ccl_bound | 970.00 us | 1.42 ms | 621.00 us | -7.00 us | 130.00 us | -66.00 us | 379.00 us | 6244 | 8 | 8 | 17452 | 0 | 0.00% | 0.00% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 35 | 2.95 ms | on_target | 991.00 us | 1.40 ms | 551.00 us | 53.00 us | 109.00 us | -54.00 us | 449.00 us | 5691 | 10 | 10 | 16879 | 0 | 0.00% | 0.00% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 34 | 3.15 ms | ccl_bound | 1.01 ms | 1.39 ms | 759.00 us | -154.00 us | 93.00 us | -38.00 us | 241.00 us | 5598 | 8 | 8 | 22403 | 0 | 0.00% | 0.00% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 36 | 3.03 ms | ccl_bound | 979.00 us | 1.39 ms | 666.00 us | -33.00 us | 121.00 us | -38.00 us | 334.00 us | 5786 | 11 | 11 | 21632 | 0 | 0.00% | 0.00% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 27 | 3.27 ms | ccl_bound | 970.00 us | 1.38 ms | 915.00 us | -269.00 us | 130.00 us | -33.00 us | 85.00 us | 5958 | 14 | 14 | 28606 | 0 | 0.00% | 0.00% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 33 | 2.92 ms | on_target | 1.06 ms | 1.38 ms | 479.00 us | 75.00 us | 36.00 us | -31.00 us | 521.00 us | 5677 | 8 | 8 | 15495 | 0 | 0.00% | 0.00% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 32 | 2.65 ms | on_target | 978.00 us | 1.38 ms | 285.00 us | 355.00 us | 122.00 us | -30.00 us | 715.00 us | 6072 | 3 | 3 | 8390 | 0 | 0.00% | 0.00% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 40 | 2.86 ms | on_target | 976.00 us | 1.37 ms | 514.00 us | 136.00 us | 124.00 us | -23.00 us | 486.00 us | 6196 | 8 | 8 | 16728 | 0 | 0.00% | 0.00% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 169 | 3.20 ms | aggregate_under_stage_targets | 1.02 ms | 1.35 ms | 834.00 us | -202.00 us | 83.00 us | 0 ns | 166.00 us | 6277 | 12 | 12 | 29067 | 0 | 0.00% | 0.00% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 171 | 3.11 ms | aggregate_under_stage_targets | 1.00 ms | 1.34 ms | 759.00 us | -107.00 us | 95.00 us | 9.00 us | 241.00 us | 5761 | 9 | 9 | 23900 | 0 | 0.00% | 0.00% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 111 | 2.96 ms | on_target | 1.10 ms | 1.34 ms | 525.00 us | 37.00 us | 2.00 us | 11.00 us | 475.00 us | 5562 | 5 | 5 | 19863 | 0 | 0.00% | 0.00% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |
| 124 | 3.20 ms | aggregate_under_stage_targets | 1.08 ms | 1.34 ms | 784.00 us | -204.00 us | 20.00 us | 12.00 us | 216.00 us | 6118 | 8 | 8 | 44015 | 0 | 0.00% | 0.00% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 123 | 2.82 ms | on_target | 985.00 us | 1.33 ms | 511.00 us | 176.00 us | 115.00 us | 24.00 us | 489.00 us | 6036 | 8 | 8 | 19225 | 0 | 0.00% | 0.00% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 120 | 2.81 ms | on_target | 970.00 us | 1.32 ms | 517.00 us | 188.00 us | 130.00 us | 26.00 us | 483.00 us | 5726 | 8 | 8 | 18190 | 0 | 0.00% | 0.00% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.51 ms | roi_bound | 984.00 us | 1.08 ms | 1.44 ms | -514.00 us | 116.00 us | 265.00 us | -444.00 us | 2748 | 13 | 13 | 51782 | 0 | 0.00% | 0.00% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 20 | 3.39 ms | roi_bound | 1.01 ms | 1.22 ms | 1.15 ms | -386.00 us | 85.00 us | 132.00 us | -152.00 us | 4377 | 13 | 13 | 34001 | 0 | 0.00% | 0.00% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 199 | 3.04 ms | roi_bound | 957.00 us | 1.03 ms | 1.06 ms | -45.00 us | 143.00 us | 319.00 us | -57.00 us | 3426 | 12 | 12 | 38466 | 0 | 0.00% | 0.00% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 161 | 3.18 ms | roi_bound | 972.00 us | 1.15 ms | 1.06 ms | -177.00 us | 128.00 us | 202.00 us | -56.00 us | 4787 | 10 | 10 | 39430 | 0 | 0.00% | 0.00% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 3.69 ms | mixed | 972.00 us | 1.67 ms | 1.05 ms | -686.00 us | 128.00 us | -315.00 us | -48.00 us | 7905 | 13 | 13 | 30351 | 0 | 0.00% | 0.00% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 13 | 3.00 ms | on_target | 964.00 us | 1.04 ms | 994.00 us | 4.00 us | 136.00 us | 313.00 us | 6.00 us | 2970 | 9 | 9 | 35425 | 0 | 0.00% | 0.00% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 49 | 3.37 ms | aggregate_under_stage_targets | 1.10 ms | 1.29 ms | 970.00 us | -365.00 us | 0 ns | 57.00 us | 30.00 us | 5247 | 11 | 11 | 30573 | 0 | 0.00% | 0.00% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 121 | 3.21 ms | aggregate_under_stage_targets | 969.00 us | 1.31 ms | 933.00 us | -213.00 us | 131.00 us | 40.00 us | 67.00 us | 5549 | 12 | 8 | 57681 | 0 | 0.00% | 0.00% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 27 | 3.27 ms | ccl_bound | 970.00 us | 1.38 ms | 915.00 us | -269.00 us | 130.00 us | -33.00 us | 85.00 us | 5958 | 14 | 14 | 28606 | 0 | 0.00% | 0.00% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 117 | 3.07 ms | aggregate_under_stage_targets | 967.00 us | 1.20 ms | 908.00 us | -71.00 us | 133.00 us | 154.00 us | 92.00 us | 4876 | 9 | 8 | 45267 | 0 | 0.00% | 0.00% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 3.05 ms | aggregate_under_stage_targets | 991.00 us | 1.16 ms | 900.00 us | -48.00 us | 109.00 us | 194.00 us | 100.00 us | 4995 | 9 | 8 | 35434 | 0 | 0.00% | 0.00% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 150 | 2.81 ms | on_target | 973.00 us | 994.00 us | 844.00 us | 188.00 us | 127.00 us | 356.00 us | 156.00 us | 3281 | 12 | 12 | 29676 | 0 | 0.00% | 0.00% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 169 | 3.20 ms | aggregate_under_stage_targets | 1.02 ms | 1.35 ms | 834.00 us | -202.00 us | 83.00 us | 0 ns | 166.00 us | 6277 | 12 | 12 | 29067 | 0 | 0.00% | 0.00% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 153 | 3.00 ms | on_target | 964.00 us | 1.20 ms | 827.00 us | 5.00 us | 136.00 us | 147.00 us | 173.00 us | 5102 | 11 | 11 | 28666 | 0 | 0.00% | 0.00% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 163 | 2.88 ms | on_target | 965.00 us | 1.08 ms | 827.00 us | 121.00 us | 135.00 us | 265.00 us | 173.00 us | 4382 | 10 | 10 | 28709 | 0 | 0.00% | 0.00% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 77 | 2.90 ms | on_target | 1.07 ms | 998.00 us | 822.00 us | 104.00 us | 25.00 us | 352.00 us | 178.00 us | 3676 | 12 | 12 | 27260 | 0 | 0.00% | 0.00% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 116 | 3.00 ms | on_target | 972.00 us | 1.22 ms | 811.00 us | 0 ns | 128.00 us | 133.00 us | 189.00 us | 5045 | 6 | 6 | 40701 | 0 | 0.00% | 0.00% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 157 | 2.94 ms | on_target | 1.03 ms | 1.11 ms | 798.00 us | 57.00 us | 67.00 us | 239.00 us | 202.00 us | 4482 | 12 | 12 | 34474 | 0 | 0.00% | 0.00% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 70 | 2.87 ms | on_target | 965.00 us | 1.12 ms | 787.00 us | 127.00 us | 135.00 us | 230.00 us | 213.00 us | 4667 | 10 | 10 | 25338 | 0 | 0.00% | 0.00% | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 124 | 3.20 ms | aggregate_under_stage_targets | 1.08 ms | 1.34 ms | 784.00 us | -204.00 us | 20.00 us | 12.00 us | 216.00 us | 6118 | 8 | 8 | 44015 | 0 | 0.00% | 0.00% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.21 ms | aggregate_under_stage_targets | 969.00 us | 1.31 ms | 933.00 us | -213.00 us | 131.00 us | 40.00 us | 67.00 us | 5549 | 12 | 8 | 57681 | 0 | 0.00% | 0.00% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.51 ms | roi_bound | 984.00 us | 1.08 ms | 1.44 ms | -514.00 us | 116.00 us | 265.00 us | -444.00 us | 2748 | 13 | 13 | 51782 | 0 | 0.00% | 0.00% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.07 ms | aggregate_under_stage_targets | 967.00 us | 1.20 ms | 908.00 us | -71.00 us | 133.00 us | 154.00 us | 92.00 us | 4876 | 9 | 8 | 45267 | 0 | 0.00% | 0.00% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.20 ms | aggregate_under_stage_targets | 1.08 ms | 1.34 ms | 784.00 us | -204.00 us | 20.00 us | 12.00 us | 216.00 us | 6118 | 8 | 8 | 44015 | 0 | 0.00% | 0.00% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.80 ms | on_target | 970.00 us | 1.06 ms | 770.00 us | 200.00 us | 130.00 us | 291.00 us | 230.00 us | 3807 | 9 | 9 | 43921 | 0 | 0.00% | 0.00% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.83 ms | on_target | 986.00 us | 1.14 ms | 696.00 us | 175.00 us | 114.00 us | 208.00 us | 304.00 us | 4549 | 7 | 7 | 42000 | 0 | 0.00% | 0.00% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.00 ms | on_target | 972.00 us | 1.22 ms | 811.00 us | 0 ns | 128.00 us | 133.00 us | 189.00 us | 5045 | 6 | 6 | 40701 | 0 | 0.00% | 0.00% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.18 ms | roi_bound | 972.00 us | 1.15 ms | 1.06 ms | -177.00 us | 128.00 us | 202.00 us | -56.00 us | 4787 | 10 | 10 | 39430 | 0 | 0.00% | 0.00% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.64 ms | on_target | 968.00 us | 1.01 ms | 658.00 us | 364.00 us | 132.00 us | 341.00 us | 342.00 us | 3487 | 7 | 6 | 38832 | 0 | 0.00% | 0.00% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.04 ms | roi_bound | 957.00 us | 1.03 ms | 1.06 ms | -45.00 us | 143.00 us | 319.00 us | -57.00 us | 3426 | 12 | 12 | 38466 | 0 | 0.00% | 0.00% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.05 ms | aggregate_under_stage_targets | 991.00 us | 1.16 ms | 900.00 us | -48.00 us | 109.00 us | 194.00 us | 100.00 us | 4995 | 9 | 8 | 35434 | 0 | 0.00% | 0.00% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.00 ms | on_target | 964.00 us | 1.04 ms | 994.00 us | 4.00 us | 136.00 us | 313.00 us | 6.00 us | 2970 | 9 | 9 | 35425 | 0 | 0.00% | 0.00% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 2.94 ms | on_target | 1.03 ms | 1.11 ms | 798.00 us | 57.00 us | 67.00 us | 239.00 us | 202.00 us | 4482 | 12 | 12 | 34474 | 0 | 0.00% | 0.00% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.39 ms | roi_bound | 1.01 ms | 1.22 ms | 1.15 ms | -386.00 us | 85.00 us | 132.00 us | -152.00 us | 4377 | 13 | 13 | 34001 | 0 | 0.00% | 0.00% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.37 ms | aggregate_under_stage_targets | 1.10 ms | 1.29 ms | 970.00 us | -365.00 us | 0 ns | 57.00 us | 30.00 us | 5247 | 11 | 11 | 30573 | 0 | 0.00% | 0.00% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.69 ms | mixed | 972.00 us | 1.67 ms | 1.05 ms | -686.00 us | 128.00 us | -315.00 us | -48.00 us | 7905 | 13 | 13 | 30351 | 0 | 0.00% | 0.00% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.81 ms | on_target | 984.00 us | 1.05 ms | 771.00 us | 192.00 us | 116.00 us | 299.00 us | 229.00 us | 2854 | 10 | 10 | 30125 | 0 | 0.00% | 0.00% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.81 ms | on_target | 973.00 us | 994.00 us | 844.00 us | 188.00 us | 127.00 us | 356.00 us | 156.00 us | 3281 | 12 | 12 | 29676 | 0 | 0.00% | 0.00% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.61 ms | on_target | 960.00 us | 1.03 ms | 616.00 us | 388.00 us | 140.00 us | 315.00 us | 384.00 us | 3424 | 9 | 9 | 29119 | 0 | 0.00% | 0.00% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.20 ms | aggregate_under_stage_targets | 1.02 ms | 1.35 ms | 834.00 us | -202.00 us | 83.00 us | 0 ns | 166.00 us | 6277 | 12 | 12 | 29067 | 0 | 0.00% | 0.00% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.69 ms | mixed | 972.00 us | 1.67 ms | 1.05 ms | -686.00 us | 128.00 us | -315.00 us | -48.00 us | 7905 | 13 | 13 | 30351 | 0 | 0.00% | 0.00% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.83 ms | on_target | 972.00 us | 1.49 ms | 362.00 us | 175.00 us | 128.00 us | -140.00 us | 638.00 us | 7041 | 6 | 6 | 11430 | 0 | 0.00% | 0.00% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.12 ms | ccl_bound | 973.00 us | 1.46 ms | 683.00 us | -116.00 us | 127.00 us | -109.00 us | 317.00 us | 6691 | 11 | 11 | 20305 | 0 | 0.00% | 0.00% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.81 ms | on_target | 966.00 us | 1.42 ms | 421.00 us | 190.00 us | 134.00 us | -72.00 us | 579.00 us | 6541 | 6 | 6 | 12074 | 0 | 0.00% | 0.00% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 2.98 ms | on_target | 975.00 us | 1.46 ms | 551.00 us | 16.00 us | 125.00 us | -107.00 us | 449.00 us | 6489 | 9 | 9 | 17349 | 0 | 0.00% | 0.00% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.87 ms | on_target | 992.00 us | 1.42 ms | 458.00 us | 128.00 us | 108.00 us | -71.00 us | 542.00 us | 6480 | 7 | 7 | 13027 | 0 | 0.00% | 0.00% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.20 ms | aggregate_under_stage_targets | 1.02 ms | 1.35 ms | 834.00 us | -202.00 us | 83.00 us | 0 ns | 166.00 us | 6277 | 12 | 12 | 29067 | 0 | 0.00% | 0.00% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.01 ms | ccl_bound | 970.00 us | 1.42 ms | 621.00 us | -7.00 us | 130.00 us | -66.00 us | 379.00 us | 6244 | 8 | 8 | 17452 | 0 | 0.00% | 0.00% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.86 ms | on_target | 976.00 us | 1.37 ms | 514.00 us | 136.00 us | 124.00 us | -23.00 us | 486.00 us | 6196 | 8 | 8 | 16728 | 0 | 0.00% | 0.00% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.20 ms | aggregate_under_stage_targets | 1.08 ms | 1.34 ms | 784.00 us | -204.00 us | 20.00 us | 12.00 us | 216.00 us | 6118 | 8 | 8 | 44015 | 0 | 0.00% | 0.00% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 2.99 ms | on_target | 963.00 us | 1.32 ms | 706.00 us | 14.00 us | 137.00 us | 33.00 us | 294.00 us | 6113 | 10 | 10 | 25278 | 0 | 0.00% | 0.00% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.65 ms | on_target | 978.00 us | 1.38 ms | 285.00 us | 355.00 us | 122.00 us | -30.00 us | 715.00 us | 6072 | 3 | 3 | 8390 | 0 | 0.00% | 0.00% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.82 ms | on_target | 985.00 us | 1.33 ms | 511.00 us | 176.00 us | 115.00 us | 24.00 us | 489.00 us | 6036 | 8 | 8 | 19225 | 0 | 0.00% | 0.00% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.85 ms | on_target | 997.00 us | 1.31 ms | 540.00 us | 154.00 us | 103.00 us | 41.00 us | 460.00 us | 6023 | 7 | 7 | 18873 | 0 | 0.00% | 0.00% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.27 ms | ccl_bound | 970.00 us | 1.38 ms | 915.00 us | -269.00 us | 130.00 us | -33.00 us | 85.00 us | 5958 | 14 | 14 | 28606 | 0 | 0.00% | 0.00% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.03 ms | ccl_bound | 979.00 us | 1.39 ms | 666.00 us | -33.00 us | 121.00 us | -38.00 us | 334.00 us | 5786 | 11 | 11 | 21632 | 0 | 0.00% | 0.00% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.11 ms | aggregate_under_stage_targets | 1.00 ms | 1.34 ms | 759.00 us | -107.00 us | 95.00 us | 9.00 us | 241.00 us | 5761 | 9 | 9 | 23900 | 0 | 0.00% | 0.00% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.81 ms | on_target | 970.00 us | 1.32 ms | 517.00 us | 188.00 us | 130.00 us | 26.00 us | 483.00 us | 5726 | 8 | 8 | 18190 | 0 | 0.00% | 0.00% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 2.95 ms | on_target | 991.00 us | 1.40 ms | 551.00 us | 53.00 us | 109.00 us | -54.00 us | 449.00 us | 5691 | 10 | 10 | 16879 | 0 | 0.00% | 0.00% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.92 ms | on_target | 1.06 ms | 1.38 ms | 479.00 us | 75.00 us | 36.00 us | -31.00 us | 521.00 us | 5677 | 8 | 8 | 15495 | 0 | 0.00% | 0.00% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.69 ms | mixed | 972.00 us | 1.67 ms | 1.05 ms | -686.00 us | 128.00 us | -315.00 us | -48.00 us | 7905 | 13 | 13 | 30351 | 0 | 0.00% | 0.00% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.83 ms | on_target | 972.00 us | 1.49 ms | 362.00 us | 175.00 us | 128.00 us | -140.00 us | 638.00 us | 7041 | 6 | 6 | 11430 | 0 | 0.00% | 0.00% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.12 ms | ccl_bound | 973.00 us | 1.46 ms | 683.00 us | -116.00 us | 127.00 us | -109.00 us | 317.00 us | 6691 | 11 | 11 | 20305 | 0 | 0.00% | 0.00% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 2.98 ms | on_target | 975.00 us | 1.46 ms | 551.00 us | 16.00 us | 125.00 us | -107.00 us | 449.00 us | 6489 | 9 | 9 | 17349 | 0 | 0.00% | 0.00% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.81 ms | on_target | 966.00 us | 1.42 ms | 421.00 us | 190.00 us | 134.00 us | -72.00 us | 579.00 us | 6541 | 6 | 6 | 12074 | 0 | 0.00% | 0.00% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.87 ms | on_target | 992.00 us | 1.42 ms | 458.00 us | 128.00 us | 108.00 us | -71.00 us | 542.00 us | 6480 | 7 | 7 | 13027 | 0 | 0.00% | 0.00% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.01 ms | ccl_bound | 970.00 us | 1.42 ms | 621.00 us | -7.00 us | 130.00 us | -66.00 us | 379.00 us | 6244 | 8 | 8 | 17452 | 0 | 0.00% | 0.00% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.27 ms | ccl_bound | 970.00 us | 1.38 ms | 915.00 us | -269.00 us | 130.00 us | -33.00 us | 85.00 us | 5958 | 14 | 14 | 28606 | 0 | 0.00% | 0.00% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 2.95 ms | on_target | 991.00 us | 1.40 ms | 551.00 us | 53.00 us | 109.00 us | -54.00 us | 449.00 us | 5691 | 10 | 10 | 16879 | 0 | 0.00% | 0.00% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.65 ms | on_target | 978.00 us | 1.38 ms | 285.00 us | 355.00 us | 122.00 us | -30.00 us | 715.00 us | 6072 | 3 | 3 | 8390 | 0 | 0.00% | 0.00% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.03 ms | ccl_bound | 979.00 us | 1.39 ms | 666.00 us | -33.00 us | 121.00 us | -38.00 us | 334.00 us | 5786 | 11 | 11 | 21632 | 0 | 0.00% | 0.00% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.15 ms | ccl_bound | 1.01 ms | 1.39 ms | 759.00 us | -154.00 us | 93.00 us | -38.00 us | 241.00 us | 5598 | 8 | 8 | 22403 | 0 | 0.00% | 0.00% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.92 ms | on_target | 1.06 ms | 1.38 ms | 479.00 us | 75.00 us | 36.00 us | -31.00 us | 521.00 us | 5677 | 8 | 8 | 15495 | 0 | 0.00% | 0.00% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.86 ms | on_target | 976.00 us | 1.37 ms | 514.00 us | 136.00 us | 124.00 us | -23.00 us | 486.00 us | 6196 | 8 | 8 | 16728 | 0 | 0.00% | 0.00% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.20 ms | aggregate_under_stage_targets | 1.08 ms | 1.34 ms | 784.00 us | -204.00 us | 20.00 us | 12.00 us | 216.00 us | 6118 | 8 | 8 | 44015 | 0 | 0.00% | 0.00% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.20 ms | aggregate_under_stage_targets | 1.02 ms | 1.35 ms | 834.00 us | -202.00 us | 83.00 us | 0 ns | 166.00 us | 6277 | 12 | 12 | 29067 | 0 | 0.00% | 0.00% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.82 ms | on_target | 985.00 us | 1.33 ms | 511.00 us | 176.00 us | 115.00 us | 24.00 us | 489.00 us | 6036 | 8 | 8 | 19225 | 0 | 0.00% | 0.00% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.73 ms | on_target | 984.00 us | 1.30 ms | 445.00 us | 266.00 us | 116.00 us | 46.00 us | 555.00 us | 5312 | 7 | 7 | 13156 | 0 | 0.00% | 0.00% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.81 ms | on_target | 970.00 us | 1.32 ms | 517.00 us | 188.00 us | 130.00 us | 26.00 us | 483.00 us | 5726 | 8 | 8 | 18190 | 0 | 0.00% | 0.00% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.96 ms | on_target | 1.10 ms | 1.34 ms | 525.00 us | 37.00 us | 2.00 us | 11.00 us | 475.00 us | 5562 | 5 | 5 | 19863 | 0 | 0.00% | 0.00% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

