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
| estimated_total | 2.80 ms | 2.76 ms | 3.37 ms | 4.03 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 993.06 us | 1.08 ms | 1.68 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.15 ms | 1.13 ms | 1.40 ms | 1.69 ms |
| run_length_ccl_scan | 1.12 ms | 1.10 ms | 1.36 ms | 1.65 ms |
| run_length_ccl_finalize | 28.14 us | 26.93 us | 37.55 us | 125.56 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 28.14 us | 26.93 us | 37.55 us | 125.56 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 636.78 us | 603.98 us | 1.08 ms | 1.92 ms |
| roi_decode | 10.43 us | 9.63 us | 19.26 us | 32.13 us |
| roi_prefilter_candidate_decode_total | 647.62 us | 618.91 us | 1.09 ms | 1.93 ms |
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
| > 3.00 ms | 39 |
| > 3.50 ms | 4 |
| > 4.00 ms | 1 |
| real max | 4.03 ms |
| diagnostic max without single slowest frame | 3.85 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 4 |
| ccl_bound | 7 |
| roi_bound | 10 |
| mixed | 3 |
| aggregate_under_stage_targets | 15 |
| total | 39 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 4 |
| ccl | 7 |
| roi | 10 |
| mask+ccl | 1 |
| mask+roi | 0 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 15 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 39 |
| avg_zero_quad_area_share | 76.18% |
| avg_zero_quad_time_share | 70.03% |
| frames_zero_quad_area_ge_75pct | 24 |
| frames_zero_quad_time_ge_75pct | 22 |
| avg_zero_quad_rois | 7.51 |

- ROI tail class thresholds: `high_zero_quad` means zero-quad ROI time >= 75.00%; `large_area` means merged ROI area >= 40000 px.

| ROI Tail Class | Over-3ms Frames |
| --- | ---: |
| high_zero_quad | 19 |
| large_area | 2 |
| mixed_high_zero_quad_large_area | 3 |
| mixed_or_moderate | 15 |

| ROI Tail Class | mask_bound | ccl_bound | roi_bound | mixed | aggregate_under_stage_targets |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 2 | 6 | 3 | 2 | 6 |
| large_area | 0 | 0 | 1 | 0 | 1 |
| mixed_high_zero_quad_large_area | 0 | 0 | 2 | 0 | 1 |
| mixed_or_moderate | 2 | 1 | 4 | 1 | 7 |

| ROI Tail Class | Frames | Avg Total | Avg Mask | Avg CCL | Avg ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 19 | 3.22 ms | 1.05 ms | 1.30 ms | 862.00 us |
| large_area | 2 | 3.35 ms | 996.00 us | 1.32 ms | 1.04 ms |
| mixed_high_zero_quad_large_area | 3 | 3.42 ms | 1.01 ms | 1.18 ms | 1.23 ms |
| mixed_or_moderate | 15 | 3.28 ms | 1.08 ms | 1.22 ms | 977.00 us |

| ROI Tail Class | Diagnostic Implementation Implication |
| --- | --- |
| high_zero_quad | Prioritize no-candidate ROI scan/setup reduction; preserve all ROIs and contour outputs. |
| large_area | Prioritize broad ROI row-scan cost and area-proportional work; do not cap or shrink valid ROI coverage. |
| mixed_high_zero_quad_large_area | Prioritize reusable ROI scratch/setup plus row-scan reduction before run-list input experiments. |
| mixed_or_moderate | Treat as distributed pressure; look for common overhead and mask/CCL/ROI shaving rather than class-specific shortcuts. |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 4 | 7.75 | 17999.50 | 21944 | 0 | 6.00 | 78.97% | 73.24% | 87.02% | 23 | 2 |
| ccl_bound | 7 | 9.57 | 19505.57 | 22403 | 34 | 8.14 | 88.65% | 79.64% | 89.03% | 30 | 6 |
| roi_bound | 10 | 10.10 | 39147.20 | 57681 | 121 | 7.60 | 70.65% | 62.66% | 85.84% | 3 | 5 |
| mixed | 3 | 12.67 | 29207.67 | 30351 | 38 | 10.33 | 83.40% | 78.47% | 84.64% | 38 | 2 |
| aggregate_under_stage_targets | 15 | 9.73 | 28777.07 | 44015 | 124 | 7.00 | 71.85% | 67.92% | 84.78% | 116 | 7 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound max_area | mixed_or_moderate | 0 | 3.27 ms | 1.27 ms | 1.20 ms | 799.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 73.21% | 3389 |
| mask_bound max_zero_quad_time | high_zero_quad | 23 | 3.37 ms | 1.68 ms | 1.13 ms | 555.00 us | 17400 | 23.32% | 73.71% | 2.95% | 8 | 14866 | 8 | 14866 | 4186 | 8 | 100.00% | 87.02% | 3466 |
| ccl_bound max_area | mixed_or_moderate | 34 | 3.16 ms | 981.00 us | 1.36 ms | 818.00 us | 21715 | 28.39% | 69.18% | 2.42% | 8 | 22403 | 8 | 22403 | 4980 | 6 | 73.21% | 64.79% | 5598 |
| ccl_bound max_zero_quad_time | high_zero_quad | 30 | 3.14 ms | 1.03 ms | 1.40 ms | 702.00 us | 22296 | 30.74% | 66.91% | 2.34% | 8 | 17452 | 8 | 17452 | 3420 | 8 | 100.00% | 89.03% | 6244 |
| roi_bound max_area | large_area | 121 | 3.42 ms | 997.00 us | 1.29 ms | 1.12 ms | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 6 | 88.21% | 73.42% | 5549 |
| roi_bound max_zero_quad_time | mixed_high_zero_quad_large_area | 3 | 3.74 ms | 1.03 ms | 1.08 ms | 1.62 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.84% | 2748 |
| mixed max_area | high_zero_quad | 38 | 3.85 ms | 1.01 ms | 1.66 ms | 1.19 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.64% | 7905 |
| aggregate_under_stage_targets max_area | large_area | 124 | 3.29 ms | 995.00 us | 1.34 ms | 955.00 us | 20882 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 2 | 11.90% | 18.95% | 6118 |
| aggregate_under_stage_targets max_zero_quad_time | mixed_high_zero_quad_large_area | 116 | 3.21 ms | 1.01 ms | 1.23 ms | 973.00 us | 18987 | 29.55% | 67.74% | 2.70% | 6 | 40701 | 6 | 40701 | 28270 | 6 | 100.00% | 84.78% | 5045 |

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
| total | 5 | 4.03 ms | 1.02 ms | 1.09 ms | 1.92 ms | 18001 | 18.98% | 78.23% | 2.77% | 9 | 23413 | 9 | 23413 | 7396 | 7 | 64.18% | 26.56% | 2901 |
| ccl | 56 | 3.46 ms | 982.00 us | 1.69 ms | 793.00 us | 19243 | 29.58% | 67.85% | 2.55% | 10 | 20519 | 10 | 20519 | 2904 | 9 | 92.03% | 82.09% | 5157 |
| roi | 5 | 4.03 ms | 1.02 ms | 1.09 ms | 1.92 ms | 18001 | 18.98% | 78.23% | 2.77% | 9 | 23413 | 9 | 23413 | 7396 | 7 | 64.18% | 26.56% | 2901 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5 | 4.03 ms | 1.09 ms | 1.92 ms | 18001 | 3418 | 14083 | 500 | 18.98% | 78.23% | 2.77% | 9 | 23413 | 9 | 23413 | 7396 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 56 | 3.46 ms | 1.69 ms | 793.00 us | 19243 | 5694 | 13058 | 491 | 29.58% | 67.85% | 2.55% | 10 | 20519 | 10 | 20519 | 2904 | 1 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5 | 4.03 ms | 1.09 ms | 1.92 ms | 18001 | 3418 | 14083 | 500 | 18.98% | 78.23% | 2.77% | 9 | 23413 | 9 | 23413 | 7396 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5 | 4.03 ms | 1.02 ms | 1.09 ms | 1.92 ms | 9 | 23413 | 9 | 23413 | 2601 | 7396 | 7 | 64.18% | 26.56% | 2 | 2901 | 18001 | 18.98% | 78.23% | 2.77% |
| 3 | 3.74 ms | 1.03 ms | 1.08 ms | 1.62 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.84% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 20 | 3.48 ms | 994.00 us | 1.21 ms | 1.27 ms | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 76.20% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 161 | 3.37 ms | 1.01 ms | 1.14 ms | 1.21 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 41.91% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.23 ms | 1.00 ms | 1.03 ms | 1.20 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 76.69% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.16 ms | 993.00 us | 1.04 ms | 1.12 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 66.22% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 5
- roi_time: 1.92 ms
- merged_rois: 9
- merged_roi_area: 23413
- largest_roi_area: 7396

| Rank | ROI Area | Share |
| ---: | ---: | ---: |
| 1 | 7396 | 31.58% |
| 2 | 2960 | 12.64% |
| 3 | 2750 | 11.74% |
| 4 | 2300 | 9.82% |
| 5 | 2124 | 9.07% |
| 6 | 1932 | 8.25% |
| 7 | 1785 | 7.62% |
| 8 | 1176 | 5.02% |


## Worst ROI Frame Timing Breakdown

- frame: 5
- roi_time: 1.92 ms
- merged_rois: 9
- merged_roi_area: 23413

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 150.00 us | 7396 | 2124 | 28.71% | 475 | 1965 | 1 | 85 | 1 | 7.81% | 31.58% |
| 2 | 92.00 us | 2960 | 636 | 21.48% | 172 | 642 | 2 | 78 | 0 | 4.79% | 12.64% |
| 3 | 91.00 us | 2750 | 636 | 23.12% | 164 | 650 | 0 | 50 | 0 | 4.73% | 11.74% |
| 4 | 89.00 us | 1785 | 472 | 26.44% | 101 | 438 | 2 | 33 | 0 | 4.63% | 7.62% |
| 5 | 86.00 us | 2300 | 560 | 24.34% | 144 | 622 | 0 | 50 | 0 | 4.47% | 9.82% |
| 6 | 64.00 us | 2124 | 490 | 23.06% | 91 | 431 | 2 | 34 | 0 | 3.33% | 9.07% |
| 7 | 44.00 us | 1176 | 401 | 34.09% | 104 | 386 | 2 | 40 | 0 | 2.29% | 5.02% |
| 8 | 44.00 us | 1932 | 472 | 24.43% | 125 | 491 | 2 | 44 | 0 | 2.29% | 8.25% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 72.69 ms | 81.66% | 367 | 16.32 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 89.00 ms | 65.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.25 ms | 63.11% | 72 | 5.99 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 16.24 ms | 121.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.34 ms | 71.10% | 2 | 950.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.29 ms | 411.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 489.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 431.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 1.07% |
| 3 | 416.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.48% | 1.56% |
| 4 | 394.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.02% |
| 5 | 373.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.43% | 2.46% |
| 6 | 351.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.41% | 2.87% |
| 7 | 344.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 3.28% |
| 8 | 342.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.68% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.74 ms | 1.62 ms | 1.39 ms | 85.84% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 3.85 ms | 1.19 ms | 1.00 ms | 84.64% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 20 | 3.48 ms | 1.27 ms | 967.00 us | 76.20% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 4 | 199 | 3.23 ms | 1.20 ms | 918.00 us | 76.69% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 5 | 49 | 3.37 ms | 1.08 ms | 905.00 us | 83.87% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 6 | 27 | 3.46 ms | 1.03 ms | 849.00 us | 82.42% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 117 | 3.31 ms | 1.09 ms | 841.00 us | 76.80% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 8 | 7 | 3.19 ms | 996.00 us | 833.00 us | 83.63% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |
| 9 | 121 | 3.42 ms | 1.12 ms | 826.00 us | 73.42% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 10 | 116 | 3.21 ms | 973.00 us | 825.00 us | 84.78% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 163 | 3.02 ms | 936.00 us | 770.00 us | 82.26% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 9 | 3.00 ms | 881.00 us | 758.00 us | 86.03% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.39 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 1.00 ms | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 20 | 967.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 4 | 199 | 918.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 5 | 49 | 905.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 6 | 27 | 849.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 117 | 841.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 8 | 7 | 833.00 us | 10 | 30125 | 9 | 1 | 0 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.68 ms | 215.00 us | 84.00 us | 508.00 us |
| 4-7 | 125 | 672 | 1751330 | 54.25 ms | 434.00 us | 80.00 us | 841.00 us |
| 8-11 | 29 | 259 | 639834 | 20.49 ms | 706.00 us | 79.00 us | 1.39 ms |
| 12+ | 1 | 12 | 26041 | 849.00 us | 849.00 us | 70.00 us | 849.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 40.14 us | 36.00 us | 70.00 us | 244.00 us | 42.47 ms |
| background_clear | 1 ns | 0 ns | 0 ns | 1.00 us | 2.00 us |
| background_scan | 39.80 us | 36.00 us | 70.00 us | 243.00 us | 42.11 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 33.67 us | 31.00 us | 55.00 us | 230.00 us | 35.62 ms |
| quad_filter | 3.00 us | 3.00 us | 6.00 us | 19.00 us | 3.17 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2861 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 169 | 3.34 ms | 340.00 us | 1.04 ms | 1.35 ms | 948.00 us | 55.00 us | 4.00 us | 52.00 us | 20835 | 12 | 29067 |
| 124 | 3.29 ms | 289.00 us | 995.00 us | 1.34 ms | 955.00 us | 105.00 us | 12.00 us | 45.00 us | 20882 | 8 | 44015 |
| 116 | 3.21 ms | 215.00 us | 1.01 ms | 1.23 ms | 973.00 us | 93.00 us | 116.00 us | 27.00 us | 18987 | 6 | 40701 |
| 168 | 3.20 ms | 204.00 us | 1.02 ms | 1.32 ms | 860.00 us | 81.00 us | 26.00 us | 140.00 us | 20310 | 10 | 25278 |
| 7 | 3.19 ms | 185.00 us | 1.08 ms | 1.11 ms | 996.00 us | 20.00 us | 242.00 us | 4.00 us | 16830 | 10 | 30125 |
| 171 | 3.11 ms | 109.00 us | 1.01 ms | 1.27 ms | 834.00 us | 94.00 us | 82.00 us | 166.00 us | 19474 | 9 | 23900 |
| 45 | 3.10 ms | 100.00 us | 975.00 us | 1.26 ms | 860.00 us | 125.00 us | 86.00 us | 140.00 us | 19890 | 11 | 24303 |
| 155 | 3.08 ms | 83.00 us | 992.00 us | 1.24 ms | 853.00 us | 108.00 us | 113.00 us | 147.00 us | 18632 | 10 | 27279 |
| 11 | 3.06 ms | 62.00 us | 998.00 us | 1.21 ms | 850.00 us | 102.00 us | 137.00 us | 150.00 us | 17709 | 9 | 25207 |
| 157 | 3.04 ms | 42.00 us | 989.00 us | 1.11 ms | 946.00 us | 111.00 us | 243.00 us | 54.00 us | 16723 | 12 | 34474 |
| 163 | 3.02 ms | 19.00 us | 983.00 us | 1.10 ms | 936.00 us | 117.00 us | 251.00 us | 64.00 us | 16354 | 10 | 28709 |
| 19 | 3.02 ms | 16.00 us | 987.00 us | 1.19 ms | 839.00 us | 113.00 us | 162.00 us | 161.00 us | 19270 | 9 | 26825 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 3 | 266.08 | 1031 |
| mask_excess_over_stage_target_us | 0 | 40.74 | 576 |
| ccl_excess_over_stage_target_us | 0 | 28.87 | 336 |
| roi_excess_over_stage_target_us | 0 | 74.03 | 920 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 10 |
| ccl | 14 |
| roi | 15 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5 | 4.03 ms | roi_bound | 1.02 ms | 1.09 ms | 1.92 ms | -1.03 ms | 78.00 us | 262.00 us | -920.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 26.56% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 38 | 3.85 ms | mixed | 1.01 ms | 1.66 ms | 1.19 ms | -855.00 us | 94.00 us | -313.00 us | -185.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.64% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 153 | 3.83 ms | mixed | 1.41 ms | 1.44 ms | 967.00 us | -826.00 us | -314.00 us | -93.00 us | 33.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.35% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 3 | 3.74 ms | roi_bound | 1.03 ms | 1.08 ms | 1.62 ms | -736.00 us | 66.00 us | 266.00 us | -618.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.84% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 20 | 3.48 ms | roi_bound | 994.00 us | 1.21 ms | 1.27 ms | -475.00 us | 106.00 us | 138.00 us | -269.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 76.20% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 56 | 3.46 ms | ccl_bound | 982.00 us | 1.69 ms | 793.00 us | -462.00 us | 118.00 us | -336.00 us | 207.00 us | 5157 | 10 | 10 | 20519 | 9 | 92.03% | 82.09% | 1 | 0 | 19243 | 5694 | 13058 | 491 | 18412 | 14135 | 14135 | 0 | 0 | 586 | 537 |
| 27 | 3.46 ms | mixed | 1.03 ms | 1.40 ms | 1.03 ms | -459.00 us | 73.00 us | -51.00 us | -30.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.42% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 3.42 ms | roi_bound | 997.00 us | 1.29 ms | 1.12 ms | -417.00 us | 103.00 us | 55.00 us | -125.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.42% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 170 | 3.41 ms | mask_bound | 1.48 ms | 1.29 ms | 628.00 us | -406.00 us | -383.00 us | 56.00 us | 372.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 54.45% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 49 | 3.37 ms | roi_bound | 1.00 ms | 1.29 ms | 1.08 ms | -373.00 us | 99.00 us | 58.00 us | -79.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.87% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 161 | 3.37 ms | roi_bound | 1.01 ms | 1.14 ms | 1.21 ms | -368.00 us | 87.00 us | 208.00 us | -212.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.91% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 23 | 3.37 ms | mask_bound | 1.68 ms | 1.13 ms | 555.00 us | -365.00 us | -576.00 us | 217.00 us | 445.00 us | 3466 | 8 | 8 | 14866 | 8 | 100.00% | 87.02% | 0 | 0 | 17400 | 4059 | 12826 | 515 | 16577 | 13980 | 13980 | 0 | 0 | 639 | 593 |
| 169 | 3.34 ms | aggregate_under_stage_targets | 1.04 ms | 1.35 ms | 948.00 us | -340.00 us | 55.00 us | 4.00 us | 52.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.54% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 117 | 3.31 ms | roi_bound | 1.00 ms | 1.21 ms | 1.09 ms | -311.00 us | 95.00 us | 140.00 us | -95.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.80% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 995.00 us | 1.34 ms | 955.00 us | -289.00 us | 105.00 us | 12.00 us | 45.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.95% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 0 | 3.27 ms | mask_bound | 1.27 ms | 1.20 ms | 799.00 us | -266.00 us | -167.00 us | 150.00 us | 201.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.21% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 199 | 3.23 ms | roi_bound | 1.00 ms | 1.03 ms | 1.20 ms | -232.00 us | 96.00 us | 320.00 us | -197.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.69% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 28 | 3.22 ms | ccl_bound | 993.00 us | 1.47 ms | 761.00 us | -221.00 us | 107.00 us | -117.00 us | 239.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.94% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 116 | 3.21 ms | aggregate_under_stage_targets | 1.01 ms | 1.23 ms | 973.00 us | -215.00 us | 93.00 us | 116.00 us | 27.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.78% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 168 | 3.20 ms | aggregate_under_stage_targets | 1.02 ms | 1.32 ms | 860.00 us | -204.00 us | 81.00 us | 26.00 us | 140.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.16% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 23 | 3.37 ms | mask_bound | 1.68 ms | 1.13 ms | 555.00 us | -365.00 us | -576.00 us | 217.00 us | 445.00 us | 3466 | 8 | 8 | 14866 | 8 | 100.00% | 87.02% | 0 | 0 | 17400 | 4059 | 12826 | 515 | 16577 | 13980 | 13980 | 0 | 0 | 639 | 593 |
| 170 | 3.41 ms | mask_bound | 1.48 ms | 1.29 ms | 628.00 us | -406.00 us | -383.00 us | 56.00 us | 372.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 54.45% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 153 | 3.83 ms | mixed | 1.41 ms | 1.44 ms | 967.00 us | -826.00 us | -314.00 us | -93.00 us | 33.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.35% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 41 | 2.92 ms | on_target | 1.29 ms | 1.30 ms | 334.00 us | 78.00 us | -189.00 us | 52.00 us | 666.00 us | 5428 | 5 | 5 | 8385 | 5 | 100.00% | 86.52% | 0 | 0 | 20105 | 5976 | 13624 | 505 | 19281 | 14713 | 14713 | 0 | 0 | 584 | 548 |
| 0 | 3.27 ms | mask_bound | 1.27 ms | 1.20 ms | 799.00 us | -266.00 us | -167.00 us | 150.00 us | 201.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.21% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 25 | 3.03 ms | mask_bound | 1.25 ms | 1.19 ms | 595.00 us | -33.00 us | -149.00 us | 162.00 us | 405.00 us | 4115 | 7 | 7 | 16315 | 5 | 84.81% | 78.31% | 2 | 0 | 18833 | 4692 | 13629 | 512 | 18007 | 14770 | 14770 | 0 | 0 | 629 | 577 |
| 4 | 2.84 ms | on_target | 1.19 ms | 1.07 ms | 588.00 us | 157.00 us | -85.00 us | 281.00 us | 412.00 us | 2664 | 8 | 8 | 15958 | 6 | 88.60% | 80.78% | 2 | 0 | 17673 | 3174 | 14009 | 490 | 16826 | 15081 | 15081 | 0 | 0 | 582 | 510 |
| 6 | 2.70 ms | on_target | 1.17 ms | 1.05 ms | 475.00 us | 298.00 us | -71.00 us | 295.00 us | 525.00 us | 2692 | 5 | 5 | 16160 | 4 | 55.81% | 58.31% | 1 | 0 | 16975 | 3163 | 13370 | 442 | 16154 | 14339 | 14339 | 0 | 0 | 527 | 471 |
| 48 | 3.01 ms | aggregate_under_stage_targets | 1.09 ms | 1.28 ms | 632.00 us | -6.00 us | 7.00 us | 69.00 us | 368.00 us | 5097 | 8 | 8 | 18476 | 6 | 86.20% | 78.79% | 2 | 1 | 20139 | 5620 | 14033 | 486 | 19331 | 15093 | 15093 | 0 | 0 | 574 | 523 |
| 96 | 2.59 ms | on_target | 1.08 ms | 1.10 ms | 407.00 us | 411.00 us | 17.00 us | 252.00 us | 593.00 us | 3979 | 6 | 6 | 13733 | 4 | 58.71% | 61.42% | 2 | 2 | 15176 | 4444 | 10295 | 437 | 14361 | 11246 | 11246 | 0 | 0 | 514 | 465 |
| 114 | 2.82 ms | on_target | 1.08 ms | 1.26 ms | 473.00 us | 178.00 us | 17.00 us | 85.00 us | 527.00 us | 5362 | 6 | 6 | 15559 | 4 | 58.94% | 65.75% | 2 | 0 | 19517 | 5919 | 13072 | 526 | 18687 | 14197 | 14197 | 0 | 0 | 599 | 557 |
| 7 | 3.19 ms | aggregate_under_stage_targets | 1.08 ms | 1.11 ms | 996.00 us | -185.00 us | 20.00 us | 242.00 us | 4.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 83.63% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 188 | 2.51 ms | on_target | 1.08 ms | 1.06 ms | 370.00 us | 494.00 us | 22.00 us | 292.00 us | 630.00 us | 3792 | 4 | 4 | 11980 | 2 | 30.93% | 33.78% | 2 | 2 | 16131 | 4335 | 11275 | 521 | 15307 | 12422 | 12422 | 0 | 0 | 626 | 543 |
| 187 | 2.55 ms | on_target | 1.05 ms | 1.06 ms | 434.00 us | 452.00 us | 46.00 us | 291.00 us | 566.00 us | 3770 | 5 | 5 | 15872 | 3 | 48.23% | 55.52% | 2 | 2 | 16243 | 4298 | 11435 | 510 | 15422 | 12554 | 12554 | 0 | 0 | 609 | 528 |
| 133 | 2.63 ms | on_target | 1.05 ms | 985.00 us | 595.00 us | 367.00 us | 47.00 us | 365.00 us | 405.00 us | 2872 | 6 | 6 | 16734 | 4 | 59.42% | 62.01% | 2 | 2 | 13652 | 3371 | 9788 | 493 | 12862 | 10845 | 10845 | 0 | 0 | 564 | 499 |
| 105 | 2.83 ms | on_target | 1.05 ms | 1.06 ms | 725.00 us | 168.00 us | 50.00 us | 294.00 us | 275.00 us | 4147 | 9 | 9 | 23315 | 6 | 59.53% | 62.06% | 3 | 1 | 15906 | 4658 | 10790 | 458 | 15081 | 11793 | 11793 | 0 | 0 | 545 | 511 |
| 24 | 2.96 ms | on_target | 1.05 ms | 1.13 ms | 777.00 us | 40.00 us | 51.00 us | 216.00 us | 223.00 us | 3558 | 10 | 10 | 20976 | 9 | 92.79% | 81.33% | 1 | 0 | 17815 | 4144 | 13150 | 521 | 16993 | 14310 | 14310 | 0 | 0 | 639 | 586 |
| 98 | 2.39 ms | on_target | 1.05 ms | 941.00 us | 401.00 us | 607.00 us | 51.00 us | 409.00 us | 599.00 us | 3295 | 6 | 6 | 14131 | 4 | 59.50% | 61.34% | 2 | 2 | 13814 | 3707 | 9708 | 399 | 12999 | 10563 | 10563 | 0 | 0 | 456 | 412 |
| 132 | 2.39 ms | on_target | 1.05 ms | 955.00 us | 386.00 us | 610.00 us | 53.00 us | 395.00 us | 614.00 us | 3074 | 5 | 5 | 13836 | 3 | 51.28% | 57.51% | 2 | 2 | 13915 | 3556 | 9893 | 466 | 13109 | 10893 | 10893 | 0 | 0 | 534 | 482 |
| 169 | 3.34 ms | aggregate_under_stage_targets | 1.04 ms | 1.35 ms | 948.00 us | -340.00 us | 55.00 us | 4.00 us | 52.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.54% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 56 | 3.46 ms | ccl_bound | 982.00 us | 1.69 ms | 793.00 us | -462.00 us | 118.00 us | -336.00 us | 207.00 us | 5157 | 10 | 10 | 20519 | 9 | 92.03% | 82.09% | 1 | 0 | 19243 | 5694 | 13058 | 491 | 18412 | 14135 | 14135 | 0 | 0 | 586 | 537 |
| 38 | 3.85 ms | mixed | 1.01 ms | 1.66 ms | 1.19 ms | -855.00 us | 94.00 us | -313.00 us | -185.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.64% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.94 ms | on_target | 1.01 ms | 1.51 ms | 417.00 us | 63.00 us | 91.00 us | -160.00 us | 583.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.90% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.22 ms | ccl_bound | 993.00 us | 1.47 ms | 761.00 us | -221.00 us | 107.00 us | -117.00 us | 239.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.94% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.07 ms | ccl_bound | 993.00 us | 1.45 ms | 623.00 us | -67.00 us | 107.00 us | -100.00 us | 377.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.84% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 153 | 3.83 ms | mixed | 1.41 ms | 1.44 ms | 967.00 us | -826.00 us | -314.00 us | -93.00 us | 33.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.35% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 29 | 2.95 ms | on_target | 1.03 ms | 1.43 ms | 481.00 us | 52.00 us | 68.00 us | -84.00 us | 519.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.70% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.96 ms | on_target | 1.01 ms | 1.43 ms | 525.00 us | 38.00 us | 92.00 us | -78.00 us | 475.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.76% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.14 ms | ccl_bound | 1.03 ms | 1.40 ms | 702.00 us | -139.00 us | 68.00 us | -54.00 us | 298.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 89.03% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.46 ms | mixed | 1.03 ms | 1.40 ms | 1.03 ms | -459.00 us | 73.00 us | -51.00 us | -30.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.42% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 32 | 2.71 ms | on_target | 984.00 us | 1.40 ms | 325.00 us | 292.00 us | 116.00 us | -48.00 us | 675.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 88.00% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 40 | 3.00 ms | on_target | 1.02 ms | 1.39 ms | 586.00 us | 5.00 us | 79.00 us | -36.00 us | 414.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.28% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 35 | 3.03 ms | ccl_bound | 968.00 us | 1.38 ms | 679.00 us | -26.00 us | 132.00 us | -28.00 us | 321.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 80.55% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 36 | 3.12 ms | ccl_bound | 983.00 us | 1.38 ms | 761.00 us | -122.00 us | 117.00 us | -27.00 us | 239.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.26% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 33 | 2.89 ms | on_target | 982.00 us | 1.37 ms | 539.00 us | 111.00 us | 118.00 us | -17.00 us | 461.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.75% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 34 | 3.16 ms | ccl_bound | 981.00 us | 1.36 ms | 818.00 us | -157.00 us | 119.00 us | -7.00 us | 182.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.79% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 169 | 3.34 ms | aggregate_under_stage_targets | 1.04 ms | 1.35 ms | 948.00 us | -340.00 us | 55.00 us | 4.00 us | 52.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.54% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.90 ms | on_target | 985.00 us | 1.34 ms | 574.00 us | 100.00 us | 115.00 us | 10.00 us | 426.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.58% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 995.00 us | 1.34 ms | 955.00 us | -289.00 us | 105.00 us | 12.00 us | 45.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.95% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.20 ms | aggregate_under_stage_targets | 1.02 ms | 1.32 ms | 860.00 us | -204.00 us | 81.00 us | 26.00 us | 140.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.16% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5 | 4.03 ms | roi_bound | 1.02 ms | 1.09 ms | 1.92 ms | -1.03 ms | 78.00 us | 262.00 us | -920.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 26.56% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 3 | 3.74 ms | roi_bound | 1.03 ms | 1.08 ms | 1.62 ms | -736.00 us | 66.00 us | 266.00 us | -618.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.84% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 20 | 3.48 ms | roi_bound | 994.00 us | 1.21 ms | 1.27 ms | -475.00 us | 106.00 us | 138.00 us | -269.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 76.20% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 161 | 3.37 ms | roi_bound | 1.01 ms | 1.14 ms | 1.21 ms | -368.00 us | 87.00 us | 208.00 us | -212.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.91% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.23 ms | roi_bound | 1.00 ms | 1.03 ms | 1.20 ms | -232.00 us | 96.00 us | 320.00 us | -197.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.69% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.85 ms | mixed | 1.01 ms | 1.66 ms | 1.19 ms | -855.00 us | 94.00 us | -313.00 us | -185.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.64% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 3.42 ms | roi_bound | 997.00 us | 1.29 ms | 1.12 ms | -417.00 us | 103.00 us | 55.00 us | -125.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.42% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 3.16 ms | roi_bound | 993.00 us | 1.04 ms | 1.12 ms | -160.00 us | 107.00 us | 306.00 us | -122.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.22% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.31 ms | roi_bound | 1.00 ms | 1.21 ms | 1.09 ms | -311.00 us | 95.00 us | 140.00 us | -95.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.80% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 3.37 ms | roi_bound | 1.00 ms | 1.29 ms | 1.08 ms | -373.00 us | 99.00 us | 58.00 us | -79.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.87% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 3.18 ms | roi_bound | 986.00 us | 1.16 ms | 1.03 ms | -181.00 us | 114.00 us | 191.00 us | -35.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.13% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.46 ms | mixed | 1.03 ms | 1.40 ms | 1.03 ms | -459.00 us | 73.00 us | -51.00 us | -30.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.42% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 7 | 3.19 ms | aggregate_under_stage_targets | 1.08 ms | 1.11 ms | 996.00 us | -185.00 us | 20.00 us | 242.00 us | 4.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 83.63% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.96 ms | on_target | 992.00 us | 998.00 us | 975.00 us | 35.00 us | 108.00 us | 352.00 us | 25.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.23% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 116 | 3.21 ms | aggregate_under_stage_targets | 1.01 ms | 1.23 ms | 973.00 us | -215.00 us | 93.00 us | 116.00 us | 27.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.78% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 3.83 ms | mixed | 1.41 ms | 1.44 ms | 967.00 us | -826.00 us | -314.00 us | -93.00 us | 33.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.35% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 77 | 2.95 ms | on_target | 1.01 ms | 982.00 us | 956.00 us | 54.00 us | 93.00 us | 368.00 us | 44.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 75.41% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 995.00 us | 1.34 ms | 955.00 us | -289.00 us | 105.00 us | 12.00 us | 45.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.95% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.34 ms | aggregate_under_stage_targets | 1.04 ms | 1.35 ms | 948.00 us | -340.00 us | 55.00 us | 4.00 us | 52.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.54% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 989.00 us | 1.11 ms | 946.00 us | -42.00 us | 111.00 us | 243.00 us | 54.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 60.25% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.42 ms | roi_bound | 997.00 us | 1.29 ms | 1.12 ms | -417.00 us | 103.00 us | 55.00 us | -125.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.42% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.74 ms | roi_bound | 1.03 ms | 1.08 ms | 1.62 ms | -736.00 us | 66.00 us | 266.00 us | -618.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.84% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.31 ms | roi_bound | 1.00 ms | 1.21 ms | 1.09 ms | -311.00 us | 95.00 us | 140.00 us | -95.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.80% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 995.00 us | 1.34 ms | 955.00 us | -289.00 us | 105.00 us | 12.00 us | 45.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.95% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.97 ms | on_target | 989.00 us | 1.07 ms | 912.00 us | 30.00 us | 111.00 us | 281.00 us | 88.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 65.57% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.95 ms | on_target | 973.00 us | 1.14 ms | 833.00 us | 54.00 us | 127.00 us | 210.00 us | 167.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 57.74% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.21 ms | aggregate_under_stage_targets | 1.01 ms | 1.23 ms | 973.00 us | -215.00 us | 93.00 us | 116.00 us | 27.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.78% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.37 ms | roi_bound | 1.01 ms | 1.14 ms | 1.21 ms | -368.00 us | 87.00 us | 208.00 us | -212.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.91% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.81 ms | on_target | 981.00 us | 1.02 ms | 810.00 us | 185.00 us | 119.00 us | 327.00 us | 190.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 62.71% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.23 ms | roi_bound | 1.00 ms | 1.03 ms | 1.20 ms | -232.00 us | 96.00 us | 320.00 us | -197.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.69% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.18 ms | roi_bound | 986.00 us | 1.16 ms | 1.03 ms | -181.00 us | 114.00 us | 191.00 us | -35.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.13% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.16 ms | roi_bound | 993.00 us | 1.04 ms | 1.12 ms | -160.00 us | 107.00 us | 306.00 us | -122.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.22% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 989.00 us | 1.11 ms | 946.00 us | -42.00 us | 111.00 us | 243.00 us | 54.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 60.25% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.48 ms | roi_bound | 994.00 us | 1.21 ms | 1.27 ms | -475.00 us | 106.00 us | 138.00 us | -269.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 76.20% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.37 ms | roi_bound | 1.00 ms | 1.29 ms | 1.08 ms | -373.00 us | 99.00 us | 58.00 us | -79.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.87% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.85 ms | mixed | 1.01 ms | 1.66 ms | 1.19 ms | -855.00 us | 94.00 us | -313.00 us | -185.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.64% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 3.19 ms | aggregate_under_stage_targets | 1.08 ms | 1.11 ms | 996.00 us | -185.00 us | 20.00 us | 242.00 us | 4.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 83.63% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.96 ms | on_target | 992.00 us | 998.00 us | 975.00 us | 35.00 us | 108.00 us | 352.00 us | 25.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.23% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.76 ms | on_target | 979.00 us | 1.03 ms | 754.00 us | 237.00 us | 121.00 us | 321.00 us | 246.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 51.98% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.34 ms | aggregate_under_stage_targets | 1.04 ms | 1.35 ms | 948.00 us | -340.00 us | 55.00 us | 4.00 us | 52.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.54% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.85 ms | mixed | 1.01 ms | 1.66 ms | 1.19 ms | -855.00 us | 94.00 us | -313.00 us | -185.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.64% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.94 ms | on_target | 1.01 ms | 1.51 ms | 417.00 us | 63.00 us | 91.00 us | -160.00 us | 583.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.90% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.22 ms | ccl_bound | 993.00 us | 1.47 ms | 761.00 us | -221.00 us | 107.00 us | -117.00 us | 239.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.94% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.95 ms | on_target | 1.03 ms | 1.43 ms | 481.00 us | 52.00 us | 68.00 us | -84.00 us | 519.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.70% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.07 ms | ccl_bound | 993.00 us | 1.45 ms | 623.00 us | -67.00 us | 107.00 us | -100.00 us | 377.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.84% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.96 ms | on_target | 1.01 ms | 1.43 ms | 525.00 us | 38.00 us | 92.00 us | -78.00 us | 475.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.76% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.34 ms | aggregate_under_stage_targets | 1.04 ms | 1.35 ms | 948.00 us | -340.00 us | 55.00 us | 4.00 us | 52.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.54% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.14 ms | ccl_bound | 1.03 ms | 1.40 ms | 702.00 us | -139.00 us | 68.00 us | -54.00 us | 298.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 89.03% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 3.00 ms | on_target | 1.02 ms | 1.39 ms | 586.00 us | 5.00 us | 79.00 us | -36.00 us | 414.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.28% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 995.00 us | 1.34 ms | 955.00 us | -289.00 us | 105.00 us | 12.00 us | 45.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.95% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.20 ms | aggregate_under_stage_targets | 1.02 ms | 1.32 ms | 860.00 us | -204.00 us | 81.00 us | 26.00 us | 140.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.16% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.71 ms | on_target | 984.00 us | 1.40 ms | 325.00 us | 292.00 us | 116.00 us | -48.00 us | 675.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 88.00% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.90 ms | on_target | 985.00 us | 1.34 ms | 574.00 us | 100.00 us | 115.00 us | 10.00 us | 426.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.58% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 3.41 ms | mask_bound | 1.48 ms | 1.29 ms | 628.00 us | -406.00 us | -383.00 us | 56.00 us | 372.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 54.45% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.46 ms | mixed | 1.03 ms | 1.40 ms | 1.03 ms | -459.00 us | 73.00 us | -51.00 us | -30.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.42% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.12 ms | ccl_bound | 983.00 us | 1.38 ms | 761.00 us | -122.00 us | 117.00 us | -27.00 us | 239.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.26% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.11 ms | aggregate_under_stage_targets | 1.01 ms | 1.27 ms | 834.00 us | -109.00 us | 94.00 us | 82.00 us | 166.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.66% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.94 ms | on_target | 1.02 ms | 1.32 ms | 595.00 us | 65.00 us | 77.00 us | 34.00 us | 405.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.72% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.03 ms | ccl_bound | 968.00 us | 1.38 ms | 679.00 us | -26.00 us | 132.00 us | -28.00 us | 321.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 80.55% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.89 ms | on_target | 982.00 us | 1.37 ms | 539.00 us | 111.00 us | 118.00 us | -17.00 us | 461.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.75% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.85 ms | mixed | 1.01 ms | 1.66 ms | 1.19 ms | -855.00 us | 94.00 us | -313.00 us | -185.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.64% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.94 ms | on_target | 1.01 ms | 1.51 ms | 417.00 us | 63.00 us | 91.00 us | -160.00 us | 583.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.90% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.22 ms | ccl_bound | 993.00 us | 1.47 ms | 761.00 us | -221.00 us | 107.00 us | -117.00 us | 239.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.94% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.07 ms | ccl_bound | 993.00 us | 1.45 ms | 623.00 us | -67.00 us | 107.00 us | -100.00 us | 377.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.84% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.95 ms | on_target | 1.03 ms | 1.43 ms | 481.00 us | 52.00 us | 68.00 us | -84.00 us | 519.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.70% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.96 ms | on_target | 1.01 ms | 1.43 ms | 525.00 us | 38.00 us | 92.00 us | -78.00 us | 475.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.76% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.14 ms | ccl_bound | 1.03 ms | 1.40 ms | 702.00 us | -139.00 us | 68.00 us | -54.00 us | 298.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 89.03% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.46 ms | mixed | 1.03 ms | 1.40 ms | 1.03 ms | -459.00 us | 73.00 us | -51.00 us | -30.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.42% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.03 ms | ccl_bound | 968.00 us | 1.38 ms | 679.00 us | -26.00 us | 132.00 us | -28.00 us | 321.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 80.55% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.71 ms | on_target | 984.00 us | 1.40 ms | 325.00 us | 292.00 us | 116.00 us | -48.00 us | 675.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 88.00% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.12 ms | ccl_bound | 983.00 us | 1.38 ms | 761.00 us | -122.00 us | 117.00 us | -27.00 us | 239.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.26% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.16 ms | ccl_bound | 981.00 us | 1.36 ms | 818.00 us | -157.00 us | 119.00 us | -7.00 us | 182.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.79% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.89 ms | on_target | 982.00 us | 1.37 ms | 539.00 us | 111.00 us | 118.00 us | -17.00 us | 461.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.75% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 3.00 ms | on_target | 1.02 ms | 1.39 ms | 586.00 us | 5.00 us | 79.00 us | -36.00 us | 414.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.28% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 995.00 us | 1.34 ms | 955.00 us | -289.00 us | 105.00 us | 12.00 us | 45.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.95% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.34 ms | aggregate_under_stage_targets | 1.04 ms | 1.35 ms | 948.00 us | -340.00 us | 55.00 us | 4.00 us | 52.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.54% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.90 ms | on_target | 985.00 us | 1.34 ms | 574.00 us | 100.00 us | 115.00 us | 10.00 us | 426.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.58% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.79 ms | on_target | 983.00 us | 1.31 ms | 505.00 us | 205.00 us | 117.00 us | 43.00 us | 495.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.45% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.94 ms | on_target | 1.02 ms | 1.32 ms | 595.00 us | 65.00 us | 77.00 us | 34.00 us | 405.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.72% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.88 ms | on_target | 981.00 us | 1.30 ms | 598.00 us | 115.00 us | 119.00 us | 45.00 us | 402.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 71.07% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

