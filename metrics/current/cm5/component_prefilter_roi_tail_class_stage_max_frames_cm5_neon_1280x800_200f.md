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
| estimated_total | 2.80 ms | 2.76 ms | 3.36 ms | 7.37 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 993.32 us | 1.08 ms | 1.53 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.14 ms | 1.12 ms | 1.39 ms | 1.67 ms |
| run_length_ccl_scan | 1.11 ms | 1.09 ms | 1.35 ms | 1.62 ms |
| run_length_ccl_finalize | 27.19 us | 26.33 us | 38.28 us | 45.85 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 27.19 us | 26.33 us | 38.28 us | 45.85 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 643.87 us | 602.05 us | 1.07 ms | 4.85 ms |
| roi_decode | 10.85 us | 9.65 us | 21.70 us | 59.63 us |
| roi_prefilter_candidate_decode_total | 655.34 us | 613.76 us | 1.08 ms | 4.87 ms |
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
| > 3.00 ms | 37 |
| > 3.50 ms | 6 |
| > 4.00 ms | 1 |
| real max | 7.37 ms |
| diagnostic max without single slowest frame | 3.82 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 3 |
| ccl_bound | 7 |
| roi_bound | 7 |
| mixed | 7 |
| aggregate_under_stage_targets | 13 |
| total | 37 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 3 |
| ccl | 7 |
| roi | 7 |
| mask+ccl | 2 |
| mask+roi | 1 |
| ccl+roi | 4 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 13 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 37 |
| avg_zero_quad_area_share | 72.56% |
| avg_zero_quad_time_share | 68.45% |
| frames_zero_quad_area_ge_75pct | 19 |
| frames_zero_quad_time_ge_75pct | 16 |
| avg_zero_quad_rois | 7.16 |

- ROI tail class thresholds: `high_zero_quad` means zero-quad ROI time >= 75.00%; `large_area` means merged ROI area >= 40000 px.

| ROI Tail Class | Over-3ms Frames |
| --- | ---: |
| high_zero_quad | 13 |
| large_area | 2 |
| mixed_high_zero_quad_large_area | 3 |
| mixed_or_moderate | 19 |

| ROI Tail Class | mask_bound | ccl_bound | roi_bound | mixed | aggregate_under_stage_targets |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 0 | 5 | 1 | 5 | 2 |
| large_area | 0 | 1 | 1 | 0 | 0 |
| mixed_high_zero_quad_large_area | 0 | 0 | 2 | 0 | 1 |
| mixed_or_moderate | 3 | 1 | 3 | 2 | 10 |

| ROI Tail Class | Frames | Avg Total | Avg Mask | Avg CCL | Avg ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 13 | 3.56 ms | 1.03 ms | 1.37 ms | 1.16 ms |
| large_area | 2 | 3.40 ms | 1.02 ms | 1.32 ms | 1.06 ms |
| mixed_high_zero_quad_large_area | 3 | 3.37 ms | 987.00 us | 1.17 ms | 1.21 ms |
| mixed_or_moderate | 19 | 3.16 ms | 1.09 ms | 1.22 ms | 851.00 us |

| ROI Tail Class | Frames | P95 Total | P95 Mask | P95 CCL | P95 ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 13 | 7.37 ms | 1.33 ms | 1.67 ms | 4.85 ms |
| large_area | 2 | 3.53 ms | 1.05 ms | 1.35 ms | 1.19 ms |
| mixed_high_zero_quad_large_area | 3 | 3.70 ms | 991.00 us | 1.22 ms | 1.62 ms |
| mixed_or_moderate | 19 | 3.51 ms | 1.53 ms | 1.37 ms | 1.22 ms |

| ROI Tail Class | Frames | Max Total | Total Frame | Max Mask | Mask Frame | Max CCL | CCL Frame | Max ROI | ROI Frame |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 13 | 7.37 ms | 0 | 1.33 ms | 0 | 1.67 ms | 38 | 4.85 ms | 0 |
| large_area | 2 | 3.53 ms | 121 | 1.05 ms | 121 | 1.35 ms | 124 | 1.19 ms | 121 |
| mixed_high_zero_quad_large_area | 3 | 3.70 ms | 3 | 991.00 us | 3 | 1.22 ms | 116 | 1.62 ms | 3 |
| mixed_or_moderate | 19 | 3.51 ms | 20 | 1.53 ms | 33 | 1.37 ms | 20 | 1.22 ms | 161 |

| ROI Tail Class | Diagnostic Implementation Implication |
| --- | --- |
| high_zero_quad | Prioritize no-candidate ROI scan/setup reduction; preserve all ROIs and contour outputs. |
| large_area | Prioritize broad ROI row-scan cost and area-proportional work; do not cap or shrink valid ROI coverage. |
| mixed_high_zero_quad_large_area | Prioritize reusable ROI scratch/setup plus row-scan reduction before run-list input experiments. |
| mixed_or_moderate | Treat as distributed pressure; look for common overhead and mask/CCL/ROI shaving rather than class-specific shortcuts. |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 3 | 6.67 | 16795.00 | 21631 | 174 | 4.00 | 58.81% | 58.61% | 64.05% | 1 | 0 |
| ccl_bound | 7 | 9.29 | 22862.14 | 44015 | 124 | 7.14 | 77.20% | 69.21% | 83.62% | 30 | 5 |
| roi_bound | 7 | 9.71 | 43355.00 | 57681 | 121 | 7.14 | 67.47% | 62.49% | 85.72% | 3 | 3 |
| mixed | 7 | 10.71 | 24856.71 | 34001 | 20 | 8.57 | 85.43% | 80.53% | 95.69% | 0 | 5 |
| aggregate_under_stage_targets | 13 | 10.31 | 28083.54 | 40701 | 116 | 7.15 | 69.06% | 67.03% | 84.63% | 116 | 3 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound max_area | mixed_or_moderate | 174 | 3.18 ms | 1.46 ms | 1.07 ms | 646.00 us | 16217 | 28.02% | 68.87% | 3.09% | 8 | 21631 | 8 | 21631 | 4830 | 4 | 44.23% | 48.14% | 4031 |
| mask_bound max_zero_quad_time | mixed_or_moderate | 1 | 3.09 ms | 1.29 ms | 1.15 ms | 651.00 us | 18680 | 19.96% | 77.20% | 2.82% | 8 | 17073 | 8 | 17073 | 3160 | 5 | 72.22% | 64.05% | 3159 |
| ccl_bound max_area | large_area | 124 | 3.28 ms | 996.00 us | 1.35 ms | 929.00 us | 20882 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 2 | 11.90% | 19.16% | 6118 |
| ccl_bound max_zero_quad_time | high_zero_quad | 30 | 3.37 ms | 995.00 us | 1.63 ms | 745.00 us | 22296 | 30.74% | 66.91% | 2.34% | 8 | 17452 | 8 | 17452 | 3420 | 8 | 100.00% | 83.62% | 6244 |
| roi_bound max_area | large_area | 121 | 3.53 ms | 1.05 ms | 1.29 ms | 1.19 ms | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 6 | 88.21% | 71.09% | 5549 |
| roi_bound max_zero_quad_time | mixed_high_zero_quad_large_area | 3 | 3.70 ms | 991.00 us | 1.08 ms | 1.62 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.72% | 2748 |
| mixed max_area | mixed_or_moderate | 20 | 3.51 ms | 993.00 us | 1.37 ms | 1.14 ms | 19706 | 24.96% | 72.35% | 2.67% | 13 | 34001 | 13 | 34001 | 5751 | 10 | 78.57% | 73.68% | 4377 |
| mixed max_zero_quad_time | high_zero_quad | 0 | 7.37 ms | 1.33 ms | 1.19 ms | 4.85 ms | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 95.69% | 3389 |
| aggregate_under_stage_targets max_area | mixed_high_zero_quad_large_area | 116 | 3.15 ms | 981.00 us | 1.22 ms | 944.00 us | 18987 | 29.55% | 67.74% | 2.70% | 6 | 40701 | 6 | 40701 | 28270 | 6 | 100.00% | 84.63% | 5045 |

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
| total | 0 | 7.37 ms | 1.33 ms | 1.19 ms | 4.85 ms | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 95.69% | 3389 |
| ccl | 38 | 3.82 ms | 990.00 us | 1.67 ms | 1.16 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.50% | 7905 |
| roi | 0 | 7.37 ms | 1.33 ms | 1.19 ms | 4.85 ms | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 7 | 81.39% | 95.69% | 3389 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 7.37 ms | 1.19 ms | 4.85 ms | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | 1.67 ms | 1.16 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 7.37 ms | 1.19 ms | 4.85 ms | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 7.37 ms | 1.33 ms | 1.19 ms | 4.85 ms | 9 | 21944 | 9 | 21944 | 2438 | 3280 | 7 | 81.39% | 95.69% | 2 | 3389 | 19124 | 20.69% | 76.48% | 2.82% |
| 3 | 3.70 ms | 991.00 us | 1.08 ms | 1.62 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.72% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.36 ms | 997.00 us | 1.14 ms | 1.22 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 42.20% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.19 ms | 984.00 us | 1.02 ms | 1.18 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 76.61% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.16 ms | 1.02 ms | 1.04 ms | 1.09 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 66.63% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 0
- roi_time: 4.85 ms
- merged_rois: 9
- merged_roi_area: 21944
- largest_roi_area: 3280

| Rank | ROI Area | Share |
| ---: | ---: | ---: |
| 1 | 3280 | 14.94% |
| 2 | 3200 | 14.58% |
| 3 | 3096 | 14.10% |
| 4 | 2832 | 12.90% |
| 5 | 2400 | 10.93% |
| 6 | 2300 | 10.48% |
| 7 | 2065 | 9.41% |
| 8 | 1785 | 8.13% |


## Worst ROI Frame Timing Breakdown

- frame: 0
- roi_time: 4.85 ms
- merged_rois: 9
- merged_roi_area: 21944

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 4.17 ms | 3280 | 687 | 20.94% | 231 | 680 | 0 | 82 | 0 | 86.02% | 14.94% |
| 2 | 117.00 us | 2832 | 847 | 29.90% | 177 | 869 | 0 | 59 | 0 | 2.41% | 12.90% |
| 3 | 97.00 us | 3200 | 727 | 22.71% | 174 | 742 | 2 | 78 | 0 | 2.00% | 14.58% |
| 4 | 91.00 us | 3096 | 639 | 20.63% | 140 | 663 | 0 | 36 | 1 | 1.87% | 14.10% |
| 5 | 76.00 us | 2300 | 528 | 22.95% | 142 | 548 | 0 | 50 | 0 | 1.56% | 10.48% |
| 6 | 69.00 us | 2400 | 527 | 21.95% | 79 | 532 | 2 | 30 | 0 | 1.42% | 10.93% |
| 7 | 60.00 us | 2065 | 501 | 24.26% | 80 | 404 | 2 | 33 | 0 | 1.23% | 9.41% |
| 8 | 50.00 us | 1785 | 361 | 20.22% | 87 | 339 | 0 | 51 | 0 | 1.03% | 8.13% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 75.63 ms | 82.35% | 367 | 16.21 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 91.84 ms | 67.00 us | 30 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 9.97 ms | 63.11% | 72 | 5.83 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 15.80 ms | 117.00 us | 20 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.32 ms | 71.29% | 2 | 935.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.26 ms | 407.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 4.17 ms | 3280 | 687 | 20.94% | 231 | 680 | 0 | 82 | 4.74% | 4.74% |
| 2 | 491.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.55% | 5.30% |
| 3 | 434.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.49% | 5.79% |
| 4 | 421.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.47% | 6.27% |
| 5 | 420.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.47% | 6.75% |
| 6 | 356.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.40% | 7.15% |
| 7 | 340.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.38% | 7.54% |
| 8 | 337.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.38% | 7.92% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 0 | 7.37 ms | 4.85 ms | 4.64 ms | 95.69% | 17862 | 81.39% | 7 | 9 | 21944 | 2 |
| 2 | 3 | 3.70 ms | 1.62 ms | 1.39 ms | 85.72% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 3 | 38 | 3.82 ms | 1.16 ms | 982.00 us | 84.50% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 49 | 3.53 ms | 1.15 ms | 935.00 us | 81.44% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 199 | 3.19 ms | 1.18 ms | 904.00 us | 76.61% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 6 | 121 | 3.53 ms | 1.19 ms | 846.00 us | 71.09% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 7 | 20 | 3.51 ms | 1.14 ms | 843.00 us | 73.68% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 8 | 27 | 3.39 ms | 1.02 ms | 834.00 us | 81.92% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 9 | 117 | 3.26 ms | 1.07 ms | 818.00 us | 76.59% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 10 | 116 | 3.15 ms | 944.00 us | 799.00 us | 84.63% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 163 | 3.00 ms | 920.00 us | 757.00 us | 82.28% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 150 | 2.96 ms | 980.00 us | 756.00 us | 77.14% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 0 | 4.64 ms | 7 | 17862 | 7 | 0 | 0 | small |
| 2 | 3 | 1.39 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 3 | 38 | 982.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 49 | 935.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 199 | 904.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 6 | 121 | 846.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 7 | 20 | 843.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 8 | 27 | 834.00 us | 12 | 26041 | 12 | 0 | 0 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.59 ms | 213.00 us | 83.00 us | 487.00 us |
| 4-7 | 125 | 672 | 1751330 | 57.48 ms | 459.00 us | 85.00 us | 4.64 ms |
| 8-11 | 29 | 259 | 639834 | 20.02 ms | 690.00 us | 77.00 us | 1.39 ms |
| 12+ | 1 | 12 | 26041 | 834.00 us | 834.00 us | 69.00 us | 834.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 43.94 us | 36.00 us | 70.00 us | 4.10 ms | 46.49 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 43.56 us | 36.00 us | 70.00 us | 4.10 ms | 46.09 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 32.46 us | 30.00 us | 54.00 us | 231.00 us | 34.35 ms |
| quad_filter | 2.98 us | 3.00 us | 5.00 us | 19.00 us | 3.15 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.1186 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 169 | 3.25 ms | 251.00 us | 982.00 us | 1.33 ms | 938.00 us | 118.00 us | 19.00 us | 62.00 us | 20835 | 12 | 29067 |
| 116 | 3.15 ms | 147.00 us | 981.00 us | 1.22 ms | 944.00 us | 119.00 us | 129.00 us | 56.00 us | 18987 | 6 | 40701 |
| 153 | 3.13 ms | 135.00 us | 996.00 us | 1.20 ms | 935.00 us | 104.00 us | 147.00 us | 65.00 us | 18634 | 11 | 28666 |
| 157 | 3.11 ms | 112.00 us | 1.02 ms | 1.11 ms | 975.00 us | 76.00 us | 237.00 us | 25.00 us | 16723 | 12 | 34474 |
| 168 | 3.11 ms | 109.00 us | 986.00 us | 1.30 ms | 823.00 us | 114.00 us | 51.00 us | 177.00 us | 20310 | 10 | 25278 |
| 45 | 3.09 ms | 94.00 us | 989.00 us | 1.25 ms | 848.00 us | 111.00 us | 95.00 us | 152.00 us | 19890 | 11 | 24303 |
| 173 | 3.06 ms | 62.00 us | 1.04 ms | 1.15 ms | 870.00 us | 59.00 us | 200.00 us | 130.00 us | 17435 | 12 | 27959 |
| 171 | 3.05 ms | 51.00 us | 984.00 us | 1.26 ms | 809.00 us | 116.00 us | 93.00 us | 191.00 us | 19474 | 9 | 23900 |
| 155 | 3.04 ms | 39.00 us | 978.00 us | 1.23 ms | 836.00 us | 122.00 us | 125.00 us | 164.00 us | 18632 | 10 | 27279 |
| 159 | 3.04 ms | 39.00 us | 1.01 ms | 1.17 ms | 859.00 us | 92.00 us | 180.00 us | 141.00 us | 17262 | 12 | 26828 |
| 18 | 3.01 ms | 13.00 us | 1.00 ms | 1.20 ms | 804.00 us | 96.00 us | 146.00 us | 196.00 us | 18475 | 9 | 25843 |
| 167 | 3.01 ms | 13.00 us | 987.00 us | 1.21 ms | 816.00 us | 113.00 us | 141.00 us | 184.00 us | 18612 | 11 | 23963 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 12 | 332.92 | 4368 |
| mask_excess_over_stage_target_us | 0 | 42.51 | 429 |
| ccl_excess_over_stage_target_us | 0 | 28.78 | 317 |
| roi_excess_over_stage_target_us | 0 | 155.24 | 3850 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 10 |
| ccl | 14 |
| roi | 13 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 7.37 ms | mixed | 1.33 ms | 1.19 ms | 4.85 ms | -4.37 ms | -231.00 us | 163.00 us | -3.85 ms | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 95.69% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 38 | 3.82 ms | mixed | 990.00 us | 1.67 ms | 1.16 ms | -820.00 us | 110.00 us | -317.00 us | -162.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.50% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.70 ms | roi_bound | 991.00 us | 1.08 ms | 1.62 ms | -700.00 us | 109.00 us | 268.00 us | -625.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.72% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 49 | 3.53 ms | mixed | 1.02 ms | 1.36 ms | 1.15 ms | -533.00 us | 77.00 us | -10.00 us | -148.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 81.44% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 121 | 3.53 ms | roi_bound | 1.05 ms | 1.29 ms | 1.19 ms | -531.00 us | 49.00 us | 61.00 us | -190.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 71.09% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 3.51 ms | mixed | 993.00 us | 1.37 ms | 1.14 ms | -513.00 us | 107.00 us | -24.00 us | -144.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.68% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 33 | 3.44 ms | mixed | 1.53 ms | 1.36 ms | 545.00 us | -438.00 us | -429.00 us | -12.00 us | 455.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.44% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 27 | 3.39 ms | mixed | 984.00 us | 1.39 ms | 1.02 ms | -390.00 us | 116.00 us | -37.00 us | -18.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.92% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 30 | 3.37 ms | ccl_bound | 995.00 us | 1.63 ms | 745.00 us | -370.00 us | 105.00 us | -279.00 us | 255.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 83.62% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 161 | 3.36 ms | roi_bound | 997.00 us | 1.14 ms | 1.22 ms | -358.00 us | 103.00 us | 208.00 us | -218.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 42.20% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 124 | 3.28 ms | ccl_bound | 996.00 us | 1.35 ms | 929.00 us | -276.00 us | 104.00 us | -1.00 us | 71.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.16% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 117 | 3.26 ms | roi_bound | 991.00 us | 1.20 ms | 1.07 ms | -259.00 us | 109.00 us | 151.00 us | -68.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.59% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 982.00 us | 1.33 ms | 938.00 us | -251.00 us | 118.00 us | 19.00 us | 62.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.54% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 160 | 3.20 ms | roi_bound | 997.00 us | 1.16 ms | 1.05 ms | -204.00 us | 103.00 us | 191.00 us | -47.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.62% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 34 | 3.20 ms | ccl_bound | 1.04 ms | 1.36 ms | 798.00 us | -201.00 us | 59.00 us | -12.00 us | 202.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.78% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 28 | 3.19 ms | ccl_bound | 982.00 us | 1.46 ms | 748.00 us | -194.00 us | 118.00 us | -112.00 us | 252.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.34% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 199 | 3.19 ms | roi_bound | 984.00 us | 1.02 ms | 1.18 ms | -189.00 us | 116.00 us | 327.00 us | -180.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.61% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 174 | 3.18 ms | mask_bound | 1.46 ms | 1.07 ms | 646.00 us | -180.00 us | -358.00 us | 275.00 us | 354.00 us | 4031 | 8 | 8 | 21631 | 4 | 44.23% | 48.14% | 4 | 2 | 16217 | 4545 | 11170 | 502 | 15401 | 12261 | 12261 | 0 | 0 | 589 | 514 |
| 13 | 3.16 ms | roi_bound | 1.02 ms | 1.04 ms | 1.09 ms | -159.00 us | 78.00 us | 307.00 us | -94.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.63% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 116 | 3.15 ms | aggregate_under_stage_targets | 981.00 us | 1.22 ms | 944.00 us | -147.00 us | 119.00 us | 129.00 us | 56.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.63% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 33 | 3.44 ms | mixed | 1.53 ms | 1.36 ms | 545.00 us | -438.00 us | -429.00 us | -12.00 us | 455.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.44% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 174 | 3.18 ms | mask_bound | 1.46 ms | 1.07 ms | 646.00 us | -180.00 us | -358.00 us | 275.00 us | 354.00 us | 4031 | 8 | 8 | 21631 | 4 | 44.23% | 48.14% | 4 | 2 | 16217 | 4545 | 11170 | 502 | 15401 | 12261 | 12261 | 0 | 0 | 589 | 514 |
| 140 | 3.10 ms | mask_bound | 1.45 ms | 1.28 ms | 366.00 us | -102.00 us | -354.00 us | 69.00 us | 634.00 us | 5605 | 4 | 4 | 11681 | 3 | 60.00% | 63.66% | 1 | 1 | 18954 | 6177 | 12229 | 548 | 18182 | 13405 | 13405 | 0 | 0 | 628 | 572 |
| 0 | 7.37 ms | mixed | 1.33 ms | 1.19 ms | 4.85 ms | -4.37 ms | -231.00 us | 163.00 us | -3.85 ms | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 95.69% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 1 | 3.09 ms | mask_bound | 1.29 ms | 1.15 ms | 651.00 us | -92.00 us | -190.00 us | 200.00 us | 349.00 us | 3159 | 8 | 8 | 17073 | 5 | 72.22% | 64.05% | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |
| 67 | 2.90 ms | on_target | 1.24 ms | 1.29 ms | 358.00 us | 103.00 us | -144.00 us | 56.00 us | 642.00 us | 5309 | 6 | 6 | 11115 | 3 | 47.60% | 48.60% | 3 | 1 | 18534 | 5748 | 12352 | 434 | 17720 | 13267 | 13267 | 0 | 0 | 481 | 439 |
| 192 | 2.58 ms | on_target | 1.11 ms | 1.09 ms | 380.00 us | 419.00 us | -12.00 us | 262.00 us | 620.00 us | 3474 | 5 | 5 | 14664 | 3 | 36.86% | 50.78% | 2 | 2 | 16089 | 4005 | 11578 | 506 | 15249 | 12692 | 12692 | 0 | 0 | 608 | 531 |
| 31 | 3.11 ms | mixed | 1.11 ms | 1.46 ms | 542.00 us | -113.00 us | -11.00 us | -109.00 us | 458.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 78.04% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 15 | 2.81 ms | on_target | 1.10 ms | 1.06 ms | 642.00 us | 194.00 us | 2.00 us | 285.00 us | 358.00 us | 3161 | 7 | 7 | 22012 | 5 | 59.04% | 60.28% | 2 | 0 | 16978 | 3638 | 12930 | 410 | 16158 | 13859 | 13859 | 0 | 0 | 519 | 477 |
| 65 | 2.67 ms | on_target | 1.08 ms | 1.21 ms | 375.00 us | 334.00 us | 16.00 us | 144.00 us | 625.00 us | 4632 | 6 | 6 | 10841 | 3 | 48.12% | 53.06% | 3 | 0 | 17702 | 5091 | 12146 | 465 | 16891 | 13121 | 13121 | 0 | 0 | 510 | 459 |
| 32 | 2.81 ms | on_target | 1.08 ms | 1.39 ms | 334.00 us | 193.00 us | 19.00 us | -42.00 us | 666.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.92% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 48 | 3.00 ms | on_target | 1.06 ms | 1.28 ms | 651.00 us | 4.00 us | 36.00 us | 70.00 us | 349.00 us | 5097 | 8 | 8 | 18476 | 6 | 86.20% | 77.88% | 2 | 1 | 20139 | 5620 | 14033 | 486 | 19331 | 15093 | 15093 | 0 | 0 | 574 | 523 |
| 85 | 2.42 ms | on_target | 1.06 ms | 986.00 us | 370.00 us | 585.00 us | 42.00 us | 364.00 us | 630.00 us | 3379 | 4 | 4 | 9494 | 2 | 47.33% | 56.75% | 2 | 2 | 13842 | 3897 | 9493 | 452 | 13032 | 10497 | 10497 | 0 | 0 | 552 | 518 |
| 123 | 2.96 ms | on_target | 1.05 ms | 1.33 ms | 573.00 us | 36.00 us | 45.00 us | 15.00 us | 427.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.16% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 120 | 2.98 ms | on_target | 1.05 ms | 1.33 ms | 597.00 us | 22.00 us | 46.00 us | 24.00 us | 403.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.09% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 121 | 3.53 ms | roi_bound | 1.05 ms | 1.29 ms | 1.19 ms | -531.00 us | 49.00 us | 61.00 us | -190.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 71.09% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 175 | 2.65 ms | on_target | 1.04 ms | 1.06 ms | 548.00 us | 345.00 us | 55.00 us | 289.00 us | 452.00 us | 3682 | 8 | 8 | 18684 | 5 | 47.97% | 53.46% | 3 | 1 | 16171 | 4265 | 11367 | 539 | 15332 | 12571 | 12571 | 0 | 0 | 665 | 583 |
| 84 | 2.39 ms | on_target | 1.04 ms | 935.00 us | 411.00 us | 610.00 us | 56.00 us | 415.00 us | 589.00 us | 3447 | 6 | 6 | 12975 | 4 | 62.23% | 66.18% | 2 | 2 | 13697 | 3891 | 9384 | 422 | 12895 | 10305 | 10305 | 0 | 0 | 499 | 444 |
| 7 | 2.94 ms | on_target | 1.04 ms | 1.03 ms | 862.00 us | 61.00 us | 58.00 us | 316.00 us | 138.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 86.19% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 34 | 3.20 ms | ccl_bound | 1.04 ms | 1.36 ms | 798.00 us | -201.00 us | 59.00 us | -12.00 us | 202.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.78% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 990.00 us | 1.67 ms | 1.16 ms | -820.00 us | 110.00 us | -317.00 us | -162.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.50% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 30 | 3.37 ms | ccl_bound | 995.00 us | 1.63 ms | 745.00 us | -370.00 us | 105.00 us | -279.00 us | 255.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 83.62% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 39 | 2.90 ms | on_target | 991.00 us | 1.49 ms | 410.00 us | 105.00 us | 109.00 us | -144.00 us | 590.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 67.31% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.19 ms | ccl_bound | 982.00 us | 1.46 ms | 748.00 us | -194.00 us | 118.00 us | -112.00 us | 252.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.34% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.08 ms | ccl_bound | 993.00 us | 1.46 ms | 622.00 us | -75.00 us | 107.00 us | -110.00 us | 378.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.52% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 3.11 ms | mixed | 1.11 ms | 1.46 ms | 542.00 us | -113.00 us | -11.00 us | -109.00 us | 458.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 78.04% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 2.89 ms | on_target | 989.00 us | 1.43 ms | 473.00 us | 111.00 us | 111.00 us | -76.00 us | 527.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.39% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 32 | 2.81 ms | on_target | 1.08 ms | 1.39 ms | 334.00 us | 193.00 us | 19.00 us | -42.00 us | 666.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.92% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 40 | 2.94 ms | on_target | 987.00 us | 1.39 ms | 568.00 us | 55.00 us | 113.00 us | -39.00 us | 432.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.24% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 27 | 3.39 ms | mixed | 984.00 us | 1.39 ms | 1.02 ms | -390.00 us | 116.00 us | -37.00 us | -18.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.92% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.04 ms | ccl_bound | 1.04 ms | 1.38 ms | 624.00 us | -44.00 us | 61.00 us | -29.00 us | 376.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.20% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 20 | 3.51 ms | mixed | 993.00 us | 1.37 ms | 1.14 ms | -513.00 us | 107.00 us | -24.00 us | -144.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.68% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 36 | 3.13 ms | ccl_bound | 1.01 ms | 1.36 ms | 756.00 us | -132.00 us | 88.00 us | -13.00 us | 244.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.87% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 33 | 3.44 ms | mixed | 1.53 ms | 1.36 ms | 545.00 us | -438.00 us | -429.00 us | -12.00 us | 455.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.44% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 34 | 3.20 ms | ccl_bound | 1.04 ms | 1.36 ms | 798.00 us | -201.00 us | 59.00 us | -12.00 us | 202.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.78% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 49 | 3.53 ms | mixed | 1.02 ms | 1.36 ms | 1.15 ms | -533.00 us | 77.00 us | -10.00 us | -148.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 81.44% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 124 | 3.28 ms | ccl_bound | 996.00 us | 1.35 ms | 929.00 us | -276.00 us | 104.00 us | -1.00 us | 71.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.16% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 123 | 2.96 ms | on_target | 1.05 ms | 1.33 ms | 573.00 us | 36.00 us | 45.00 us | 15.00 us | 427.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.16% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 982.00 us | 1.33 ms | 938.00 us | -251.00 us | 118.00 us | 19.00 us | 62.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.54% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 120 | 2.98 ms | on_target | 1.05 ms | 1.33 ms | 597.00 us | 22.00 us | 46.00 us | 24.00 us | 403.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.09% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 7.37 ms | mixed | 1.33 ms | 1.19 ms | 4.85 ms | -4.37 ms | -231.00 us | 163.00 us | -3.85 ms | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 95.69% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 3 | 3.70 ms | roi_bound | 991.00 us | 1.08 ms | 1.62 ms | -700.00 us | 109.00 us | 268.00 us | -625.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.72% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.36 ms | roi_bound | 997.00 us | 1.14 ms | 1.22 ms | -358.00 us | 103.00 us | 208.00 us | -218.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 42.20% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 121 | 3.53 ms | roi_bound | 1.05 ms | 1.29 ms | 1.19 ms | -531.00 us | 49.00 us | 61.00 us | -190.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 71.09% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 199 | 3.19 ms | roi_bound | 984.00 us | 1.02 ms | 1.18 ms | -189.00 us | 116.00 us | 327.00 us | -180.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.61% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.82 ms | mixed | 990.00 us | 1.67 ms | 1.16 ms | -820.00 us | 110.00 us | -317.00 us | -162.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.50% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 49 | 3.53 ms | mixed | 1.02 ms | 1.36 ms | 1.15 ms | -533.00 us | 77.00 us | -10.00 us | -148.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 81.44% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 20 | 3.51 ms | mixed | 993.00 us | 1.37 ms | 1.14 ms | -513.00 us | 107.00 us | -24.00 us | -144.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.68% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 3.16 ms | roi_bound | 1.02 ms | 1.04 ms | 1.09 ms | -159.00 us | 78.00 us | 307.00 us | -94.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.63% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.26 ms | roi_bound | 991.00 us | 1.20 ms | 1.07 ms | -259.00 us | 109.00 us | 151.00 us | -68.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.59% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 3.20 ms | roi_bound | 997.00 us | 1.16 ms | 1.05 ms | -204.00 us | 103.00 us | 191.00 us | -47.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.62% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.39 ms | mixed | 984.00 us | 1.39 ms | 1.02 ms | -390.00 us | 116.00 us | -37.00 us | -18.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.92% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 2.96 ms | on_target | 981.00 us | 995.00 us | 980.00 us | 43.00 us | 119.00 us | 355.00 us | 20.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.14% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 157 | 3.11 ms | aggregate_under_stage_targets | 1.02 ms | 1.11 ms | 975.00 us | -112.00 us | 76.00 us | 237.00 us | 25.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 60.30% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 116 | 3.15 ms | aggregate_under_stage_targets | 981.00 us | 1.22 ms | 944.00 us | -147.00 us | 119.00 us | 129.00 us | 56.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.63% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 982.00 us | 1.33 ms | 938.00 us | -251.00 us | 118.00 us | 19.00 us | 62.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.54% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 153 | 3.13 ms | aggregate_under_stage_targets | 996.00 us | 1.20 ms | 935.00 us | -135.00 us | 104.00 us | 147.00 us | 65.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 68.66% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 124 | 3.28 ms | ccl_bound | 996.00 us | 1.35 ms | 929.00 us | -276.00 us | 104.00 us | -1.00 us | 71.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.16% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 163 | 3.00 ms | on_target | 990.00 us | 1.09 ms | 920.00 us | 3.00 us | 110.00 us | 264.00 us | 80.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 82.28% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 77 | 2.88 ms | on_target | 982.00 us | 991.00 us | 906.00 us | 120.00 us | 118.00 us | 359.00 us | 94.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 78.47% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.53 ms | roi_bound | 1.05 ms | 1.29 ms | 1.19 ms | -531.00 us | 49.00 us | 61.00 us | -190.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 71.09% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.70 ms | roi_bound | 991.00 us | 1.08 ms | 1.62 ms | -700.00 us | 109.00 us | 268.00 us | -625.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.72% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.26 ms | roi_bound | 991.00 us | 1.20 ms | 1.07 ms | -259.00 us | 109.00 us | 151.00 us | -68.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.59% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.28 ms | ccl_bound | 996.00 us | 1.35 ms | 929.00 us | -276.00 us | 104.00 us | -1.00 us | 71.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.16% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.96 ms | on_target | 985.00 us | 1.07 ms | 905.00 us | 37.00 us | 115.00 us | 278.00 us | 95.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 65.19% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.96 ms | on_target | 991.00 us | 1.15 ms | 824.00 us | 37.00 us | 109.00 us | 203.00 us | 176.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 57.28% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.15 ms | aggregate_under_stage_targets | 981.00 us | 1.22 ms | 944.00 us | -147.00 us | 119.00 us | 129.00 us | 56.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.63% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.36 ms | roi_bound | 997.00 us | 1.14 ms | 1.22 ms | -358.00 us | 103.00 us | 208.00 us | -218.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 42.20% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.80 ms | on_target | 988.00 us | 1.03 ms | 778.00 us | 199.00 us | 112.00 us | 316.00 us | 222.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 62.59% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.19 ms | roi_bound | 984.00 us | 1.02 ms | 1.18 ms | -189.00 us | 116.00 us | 327.00 us | -180.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.61% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.20 ms | roi_bound | 997.00 us | 1.16 ms | 1.05 ms | -204.00 us | 103.00 us | 191.00 us | -47.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.62% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.16 ms | roi_bound | 1.02 ms | 1.04 ms | 1.09 ms | -159.00 us | 78.00 us | 307.00 us | -94.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.63% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.11 ms | aggregate_under_stage_targets | 1.02 ms | 1.11 ms | 975.00 us | -112.00 us | 76.00 us | 237.00 us | 25.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 60.30% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.51 ms | mixed | 993.00 us | 1.37 ms | 1.14 ms | -513.00 us | 107.00 us | -24.00 us | -144.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.68% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.53 ms | mixed | 1.02 ms | 1.36 ms | 1.15 ms | -533.00 us | 77.00 us | -10.00 us | -148.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 81.44% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.82 ms | mixed | 990.00 us | 1.67 ms | 1.16 ms | -820.00 us | 110.00 us | -317.00 us | -162.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.50% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.94 ms | on_target | 1.04 ms | 1.03 ms | 862.00 us | 61.00 us | 58.00 us | 316.00 us | 138.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 86.19% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.96 ms | on_target | 981.00 us | 995.00 us | 980.00 us | 43.00 us | 119.00 us | 355.00 us | 20.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.14% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.80 ms | on_target | 1.03 ms | 1.03 ms | 734.00 us | 202.00 us | 69.00 us | 318.00 us | 266.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 52.45% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 982.00 us | 1.33 ms | 938.00 us | -251.00 us | 118.00 us | 19.00 us | 62.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.54% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 990.00 us | 1.67 ms | 1.16 ms | -820.00 us | 110.00 us | -317.00 us | -162.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.50% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.90 ms | on_target | 991.00 us | 1.49 ms | 410.00 us | 105.00 us | 109.00 us | -144.00 us | 590.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 67.31% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.19 ms | ccl_bound | 982.00 us | 1.46 ms | 748.00 us | -194.00 us | 118.00 us | -112.00 us | 252.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.34% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.89 ms | on_target | 989.00 us | 1.43 ms | 473.00 us | 111.00 us | 111.00 us | -76.00 us | 527.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.39% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.08 ms | ccl_bound | 993.00 us | 1.46 ms | 622.00 us | -75.00 us | 107.00 us | -110.00 us | 378.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.52% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 3.11 ms | mixed | 1.11 ms | 1.46 ms | 542.00 us | -113.00 us | -11.00 us | -109.00 us | 458.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 78.04% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 982.00 us | 1.33 ms | 938.00 us | -251.00 us | 118.00 us | 19.00 us | 62.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.54% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.37 ms | ccl_bound | 995.00 us | 1.63 ms | 745.00 us | -370.00 us | 105.00 us | -279.00 us | 255.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 83.62% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.94 ms | on_target | 987.00 us | 1.39 ms | 568.00 us | 55.00 us | 113.00 us | -39.00 us | 432.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.24% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.28 ms | ccl_bound | 996.00 us | 1.35 ms | 929.00 us | -276.00 us | 104.00 us | -1.00 us | 71.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.16% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.11 ms | aggregate_under_stage_targets | 986.00 us | 1.30 ms | 823.00 us | -109.00 us | 114.00 us | 51.00 us | 177.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 65.49% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.81 ms | on_target | 1.08 ms | 1.39 ms | 334.00 us | 193.00 us | 19.00 us | -42.00 us | 666.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.92% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.96 ms | on_target | 1.05 ms | 1.33 ms | 573.00 us | 36.00 us | 45.00 us | 15.00 us | 427.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.16% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.90 ms | on_target | 994.00 us | 1.28 ms | 623.00 us | 100.00 us | 106.00 us | 68.00 us | 377.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 55.69% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.39 ms | mixed | 984.00 us | 1.39 ms | 1.02 ms | -390.00 us | 116.00 us | -37.00 us | -18.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.92% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.13 ms | ccl_bound | 1.01 ms | 1.36 ms | 756.00 us | -132.00 us | 88.00 us | -13.00 us | 244.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.87% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.05 ms | aggregate_under_stage_targets | 984.00 us | 1.26 ms | 809.00 us | -51.00 us | 116.00 us | 93.00 us | 191.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.71% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.98 ms | on_target | 1.05 ms | 1.33 ms | 597.00 us | 22.00 us | 46.00 us | 24.00 us | 403.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.09% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.04 ms | ccl_bound | 1.04 ms | 1.38 ms | 624.00 us | -44.00 us | 61.00 us | -29.00 us | 376.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.20% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 3.44 ms | mixed | 1.53 ms | 1.36 ms | 545.00 us | -438.00 us | -429.00 us | -12.00 us | 455.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.44% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 990.00 us | 1.67 ms | 1.16 ms | -820.00 us | 110.00 us | -317.00 us | -162.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.50% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.90 ms | on_target | 991.00 us | 1.49 ms | 410.00 us | 105.00 us | 109.00 us | -144.00 us | 590.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 67.31% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.19 ms | ccl_bound | 982.00 us | 1.46 ms | 748.00 us | -194.00 us | 118.00 us | -112.00 us | 252.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.34% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.08 ms | ccl_bound | 993.00 us | 1.46 ms | 622.00 us | -75.00 us | 107.00 us | -110.00 us | 378.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.52% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.89 ms | on_target | 989.00 us | 1.43 ms | 473.00 us | 111.00 us | 111.00 us | -76.00 us | 527.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.39% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 3.11 ms | mixed | 1.11 ms | 1.46 ms | 542.00 us | -113.00 us | -11.00 us | -109.00 us | 458.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 78.04% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.37 ms | ccl_bound | 995.00 us | 1.63 ms | 745.00 us | -370.00 us | 105.00 us | -279.00 us | 255.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 83.62% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.39 ms | mixed | 984.00 us | 1.39 ms | 1.02 ms | -390.00 us | 116.00 us | -37.00 us | -18.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.92% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.04 ms | ccl_bound | 1.04 ms | 1.38 ms | 624.00 us | -44.00 us | 61.00 us | -29.00 us | 376.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.20% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.81 ms | on_target | 1.08 ms | 1.39 ms | 334.00 us | 193.00 us | 19.00 us | -42.00 us | 666.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 85.92% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.13 ms | ccl_bound | 1.01 ms | 1.36 ms | 756.00 us | -132.00 us | 88.00 us | -13.00 us | 244.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 81.87% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.20 ms | ccl_bound | 1.04 ms | 1.36 ms | 798.00 us | -201.00 us | 59.00 us | -12.00 us | 202.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 64.78% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 3.44 ms | mixed | 1.53 ms | 1.36 ms | 545.00 us | -438.00 us | -429.00 us | -12.00 us | 455.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 68.44% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.94 ms | on_target | 987.00 us | 1.39 ms | 568.00 us | 55.00 us | 113.00 us | -39.00 us | 432.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.24% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.28 ms | ccl_bound | 996.00 us | 1.35 ms | 929.00 us | -276.00 us | 104.00 us | -1.00 us | 71.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.16% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 982.00 us | 1.33 ms | 938.00 us | -251.00 us | 118.00 us | 19.00 us | 62.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 55.54% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.96 ms | on_target | 1.05 ms | 1.33 ms | 573.00 us | 36.00 us | 45.00 us | 15.00 us | 427.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.16% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.85 ms | on_target | 1.00 ms | 1.31 ms | 531.00 us | 154.00 us | 96.00 us | 40.00 us | 469.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.38% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.98 ms | on_target | 1.05 ms | 1.33 ms | 597.00 us | 22.00 us | 46.00 us | 24.00 us | 403.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.09% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.86 ms | on_target | 988.00 us | 1.29 ms | 589.00 us | 136.00 us | 112.00 us | 63.00 us | 411.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 70.62% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

