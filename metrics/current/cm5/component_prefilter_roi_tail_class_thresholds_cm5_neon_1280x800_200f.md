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
| estimated_total | 2.83 ms | 2.78 ms | 3.44 ms | 4.82 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 993.87 us | 1.08 ms | 1.55 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.17 ms | 1.14 ms | 1.42 ms | 1.92 ms |
| run_length_ccl_scan | 1.14 ms | 1.12 ms | 1.39 ms | 1.88 ms |
| run_length_ccl_finalize | 26.52 us | 25.83 us | 36.09 us | 44.04 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.52 us | 25.83 us | 36.09 us | 44.04 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 645.17 us | 617.96 us | 1.13 ms | 2.16 ms |
| roi_decode | 10.57 us | 9.91 us | 20.41 us | 42.30 us |
| roi_prefilter_candidate_decode_total | 656.30 us | 628.35 us | 1.14 ms | 2.18 ms |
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
| > 2.50 ms | 169 |
| > 3.00 ms | 44 |
| > 3.50 ms | 7 |
| > 4.00 ms | 1 |
| real max | 4.82 ms |
| diagnostic max without single slowest frame | 3.99 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 4 |
| ccl_bound | 11 |
| roi_bound | 9 |
| mixed | 5 |
| aggregate_under_stage_targets | 15 |
| total | 44 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 4 |
| ccl | 11 |
| roi | 9 |
| mask+ccl | 1 |
| mask+roi | 1 |
| ccl+roi | 3 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 15 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 44 |
| avg_zero_quad_area_share | 74.82% |
| avg_zero_quad_time_share | 70.20% |
| frames_zero_quad_area_ge_75pct | 25 |
| frames_zero_quad_time_ge_75pct | 19 |
| avg_zero_quad_rois | 7.20 |

- ROI tail class thresholds: `high_zero_quad` means zero-quad ROI time >= 75%; `large_area` means merged ROI area >= 40,000 px.

| ROI Tail Class | Over-3ms Frames |
| --- | ---: |
| high_zero_quad | 17 |
| large_area | 4 |
| mixed_high_zero_quad_large_area | 2 |
| mixed_or_moderate | 21 |

| ROI Tail Class | mask_bound | ccl_bound | roi_bound | mixed | aggregate_under_stage_targets |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 2 | 5 | 2 | 4 | 4 |
| large_area | 0 | 1 | 2 | 0 | 1 |
| mixed_high_zero_quad_large_area | 0 | 0 | 1 | 0 | 1 |
| mixed_or_moderate | 2 | 5 | 4 | 1 | 9 |

| ROI Tail Class | Frames | Avg Total | Avg Mask | Avg CCL | Avg ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 17 | 3.36 ms | 1.06 ms | 1.36 ms | 945.00 us |
| large_area | 4 | 3.33 ms | 1.01 ms | 1.25 ms | 1.07 ms |
| mixed_high_zero_quad_large_area | 2 | 3.51 ms | 1.03 ms | 1.19 ms | 1.29 ms |
| mixed_or_moderate | 21 | 3.22 ms | 1.06 ms | 1.26 ms | 899.00 us |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 4 | 8.75 | 21668.50 | 25207 | 11 | 7.25 | 83.61% | 75.96% | 87.66% | 44 | 2 |
| ccl_bound | 11 | 8.91 | 22062.91 | 44015 | 124 | 6.36 | 70.47% | 66.25% | 87.46% | 30 | 5 |
| roi_bound | 9 | 10.22 | 39122.44 | 57681 | 121 | 7.56 | 68.03% | 65.79% | 85.44% | 3 | 3 |
| mixed | 5 | 10.60 | 27405.80 | 35425 | 13 | 8.80 | 88.51% | 79.93% | 89.41% | 49 | 4 |
| aggregate_under_stage_targets | 15 | 9.67 | 27683.27 | 43921 | 130 | 7.07 | 75.16% | 70.96% | 91.37% | 43 | 5 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound max_area | mixed_or_moderate | 11 | 3.56 ms | 1.55 ms | 1.15 ms | 861.00 us | 17709 | 20.90% | 76.00% | 3.08% | 9 | 25207 | 9 | 25207 | 6720 | 7 | 69.29% | 66.43% | 3123 |
| mask_bound max_zero_quad_time | high_zero_quad | 44 | 3.04 ms | 1.13 ms | 1.21 ms | 697.00 us | 18720 | 25.73% | 71.81% | 2.45% | 7 | 18036 | 7 | 18036 | 4794 | 7 | 100.00% | 87.66% | 4328 |
| ccl_bound max_area | large_area | 124 | 3.30 ms | 988.00 us | 1.35 ms | 961.00 us | 20882 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 2 | 11.90% | 18.83% | 6118 |
| ccl_bound max_zero_quad_time | high_zero_quad | 30 | 3.20 ms | 1.02 ms | 1.42 ms | 750.00 us | 22296 | 30.74% | 66.91% | 2.34% | 8 | 17452 | 8 | 17452 | 3420 | 8 | 100.00% | 87.46% | 6244 |
| roi_bound max_area | large_area | 121 | 3.51 ms | 989.00 us | 1.33 ms | 1.19 ms | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 6 | 88.21% | 72.32% | 5549 |
| roi_bound max_zero_quad_time | mixed_high_zero_quad_large_area | 3 | 3.73 ms | 1.01 ms | 1.10 ms | 1.61 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.44% | 2748 |
| mixed max_area | mixed_or_moderate | 13 | 3.56 ms | 1.36 ms | 1.07 ms | 1.13 ms | 16921 | 20.46% | 76.92% | 2.61% | 9 | 35425 | 9 | 35425 | 11934 | 7 | 77.38% | 66.34% | 2970 |
| mixed max_zero_quad_time | high_zero_quad | 49 | 4.82 ms | 991.00 us | 1.66 ms | 2.16 ms | 20388 | 28.40% | 69.14% | 2.44% | 11 | 30573 | 11 | 30573 | 5056 | 9 | 91.53% | 89.41% | 5247 |
| aggregate_under_stage_targets max_area | large_area | 130 | 3.02 ms | 998.00 us | 1.08 ms | 937.00 us | 15991 | 27.62% | 68.76% | 3.61% | 9 | 43921 | 9 | 43921 | 26565 | 6 | 81.18% | 65.52% | 3807 |
| aggregate_under_stage_targets max_zero_quad_time | high_zero_quad | 43 | 3.19 ms | 1.02 ms | 1.20 ms | 974.00 us | 18528 | 26.10% | 71.29% | 2.59% | 5 | 11738 | 5 | 11738 | 4692 | 4 | 91.05% | 91.37% | 4305 |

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
| total | 49 | 4.82 ms | 991.00 us | 1.66 ms | 2.16 ms | 20388 | 28.40% | 69.14% | 2.44% | 11 | 30573 | 11 | 30573 | 5056 | 9 | 91.53% | 89.41% | 5247 |
| ccl | 27 | 3.99 ms | 992.00 us | 1.92 ms | 1.07 ms | 22255 | 29.43% | 68.13% | 2.43% | 14 | 28606 | 14 | 28606 | 3306 | 12 | 91.03% | 79.29% | 5958 |
| roi | 49 | 4.82 ms | 991.00 us | 1.66 ms | 2.16 ms | 20388 | 28.40% | 69.14% | 2.44% | 11 | 30573 | 11 | 30573 | 5056 | 9 | 91.53% | 89.41% | 5247 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 49 | 4.82 ms | 1.66 ms | 2.16 ms | 20388 | 5792 | 14098 | 498 | 28.40% | 69.14% | 2.44% | 11 | 30573 | 11 | 30573 | 5056 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 27 | 3.99 ms | 1.92 ms | 1.07 ms | 22255 | 6550 | 15164 | 541 | 29.43% | 68.13% | 2.43% | 14 | 28606 | 14 | 28606 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 49 | 4.82 ms | 1.66 ms | 2.16 ms | 20388 | 5792 | 14098 | 498 | 28.40% | 69.14% | 2.44% | 11 | 30573 | 11 | 30573 | 5056 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 49 | 4.82 ms | 991.00 us | 1.66 ms | 2.16 ms | 11 | 30573 | 11 | 30573 | 2779 | 5056 | 9 | 91.53% | 89.41% | 2 | 5247 | 20388 | 28.40% | 69.14% | 2.44% |
| 3 | 3.73 ms | 1.01 ms | 1.10 ms | 1.61 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.44% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 97 | 3.20 ms | 985.00 us | 978.00 us | 1.24 ms | 9 | 21375 | 9 | 21375 | 2375 | 2968 | 7 | 72.72% | 83.57% | 2 | 3542 | 14285 | 27.93% | 69.10% | 2.96% |
| 161 | 3.37 ms | 979.00 us | 1.15 ms | 1.23 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 41.23% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.23 ms | 985.00 us | 1.04 ms | 1.20 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 76.35% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |


## Worst ROI Frame Area Breakdown

- frame: 49
- roi_time: 2.16 ms
- merged_rois: 11
- merged_roi_area: 30573
- largest_roi_area: 5056

| Rank | ROI Area | Share |
| ---: | ---: | ---: |
| 1 | 5056 | 16.53% |
| 2 | 4947 | 16.18% |
| 3 | 4794 | 15.68% |
| 4 | 2784 | 9.10% |
| 5 | 2368 | 7.74% |
| 6 | 2160 | 7.06% |
| 7 | 2156 | 7.05% |
| 8 | 2100 | 6.86% |


## Worst ROI Frame Timing Breakdown

- frame: 49
- roi_time: 2.16 ms
- merged_rois: 11
- merged_roi_area: 30573

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 1.10 ms | 2156 | 566 | 26.25% | 96 | 542 | 2 | 26 | 0 | 50.83% | 7.05% |
| 2 | 151.00 us | 5056 | 901 | 17.82% | 218 | 1026 | 0 | 64 | 0 | 6.97% | 16.53% |
| 3 | 149.00 us | 4947 | 940 | 19.00% | 264 | 967 | 0 | 97 | 0 | 6.88% | 16.18% |
| 4 | 129.00 us | 4794 | 997 | 20.79% | 170 | 887 | 0 | 47 | 0 | 5.96% | 15.68% |
| 5 | 96.00 us | 2784 | 558 | 20.04% | 183 | 693 | 0 | 58 | 0 | 4.43% | 9.10% |
| 6 | 90.00 us | 2160 | 531 | 24.58% | 105 | 524 | 2 | 28 | 0 | 4.15% | 7.06% |
| 7 | 88.00 us | 2368 | 610 | 25.76% | 174 | 660 | 0 | 74 | 0 | 4.06% | 7.74% |
| 8 | 71.00 us | 2100 | 408 | 19.42% | 121 | 454 | 2 | 58 | 0 | 3.28% | 6.86% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 74.24 ms | 81.91% | 367 | 16.40 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 90.64 ms | 66.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.55 ms | 63.96% | 72 | 5.95 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 16.50 ms | 123.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.42 ms | 70.99% | 2 | 987.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.40 ms | 425.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 1.10 ms | 2156 | 566 | 26.25% | 96 | 542 | 2 | 26 | 1.26% | 1.26% |
| 2 | 671.00 us | 4692 | 901 | 19.20% | 246 | 915 | 1 | 101 | 0.76% | 2.03% |
| 3 | 577.00 us | 2262 | 451 | 19.93% | 53 | 394 | 2 | 27 | 0.66% | 2.69% |
| 4 | 542.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.62% | 3.31% |
| 5 | 435.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.49% | 3.81% |
| 6 | 429.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 4.30% |
| 7 | 394.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.45% | 4.75% |
| 8 | 363.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.41% | 5.17% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 49 | 4.82 ms | 2.16 ms | 1.94 ms | 89.41% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 2 | 3 | 3.73 ms | 1.61 ms | 1.38 ms | 85.44% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 3 | 97 | 3.20 ms | 1.24 ms | 1.03 ms | 83.57% | 15545 | 72.72% | 7 | 9 | 21375 | 2 |
| 4 | 38 | 3.91 ms | 1.18 ms | 996.00 us | 84.26% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 5 | 199 | 3.23 ms | 1.20 ms | 917.00 us | 76.35% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 6 | 43 | 3.19 ms | 974.00 us | 890.00 us | 91.37% | 10688 | 91.05% | 4 | 5 | 11738 | 1 |
| 7 | 117 | 3.48 ms | 1.20 ms | 886.00 us | 74.08% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 8 | 121 | 3.51 ms | 1.19 ms | 857.00 us | 72.32% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 27 | 3.99 ms | 1.07 ms | 850.00 us | 79.29% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 10 | 20 | 3.35 ms | 1.14 ms | 835.00 us | 73.24% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 11 | 116 | 3.29 ms | 961.00 us | 807.00 us | 83.97% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 12 | 163 | 3.04 ms | 944.00 us | 774.00 us | 81.99% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 49 | 1.94 ms | 9 | 27985 | 6 | 3 | 0 | small |
| 2 | 3 | 1.38 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 3 | 97 | 1.03 ms | 7 | 15545 | 7 | 0 | 0 | small |
| 4 | 38 | 996.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 5 | 199 | 917.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 6 | 43 | 890.00 us | 4 | 10688 | 3 | 1 | 0 | small |
| 7 | 117 | 886.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 8 | 121 | 857.00 us | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.73 ms | 216.00 us | 84.00 us | 508.00 us |
| 4-7 | 125 | 672 | 1751330 | 55.35 ms | 442.00 us | 82.00 us | 1.03 ms |
| 8-11 | 29 | 259 | 639834 | 21.28 ms | 733.00 us | 82.00 us | 1.94 ms |
| 12+ | 1 | 12 | 26041 | 850.00 us | 850.00 us | 70.00 us | 850.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 40.40 us | 36.00 us | 71.00 us | 252.00 us | 42.74 ms |
| background_clear | 1 ns | 0 ns | 0 ns | 2.00 us | 2.00 us |
| background_scan | 40.04 us | 36.00 us | 71.00 us | 251.00 us | 42.36 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 35.32 us | 31.00 us | 55.00 us | 1.05 ms | 37.37 ms |
| quad_filter | 2.98 us | 3.00 us | 5.00 us | 15.00 us | 3.15 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2370 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 45 | 3.40 ms | 396.00 us | 1.08 ms | 1.33 ms | 981.00 us | 19.00 us | 18.00 us | 19.00 us | 19890 | 11 | 24303 |
| 116 | 3.29 ms | 290.00 us | 1.06 ms | 1.27 ms | 961.00 us | 43.00 us | 79.00 us | 39.00 us | 18987 | 6 | 40701 |
| 43 | 3.19 ms | 191.00 us | 1.02 ms | 1.20 ms | 974.00 us | 81.00 us | 153.00 us | 26.00 us | 18528 | 5 | 11738 |
| 168 | 3.18 ms | 176.00 us | 985.00 us | 1.31 ms | 875.00 us | 115.00 us | 35.00 us | 125.00 us | 20310 | 10 | 25278 |
| 171 | 3.15 ms | 146.00 us | 1.00 ms | 1.28 ms | 863.00 us | 98.00 us | 71.00 us | 137.00 us | 19474 | 9 | 23900 |
| 155 | 3.13 ms | 128.00 us | 1.03 ms | 1.24 ms | 858.00 us | 72.00 us | 108.00 us | 142.00 us | 18632 | 10 | 27279 |
| 10 | 3.13 ms | 126.00 us | 1.01 ms | 1.12 ms | 987.00 us | 87.00 us | 225.00 us | 13.00 us | 17833 | 9 | 24033 |
| 157 | 3.07 ms | 72.00 us | 990.00 us | 1.14 ms | 944.00 us | 110.00 us | 212.00 us | 56.00 us | 16723 | 12 | 34474 |
| 163 | 3.04 ms | 40.00 us | 991.00 us | 1.10 ms | 944.00 us | 109.00 us | 246.00 us | 56.00 us | 16354 | 10 | 28709 |
| 167 | 3.04 ms | 39.00 us | 985.00 us | 1.21 ms | 839.00 us | 115.00 us | 137.00 us | 161.00 us | 18612 | 11 | 23963 |
| 159 | 3.04 ms | 36.00 us | 1.00 ms | 1.16 ms | 878.00 us | 100.00 us | 193.00 us | 122.00 us | 17262 | 12 | 26828 |
| 19 | 3.02 ms | 25.00 us | 993.00 us | 1.21 ms | 824.00 us | 107.00 us | 144.00 us | 176.00 us | 19270 | 9 | 26825 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 2 | 300.14 | 1817 |
| mask_excess_over_stage_target_us | 0 | 36.02 | 447 |
| ccl_excess_over_stage_target_us | 0 | 53.34 | 573 |
| roi_excess_over_stage_target_us | 0 | 77.84 | 1164 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 11 |
| ccl | 16 |
| roi | 17 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 49 | 4.82 ms | mixed | 991.00 us | 1.66 ms | 2.16 ms | -1.82 ms | 109.00 us | -310.00 us | -1.16 ms | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 89.41% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 3.99 ms | mixed | 992.00 us | 1.92 ms | 1.07 ms | -987.00 us | 108.00 us | -573.00 us | -72.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 79.29% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 38 | 3.91 ms | mixed | 992.00 us | 1.73 ms | 1.18 ms | -909.00 us | 108.00 us | -384.00 us | -182.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.26% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.73 ms | roi_bound | 1.01 ms | 1.10 ms | 1.61 ms | -725.00 us | 91.00 us | 250.00 us | -615.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.44% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 13 | 3.56 ms | mixed | 1.36 ms | 1.07 ms | 1.13 ms | -561.00 us | -256.00 us | 276.00 us | -129.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.34% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 11 | 3.56 ms | mask_bound | 1.55 ms | 1.15 ms | 861.00 us | -558.00 us | -447.00 us | 201.00 us | 139.00 us | 3123 | 9 | 9 | 25207 | 7 | 69.29% | 66.43% | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 121 | 3.51 ms | roi_bound | 989.00 us | 1.33 ms | 1.19 ms | -509.00 us | 111.00 us | 16.00 us | -185.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.32% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 117 | 3.48 ms | roi_bound | 1.06 ms | 1.23 ms | 1.20 ms | -484.00 us | 39.00 us | 124.00 us | -196.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 74.08% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 29 | 3.45 ms | mixed | 1.45 ms | 1.48 ms | 520.00 us | -451.00 us | -353.00 us | -127.00 us | 480.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 80.38% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 62 | 3.44 ms | mask_bound | 1.43 ms | 1.20 ms | 811.00 us | -442.00 us | -334.00 us | 154.00 us | 189.00 us | 4471 | 10 | 10 | 21487 | 8 | 83.77% | 75.95% | 2 | 2 | 17764 | 4928 | 12400 | 436 | 16959 | 13341 | 13341 | 0 | 0 | 505 | 457 |
| 45 | 3.40 ms | aggregate_under_stage_targets | 1.08 ms | 1.33 ms | 981.00 us | -396.00 us | 19.00 us | 18.00 us | 19.00 us | 4728 | 11 | 11 | 24303 | 8 | 84.24% | 71.76% | 3 | 1 | 19890 | 5250 | 14131 | 509 | 19074 | 15215 | 15215 | 0 | 0 | 575 | 522 |
| 169 | 3.38 ms | ccl_bound | 1.04 ms | 1.36 ms | 976.00 us | -383.00 us | 58.00 us | -14.00 us | 24.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.06% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 161 | 3.37 ms | roi_bound | 979.00 us | 1.15 ms | 1.23 ms | -366.00 us | 121.00 us | 196.00 us | -232.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.23% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 3.35 ms | roi_bound | 983.00 us | 1.23 ms | 1.14 ms | -353.00 us | 117.00 us | 120.00 us | -140.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.24% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 28 | 3.33 ms | ccl_bound | 1.04 ms | 1.51 ms | 777.00 us | -327.00 us | 64.00 us | -163.00 us | 223.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 79.53% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 60 | 3.31 ms | ccl_bound | 990.00 us | 1.76 ms | 553.00 us | -308.00 us | 110.00 us | -413.00 us | 447.00 us | 4761 | 6 | 6 | 15492 | 4 | 78.01% | 72.15% | 2 | 0 | 18562 | 5319 | 12719 | 524 | 17750 | 13844 | 13844 | 0 | 0 | 601 | 558 |
| 124 | 3.30 ms | ccl_bound | 988.00 us | 1.35 ms | 961.00 us | -301.00 us | 112.00 us | -1.00 us | 39.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.83% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 116 | 3.29 ms | aggregate_under_stage_targets | 1.06 ms | 1.27 ms | 961.00 us | -290.00 us | 43.00 us | 79.00 us | 39.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 83.97% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 3.29 ms | roi_bound | 1.04 ms | 1.24 ms | 1.01 ms | -288.00 us | 60.00 us | 114.00 us | -11.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 67.45% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 0 | 3.27 ms | mask_bound | 1.26 ms | 1.21 ms | 791.00 us | -272.00 us | -165.00 us | 136.00 us | 209.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.83% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 11 | 3.56 ms | mask_bound | 1.55 ms | 1.15 ms | 861.00 us | -558.00 us | -447.00 us | 201.00 us | 139.00 us | 3123 | 9 | 9 | 25207 | 7 | 69.29% | 66.43% | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 29 | 3.45 ms | mixed | 1.45 ms | 1.48 ms | 520.00 us | -451.00 us | -353.00 us | -127.00 us | 480.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 80.38% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 62 | 3.44 ms | mask_bound | 1.43 ms | 1.20 ms | 811.00 us | -442.00 us | -334.00 us | 154.00 us | 189.00 us | 4471 | 10 | 10 | 21487 | 8 | 83.77% | 75.95% | 2 | 2 | 17764 | 4928 | 12400 | 436 | 16959 | 13341 | 13341 | 0 | 0 | 505 | 457 |
| 13 | 3.56 ms | mixed | 1.36 ms | 1.07 ms | 1.13 ms | -561.00 us | -256.00 us | 276.00 us | -129.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.34% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 0 | 3.27 ms | mask_bound | 1.26 ms | 1.21 ms | 791.00 us | -272.00 us | -165.00 us | 136.00 us | 209.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.83% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 135 | 2.78 ms | on_target | 1.24 ms | 1.03 ms | 507.00 us | 220.00 us | -141.00 us | 319.00 us | 493.00 us | 2737 | 7 | 7 | 17825 | 5 | 61.20% | 63.11% | 2 | 2 | 13723 | 3263 | 9954 | 506 | 12925 | 11056 | 11056 | 0 | 0 | 596 | 526 |
| 44 | 3.04 ms | mask_bound | 1.13 ms | 1.21 ms | 697.00 us | -39.00 us | -30.00 us | 139.00 us | 303.00 us | 4328 | 7 | 7 | 18036 | 7 | 100.00% | 87.66% | 0 | 0 | 18720 | 4818 | 13443 | 459 | 17903 | 14431 | 14431 | 0 | 0 | 529 | 490 |
| 99 | 2.66 ms | on_target | 1.11 ms | 926.00 us | 623.00 us | 337.00 us | -12.00 us | 424.00 us | 377.00 us | 2946 | 8 | 8 | 17940 | 6 | 67.19% | 67.41% | 2 | 2 | 13195 | 3383 | 9398 | 414 | 12393 | 10290 | 10290 | 0 | 0 | 478 | 437 |
| 45 | 3.40 ms | aggregate_under_stage_targets | 1.08 ms | 1.33 ms | 981.00 us | -396.00 us | 19.00 us | 18.00 us | 19.00 us | 4728 | 11 | 11 | 24303 | 8 | 84.24% | 71.76% | 3 | 1 | 19890 | 5250 | 14131 | 509 | 19074 | 15215 | 15215 | 0 | 0 | 575 | 522 |
| 98 | 2.44 ms | on_target | 1.08 ms | 956.00 us | 407.00 us | 556.00 us | 20.00 us | 394.00 us | 593.00 us | 3295 | 6 | 6 | 14131 | 4 | 59.50% | 60.68% | 2 | 2 | 13814 | 3707 | 9708 | 399 | 12999 | 10563 | 10563 | 0 | 0 | 456 | 412 |
| 133 | 2.53 ms | on_target | 1.07 ms | 954.00 us | 505.00 us | 468.00 us | 28.00 us | 396.00 us | 495.00 us | 2872 | 6 | 6 | 16734 | 4 | 59.42% | 64.75% | 2 | 2 | 13652 | 3371 | 9788 | 493 | 12862 | 10845 | 10845 | 0 | 0 | 564 | 499 |
| 152 | 2.83 ms | on_target | 1.07 ms | 1.05 ms | 701.00 us | 173.00 us | 28.00 us | 298.00 us | 299.00 us | 3552 | 8 | 8 | 21858 | 6 | 69.74% | 66.90% | 2 | 1 | 15529 | 4067 | 10974 | 488 | 14709 | 12038 | 12038 | 0 | 0 | 576 | 515 |
| 14 | 2.95 ms | on_target | 1.07 ms | 1.05 ms | 828.00 us | 53.00 us | 29.00 us | 303.00 us | 172.00 us | 2919 | 9 | 9 | 26186 | 8 | 77.14% | 74.87% | 1 | 0 | 16538 | 3396 | 12706 | 436 | 15723 | 13676 | 13676 | 0 | 0 | 534 | 477 |
| 4 | 2.74 ms | on_target | 1.06 ms | 1.09 ms | 586.00 us | 263.00 us | 37.00 us | 263.00 us | 414.00 us | 2664 | 8 | 8 | 15958 | 6 | 88.60% | 80.20% | 2 | 0 | 17673 | 3174 | 14009 | 490 | 16826 | 15081 | 15081 | 0 | 0 | 582 | 510 |
| 117 | 3.48 ms | roi_bound | 1.06 ms | 1.23 ms | 1.20 ms | -484.00 us | 39.00 us | 124.00 us | -196.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 74.08% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 170 | 3.08 ms | ccl_bound | 1.06 ms | 1.37 ms | 652.00 us | -79.00 us | 41.00 us | -17.00 us | 348.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 52.14% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 116 | 3.29 ms | aggregate_under_stage_targets | 1.06 ms | 1.27 ms | 961.00 us | -290.00 us | 43.00 us | 79.00 us | 39.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 83.97% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 12 | 2.79 ms | on_target | 1.05 ms | 1.08 ms | 656.00 us | 208.00 us | 46.00 us | 270.00 us | 344.00 us | 2932 | 7 | 7 | 19821 | 5 | 62.36% | 64.48% | 2 | 1 | 17044 | 3429 | 13182 | 433 | 16206 | 14158 | 14158 | 0 | 0 | 543 | 497 |
| 122 | 2.83 ms | on_target | 1.05 ms | 1.34 ms | 438.00 us | 173.00 us | 47.00 us | 14.00 us | 562.00 us | 5562 | 6 | 6 | 15110 | 2 | 29.66% | 33.33% | 4 | 1 | 19895 | 6059 | 13343 | 493 | 19077 | 14381 | 14381 | 0 | 0 | 545 | 497 |
| 61 | 2.91 ms | on_target | 1.04 ms | 1.20 ms | 661.00 us | 92.00 us | 56.00 us | 148.00 us | 339.00 us | 4614 | 7 | 7 | 17614 | 5 | 80.68% | 70.19% | 2 | 1 | 18053 | 5138 | 12427 | 488 | 17245 | 13484 | 13484 | 0 | 0 | 569 | 524 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 27 | 3.99 ms | mixed | 992.00 us | 1.92 ms | 1.07 ms | -987.00 us | 108.00 us | -573.00 us | -72.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 79.29% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 60 | 3.31 ms | ccl_bound | 990.00 us | 1.76 ms | 553.00 us | -308.00 us | 110.00 us | -413.00 us | 447.00 us | 4761 | 6 | 6 | 15492 | 4 | 78.01% | 72.15% | 2 | 0 | 18562 | 5319 | 12719 | 524 | 17750 | 13844 | 13844 | 0 | 0 | 601 | 558 |
| 38 | 3.91 ms | mixed | 992.00 us | 1.73 ms | 1.18 ms | -909.00 us | 108.00 us | -384.00 us | -182.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.26% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 49 | 4.82 ms | mixed | 991.00 us | 1.66 ms | 2.16 ms | -1.82 ms | 109.00 us | -310.00 us | -1.16 ms | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 89.41% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 39 | 2.93 ms | on_target | 992.00 us | 1.52 ms | 417.00 us | 70.00 us | 108.00 us | -169.00 us | 583.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.90% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.33 ms | ccl_bound | 1.04 ms | 1.51 ms | 777.00 us | -327.00 us | 64.00 us | -163.00 us | 223.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 79.53% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 3.45 ms | mixed | 1.45 ms | 1.48 ms | 520.00 us | -451.00 us | -353.00 us | -127.00 us | 480.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 80.38% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.11 ms | ccl_bound | 1.00 ms | 1.48 ms | 628.00 us | -109.00 us | 97.00 us | -127.00 us | 372.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.75% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.97 ms | on_target | 999.00 us | 1.45 ms | 529.00 us | 26.00 us | 101.00 us | -95.00 us | 471.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 79.96% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.20 ms | ccl_bound | 1.02 ms | 1.42 ms | 750.00 us | -196.00 us | 79.00 us | -74.00 us | 250.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 87.46% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 32 | 2.73 ms | on_target | 1.00 ms | 1.40 ms | 325.00 us | 270.00 us | 100.00 us | -54.00 us | 675.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.38% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 40 | 2.98 ms | on_target | 1.00 ms | 1.40 ms | 576.00 us | 22.00 us | 99.00 us | -50.00 us | 424.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.79% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 36 | 3.16 ms | ccl_bound | 997.00 us | 1.40 ms | 764.00 us | -159.00 us | 103.00 us | -47.00 us | 236.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.32% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 35 | 3.02 ms | ccl_bound | 1.00 ms | 1.39 ms | 626.00 us | -24.00 us | 97.00 us | -44.00 us | 374.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.75% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 123 | 3.00 ms | ccl_bound | 1.04 ms | 1.38 ms | 585.00 us | -2.00 us | 63.00 us | -28.00 us | 415.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 58.29% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 33 | 2.92 ms | on_target | 1.00 ms | 1.38 ms | 541.00 us | 79.00 us | 98.00 us | -27.00 us | 459.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.68% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 34 | 3.19 ms | ccl_bound | 1.01 ms | 1.38 ms | 797.00 us | -186.00 us | 88.00 us | -25.00 us | 203.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.49% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 170 | 3.08 ms | ccl_bound | 1.06 ms | 1.37 ms | 652.00 us | -79.00 us | 41.00 us | -17.00 us | 348.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 52.14% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 169 | 3.38 ms | ccl_bound | 1.04 ms | 1.36 ms | 976.00 us | -383.00 us | 58.00 us | -14.00 us | 24.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.06% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 124 | 3.30 ms | ccl_bound | 988.00 us | 1.35 ms | 961.00 us | -301.00 us | 112.00 us | -1.00 us | 39.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.83% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 49 | 4.82 ms | mixed | 991.00 us | 1.66 ms | 2.16 ms | -1.82 ms | 109.00 us | -310.00 us | -1.16 ms | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 89.41% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 3 | 3.73 ms | roi_bound | 1.01 ms | 1.10 ms | 1.61 ms | -725.00 us | 91.00 us | 250.00 us | -615.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.44% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 97 | 3.20 ms | roi_bound | 985.00 us | 978.00 us | 1.24 ms | -199.00 us | 115.00 us | 372.00 us | -236.00 us | 3542 | 9 | 9 | 21375 | 7 | 72.72% | 83.57% | 2 | 1 | 14285 | 3991 | 9871 | 423 | 13473 | 10786 | 10786 | 0 | 0 | 492 | 449 |
| 161 | 3.37 ms | roi_bound | 979.00 us | 1.15 ms | 1.23 ms | -366.00 us | 121.00 us | 196.00 us | -232.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.23% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.23 ms | roi_bound | 985.00 us | 1.04 ms | 1.20 ms | -231.00 us | 115.00 us | 306.00 us | -201.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.35% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 117 | 3.48 ms | roi_bound | 1.06 ms | 1.23 ms | 1.20 ms | -484.00 us | 39.00 us | 124.00 us | -196.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 74.08% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 121 | 3.51 ms | roi_bound | 989.00 us | 1.33 ms | 1.19 ms | -509.00 us | 111.00 us | 16.00 us | -185.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.32% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 38 | 3.91 ms | mixed | 992.00 us | 1.73 ms | 1.18 ms | -909.00 us | 108.00 us | -384.00 us | -182.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.26% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 3.35 ms | roi_bound | 983.00 us | 1.23 ms | 1.14 ms | -353.00 us | 117.00 us | 120.00 us | -140.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.24% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 3.56 ms | mixed | 1.36 ms | 1.07 ms | 1.13 ms | -561.00 us | -256.00 us | 276.00 us | -129.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.34% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 27 | 3.99 ms | mixed | 992.00 us | 1.92 ms | 1.07 ms | -987.00 us | 108.00 us | -573.00 us | -72.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 79.29% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 160 | 3.22 ms | roi_bound | 987.00 us | 1.17 ms | 1.06 ms | -222.00 us | 113.00 us | 179.00 us | -62.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.45% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 153 | 3.29 ms | roi_bound | 1.04 ms | 1.24 ms | 1.01 ms | -288.00 us | 60.00 us | 114.00 us | -11.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 67.45% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 150 | 2.98 ms | on_target | 976.00 us | 1.01 ms | 990.00 us | 19.00 us | 124.00 us | 336.00 us | 10.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 75.85% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 10 | 3.13 ms | aggregate_under_stage_targets | 1.01 ms | 1.12 ms | 987.00 us | -126.00 us | 87.00 us | 225.00 us | 13.00 us | 3236 | 9 | 9 | 24033 | 7 | 67.44% | 72.44% | 2 | 0 | 17833 | 3834 | 13444 | 555 | 17012 | 14665 | 14665 | 0 | 0 | 666 | 598 |
| 45 | 3.40 ms | aggregate_under_stage_targets | 1.08 ms | 1.33 ms | 981.00 us | -396.00 us | 19.00 us | 18.00 us | 19.00 us | 4728 | 11 | 11 | 24303 | 8 | 84.24% | 71.76% | 3 | 1 | 19890 | 5250 | 14131 | 509 | 19074 | 15215 | 15215 | 0 | 0 | 575 | 522 |
| 169 | 3.38 ms | ccl_bound | 1.04 ms | 1.36 ms | 976.00 us | -383.00 us | 58.00 us | -14.00 us | 24.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.06% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 43 | 3.19 ms | aggregate_under_stage_targets | 1.02 ms | 1.20 ms | 974.00 us | -191.00 us | 81.00 us | 153.00 us | 26.00 us | 4305 | 5 | 5 | 11738 | 4 | 91.05% | 91.37% | 1 | 0 | 18528 | 4837 | 13210 | 481 | 17697 | 14269 | 14269 | 0 | 0 | 578 | 532 |
| 116 | 3.29 ms | aggregate_under_stage_targets | 1.06 ms | 1.27 ms | 961.00 us | -290.00 us | 43.00 us | 79.00 us | 39.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 83.97% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 124 | 3.30 ms | ccl_bound | 988.00 us | 1.35 ms | 961.00 us | -301.00 us | 112.00 us | -1.00 us | 39.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.83% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.51 ms | roi_bound | 989.00 us | 1.33 ms | 1.19 ms | -509.00 us | 111.00 us | 16.00 us | -185.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 72.32% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.73 ms | roi_bound | 1.01 ms | 1.10 ms | 1.61 ms | -725.00 us | 91.00 us | 250.00 us | -615.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.44% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.48 ms | roi_bound | 1.06 ms | 1.23 ms | 1.20 ms | -484.00 us | 39.00 us | 124.00 us | -196.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 74.08% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.30 ms | ccl_bound | 988.00 us | 1.35 ms | 961.00 us | -301.00 us | 112.00 us | -1.00 us | 39.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.83% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 3.02 ms | aggregate_under_stage_targets | 998.00 us | 1.08 ms | 937.00 us | -16.00 us | 102.00 us | 270.00 us | 63.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 65.52% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.98 ms | on_target | 991.00 us | 1.15 ms | 836.00 us | 21.00 us | 109.00 us | 199.00 us | 164.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 57.53% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.29 ms | aggregate_under_stage_targets | 1.06 ms | 1.27 ms | 961.00 us | -290.00 us | 43.00 us | 79.00 us | 39.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 83.97% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.37 ms | roi_bound | 979.00 us | 1.15 ms | 1.23 ms | -366.00 us | 121.00 us | 196.00 us | -232.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.23% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.82 ms | on_target | 983.00 us | 1.03 ms | 804.00 us | 182.00 us | 117.00 us | 320.00 us | 196.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 63.18% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.23 ms | roi_bound | 985.00 us | 1.04 ms | 1.20 ms | -231.00 us | 115.00 us | 306.00 us | -201.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.35% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.22 ms | roi_bound | 987.00 us | 1.17 ms | 1.06 ms | -222.00 us | 113.00 us | 179.00 us | -62.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.45% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.56 ms | mixed | 1.36 ms | 1.07 ms | 1.13 ms | -561.00 us | -256.00 us | 276.00 us | -129.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.34% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.07 ms | aggregate_under_stage_targets | 990.00 us | 1.14 ms | 944.00 us | -72.00 us | 110.00 us | 212.00 us | 56.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.53% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.35 ms | roi_bound | 983.00 us | 1.23 ms | 1.14 ms | -353.00 us | 117.00 us | 120.00 us | -140.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.24% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 4.82 ms | mixed | 991.00 us | 1.66 ms | 2.16 ms | -1.82 ms | 109.00 us | -310.00 us | -1.16 ms | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 89.41% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.91 ms | mixed | 992.00 us | 1.73 ms | 1.18 ms | -909.00 us | 108.00 us | -384.00 us | -182.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.26% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.91 ms | on_target | 979.00 us | 1.05 ms | 887.00 us | 86.00 us | 121.00 us | 303.00 us | 113.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 86.13% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.98 ms | on_target | 976.00 us | 1.01 ms | 990.00 us | 19.00 us | 124.00 us | 336.00 us | 10.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 75.85% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.78 ms | on_target | 980.00 us | 1.06 ms | 740.00 us | 219.00 us | 120.00 us | 290.00 us | 260.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 52.56% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.38 ms | ccl_bound | 1.04 ms | 1.36 ms | 976.00 us | -383.00 us | 58.00 us | -14.00 us | 24.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.06% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.91 ms | mixed | 992.00 us | 1.73 ms | 1.18 ms | -909.00 us | 108.00 us | -384.00 us | -182.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.26% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.93 ms | on_target | 992.00 us | 1.52 ms | 417.00 us | 70.00 us | 108.00 us | -169.00 us | 583.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.90% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.33 ms | ccl_bound | 1.04 ms | 1.51 ms | 777.00 us | -327.00 us | 64.00 us | -163.00 us | 223.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 79.53% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 3.45 ms | mixed | 1.45 ms | 1.48 ms | 520.00 us | -451.00 us | -353.00 us | -127.00 us | 480.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 80.38% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.11 ms | ccl_bound | 1.00 ms | 1.48 ms | 628.00 us | -109.00 us | 97.00 us | -127.00 us | 372.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.75% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.97 ms | on_target | 999.00 us | 1.45 ms | 529.00 us | 26.00 us | 101.00 us | -95.00 us | 471.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 79.96% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.38 ms | ccl_bound | 1.04 ms | 1.36 ms | 976.00 us | -383.00 us | 58.00 us | -14.00 us | 24.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.06% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.20 ms | ccl_bound | 1.02 ms | 1.42 ms | 750.00 us | -196.00 us | 79.00 us | -74.00 us | 250.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 87.46% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.98 ms | on_target | 1.00 ms | 1.40 ms | 576.00 us | 22.00 us | 99.00 us | -50.00 us | 424.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.79% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.30 ms | ccl_bound | 988.00 us | 1.35 ms | 961.00 us | -301.00 us | 112.00 us | -1.00 us | 39.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.83% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.18 ms | aggregate_under_stage_targets | 985.00 us | 1.31 ms | 875.00 us | -176.00 us | 115.00 us | 35.00 us | 125.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.51% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.73 ms | on_target | 1.00 ms | 1.40 ms | 325.00 us | 270.00 us | 100.00 us | -54.00 us | 675.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.38% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 3.00 ms | ccl_bound | 1.04 ms | 1.38 ms | 585.00 us | -2.00 us | 63.00 us | -28.00 us | 415.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 58.29% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 3.08 ms | ccl_bound | 1.06 ms | 1.37 ms | 652.00 us | -79.00 us | 41.00 us | -17.00 us | 348.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 52.14% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.99 ms | mixed | 992.00 us | 1.92 ms | 1.07 ms | -987.00 us | 108.00 us | -573.00 us | -72.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 79.29% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.16 ms | ccl_bound | 997.00 us | 1.40 ms | 764.00 us | -159.00 us | 103.00 us | -47.00 us | 236.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.32% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.15 ms | aggregate_under_stage_targets | 1.00 ms | 1.28 ms | 863.00 us | -146.00 us | 98.00 us | 71.00 us | 137.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 67.20% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.94 ms | on_target | 988.00 us | 1.35 ms | 602.00 us | 62.00 us | 112.00 us | 2.00 us | 398.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.04% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.02 ms | ccl_bound | 1.00 ms | 1.39 ms | 626.00 us | -24.00 us | 97.00 us | -44.00 us | 374.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.75% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.92 ms | on_target | 1.00 ms | 1.38 ms | 541.00 us | 79.00 us | 98.00 us | -27.00 us | 459.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.68% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.91 ms | mixed | 992.00 us | 1.73 ms | 1.18 ms | -909.00 us | 108.00 us | -384.00 us | -182.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.26% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.93 ms | on_target | 992.00 us | 1.52 ms | 417.00 us | 70.00 us | 108.00 us | -169.00 us | 583.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.90% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.33 ms | ccl_bound | 1.04 ms | 1.51 ms | 777.00 us | -327.00 us | 64.00 us | -163.00 us | 223.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 79.53% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.11 ms | ccl_bound | 1.00 ms | 1.48 ms | 628.00 us | -109.00 us | 97.00 us | -127.00 us | 372.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.75% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 3.45 ms | mixed | 1.45 ms | 1.48 ms | 520.00 us | -451.00 us | -353.00 us | -127.00 us | 480.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 80.38% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.97 ms | on_target | 999.00 us | 1.45 ms | 529.00 us | 26.00 us | 101.00 us | -95.00 us | 471.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 79.96% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.20 ms | ccl_bound | 1.02 ms | 1.42 ms | 750.00 us | -196.00 us | 79.00 us | -74.00 us | 250.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 87.46% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.99 ms | mixed | 992.00 us | 1.92 ms | 1.07 ms | -987.00 us | 108.00 us | -573.00 us | -72.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 79.29% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.02 ms | ccl_bound | 1.00 ms | 1.39 ms | 626.00 us | -24.00 us | 97.00 us | -44.00 us | 374.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.75% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.73 ms | on_target | 1.00 ms | 1.40 ms | 325.00 us | 270.00 us | 100.00 us | -54.00 us | 675.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.38% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.16 ms | ccl_bound | 997.00 us | 1.40 ms | 764.00 us | -159.00 us | 103.00 us | -47.00 us | 236.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.32% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.19 ms | ccl_bound | 1.01 ms | 1.38 ms | 797.00 us | -186.00 us | 88.00 us | -25.00 us | 203.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.49% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.92 ms | on_target | 1.00 ms | 1.38 ms | 541.00 us | 79.00 us | 98.00 us | -27.00 us | 459.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.68% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.98 ms | on_target | 1.00 ms | 1.40 ms | 576.00 us | 22.00 us | 99.00 us | -50.00 us | 424.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 69.79% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.30 ms | ccl_bound | 988.00 us | 1.35 ms | 961.00 us | -301.00 us | 112.00 us | -1.00 us | 39.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.83% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.38 ms | ccl_bound | 1.04 ms | 1.36 ms | 976.00 us | -383.00 us | 58.00 us | -14.00 us | 24.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 57.06% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 3.00 ms | ccl_bound | 1.04 ms | 1.38 ms | 585.00 us | -2.00 us | 63.00 us | -28.00 us | 415.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 58.29% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.88 ms | on_target | 1.03 ms | 1.33 ms | 512.00 us | 121.00 us | 67.00 us | 17.00 us | 488.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 73.43% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.94 ms | on_target | 988.00 us | 1.35 ms | 602.00 us | 62.00 us | 112.00 us | 2.00 us | 398.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.04% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.90 ms | on_target | 985.00 us | 1.32 ms | 602.00 us | 95.00 us | 115.00 us | 33.00 us | 398.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 70.59% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

