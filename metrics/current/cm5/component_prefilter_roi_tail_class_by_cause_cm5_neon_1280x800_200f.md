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
| estimated_total | 2.81 ms | 2.77 ms | 3.29 ms | 5.67 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.02 ms | 1.00 ms | 1.14 ms | 1.51 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.14 ms | 1.12 ms | 1.39 ms | 1.68 ms |
| run_length_ccl_scan | 1.12 ms | 1.09 ms | 1.35 ms | 1.63 ms |
| run_length_ccl_finalize | 26.86 us | 26.50 us | 36.24 us | 43.81 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.86 us | 26.50 us | 36.24 us | 43.81 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 639.14 us | 609.07 us | 1.07 ms | 3.18 ms |
| roi_decode | 10.60 us | 9.59 us | 19.96 us | 65.02 us |
| roi_prefilter_candidate_decode_total | 650.17 us | 616.80 us | 1.08 ms | 3.19 ms |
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
| > 3.00 ms | 45 |
| > 3.50 ms | 3 |
| > 4.00 ms | 1 |
| real max | 5.67 ms |
| diagnostic max without single slowest frame | 3.85 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 8 |
| ccl_bound | 6 |
| roi_bound | 9 |
| mixed | 3 |
| aggregate_under_stage_targets | 19 |
| total | 45 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 8 |
| ccl | 6 |
| roi | 9 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 3 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 19 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 45 |
| avg_zero_quad_area_share | 74.55% |
| avg_zero_quad_time_share | 69.61% |
| frames_zero_quad_area_ge_75pct | 24 |
| frames_zero_quad_time_ge_75pct | 20 |
| avg_zero_quad_rois | 7.09 |

| ROI Tail Class | Over-3ms Frames |
| --- | ---: |
| high_zero_quad | 17 |
| large_area | 4 |
| mixed_high_zero_quad_large_area | 3 |
| mixed_or_moderate | 21 |

| ROI Tail Class | mask_bound | ccl_bound | roi_bound | mixed | aggregate_under_stage_targets |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 2 | 5 | 2 | 3 | 5 |
| large_area | 0 | 0 | 1 | 0 | 3 |
| mixed_high_zero_quad_large_area | 0 | 0 | 2 | 0 | 1 |
| mixed_or_moderate | 6 | 1 | 4 | 0 | 10 |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 8 | 8.12 | 21323.00 | 28866 | 164 | 6.00 | 70.96% | 66.53% | 77.51% | 48 | 2 |
| ccl_bound | 6 | 8.67 | 17964.83 | 22403 | 34 | 7.33 | 88.19% | 79.15% | 89.11% | 30 | 5 |
| roi_bound | 9 | 10.22 | 40895.44 | 57681 | 121 | 7.67 | 71.37% | 66.06% | 85.72% | 3 | 4 |
| mixed | 3 | 12.67 | 26420.67 | 30351 | 38 | 10.67 | 91.01% | 86.84% | 94.45% | 28 | 3 |
| aggregate_under_stage_targets | 19 | 9.68 | 29839.42 | 44015 | 124 | 6.63 | 70.65% | 66.86% | 84.66% | 116 | 6 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound max_area | high_zero_quad | 164 | 3.12 ms | 1.11 ms | 1.09 ms | 914.00 us | 16042 | 29.49% | 67.28% | 3.21% | 11 | 28866 | 11 | 28866 | 6900 | 9 | 81.06% | 75.05% | 4197 |
| mask_bound max_zero_quad_time | high_zero_quad | 48 | 3.11 ms | 1.18 ms | 1.30 ms | 627.00 us | 20139 | 27.90% | 69.68% | 2.41% | 8 | 18476 | 8 | 18476 | 4900 | 6 | 86.20% | 77.51% | 5097 |
| ccl_bound max_area | mixed_or_moderate | 34 | 3.15 ms | 1.00 ms | 1.36 ms | 790.00 us | 21715 | 28.39% | 69.18% | 2.42% | 8 | 22403 | 8 | 22403 | 4980 | 6 | 73.21% | 65.82% | 5598 |
| ccl_bound max_zero_quad_time | high_zero_quad | 30 | 3.19 ms | 1.01 ms | 1.41 ms | 772.00 us | 22296 | 30.74% | 66.91% | 2.34% | 8 | 17452 | 8 | 17452 | 3420 | 8 | 100.00% | 89.11% | 6244 |
| roi_bound max_area | large_area | 121 | 3.42 ms | 996.00 us | 1.28 ms | 1.14 ms | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 6 | 88.21% | 73.39% | 5549 |
| roi_bound max_zero_quad_time | mixed_high_zero_quad_large_area | 3 | 3.71 ms | 1.02 ms | 1.08 ms | 1.60 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.72% | 2748 |
| mixed max_area | high_zero_quad | 38 | 3.85 ms | 993.00 us | 1.68 ms | 1.17 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.49% | 7905 |
| mixed max_zero_quad_time | high_zero_quad | 28 | 5.67 ms | 996.00 us | 1.50 ms | 3.17 ms | 23457 | 31.15% | 66.42% | 2.41% | 11 | 20305 | 11 | 20305 | 3354 | 9 | 88.97% | 94.45% | 6691 |
| aggregate_under_stage_targets max_area | large_area | 124 | 3.29 ms | 1.01 ms | 1.35 ms | 934.00 us | 20882 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 2 | 11.90% | 19.27% | 6118 |
| aggregate_under_stage_targets max_zero_quad_time | mixed_high_zero_quad_large_area | 116 | 3.18 ms | 1.01 ms | 1.23 ms | 939.00 us | 18987 | 29.55% | 67.74% | 2.70% | 6 | 40701 | 6 | 40701 | 28270 | 6 | 100.00% | 84.66% | 5045 |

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
| total | 28 | 5.67 ms | 996.00 us | 1.50 ms | 3.17 ms | 23457 | 31.15% | 66.42% | 2.41% | 11 | 20305 | 11 | 20305 | 3354 | 9 | 88.97% | 94.45% | 6691 |
| ccl | 38 | 3.85 ms | 993.00 us | 1.68 ms | 1.17 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.49% | 7905 |
| roi | 28 | 5.67 ms | 996.00 us | 1.50 ms | 3.17 ms | 23457 | 31.15% | 66.42% | 2.41% | 11 | 20305 | 11 | 20305 | 3354 | 9 | 88.97% | 94.45% | 6691 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 28 | 5.67 ms | 1.50 ms | 3.17 ms | 23457 | 7308 | 15582 | 567 | 31.15% | 66.42% | 2.41% | 11 | 20305 | 11 | 20305 | 3354 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.85 ms | 1.68 ms | 1.17 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 28 | 5.67 ms | 1.50 ms | 3.17 ms | 23457 | 7308 | 15582 | 567 | 31.15% | 66.42% | 2.41% | 11 | 20305 | 11 | 20305 | 3354 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 28 | 5.67 ms | 996.00 us | 1.50 ms | 3.17 ms | 11 | 20305 | 11 | 20305 | 1845 | 3354 | 9 | 88.97% | 94.45% | 2 | 6691 | 23457 | 31.15% | 66.42% | 2.41% |
| 3 | 3.71 ms | 1.02 ms | 1.08 ms | 1.60 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.72% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.38 ms | 992.00 us | 1.14 ms | 1.24 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 40.78% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.23 ms | 990.00 us | 1.03 ms | 1.21 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 75.74% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.29 ms | 1.05 ms | 1.11 ms | 1.13 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 66.75% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 28
- roi_time: 3.17 ms
- merged_rois: 11
- merged_roi_area: 20305
- largest_roi_area: 3354

| Rank | ROI Area | Share |
| ---: | ---: | ---: |
| 1 | 3354 | 16.51% |
| 2 | 2475 | 12.18% |
| 3 | 2414 | 11.88% |
| 4 | 1971 | 9.70% |
| 5 | 1776 | 8.74% |
| 6 | 1677 | 8.25% |
| 7 | 1584 | 7.80% |
| 8 | 1472 | 7.24% |


## Worst ROI Frame Timing Breakdown

- frame: 28
- roi_time: 3.17 ms
- merged_rois: 11
- merged_roi_area: 20305

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 2.43 ms | 2414 | 409 | 16.94% | 69 | 445 | 2 | 32 | 0 | 76.50% | 11.88% |
| 2 | 129.00 us | 3354 | 712 | 21.22% | 150 | 709 | 0 | 39 | 0 | 4.06% | 16.51% |
| 3 | 92.00 us | 2475 | 553 | 22.34% | 174 | 666 | 2 | 53 | 0 | 2.89% | 12.18% |
| 4 | 67.00 us | 1776 | 545 | 30.68% | 146 | 553 | 2 | 35 | 0 | 2.11% | 8.74% |
| 5 | 66.00 us | 1971 | 478 | 24.25% | 103 | 509 | 2 | 25 | 0 | 2.07% | 9.70% |
| 6 | 63.00 us | 1472 | 569 | 38.65% | 113 | 501 | 0 | 32 | 0 | 1.98% | 7.24% |
| 7 | 55.00 us | 1584 | 416 | 26.26% | 98 | 394 | 2 | 31 | 0 | 1.73% | 7.80% |
| 8 | 54.00 us | 1677 | 391 | 23.31% | 94 | 360 | 0 | 43 | 0 | 1.70% | 8.25% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 74.44 ms | 82.06% | 367 | 16.27 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 90.71 ms | 66.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.03 ms | 62.80% | 72 | 5.94 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 15.97 ms | 119.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.33 ms | 70.41% | 2 | 978.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.31 ms | 413.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 2.43 ms | 2414 | 409 | 16.94% | 69 | 445 | 2 | 32 | 2.79% | 2.79% |
| 2 | 485.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.55% | 3.35% |
| 3 | 428.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 3.85% |
| 4 | 426.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.49% | 4.34% |
| 5 | 391.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.45% | 4.79% |
| 6 | 359.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.41% | 5.20% |
| 7 | 344.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.39% | 5.60% |
| 8 | 344.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.39% | 5.99% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 28 | 5.67 ms | 3.17 ms | 3.00 ms | 94.45% | 18067 | 88.97% | 9 | 11 | 20305 | 2 |
| 2 | 3 | 3.71 ms | 1.60 ms | 1.38 ms | 85.72% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 3 | 38 | 3.85 ms | 1.17 ms | 992.00 us | 84.49% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 199 | 3.23 ms | 1.21 ms | 915.00 us | 75.74% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 5 | 49 | 3.39 ms | 1.06 ms | 882.00 us | 82.81% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 6 | 27 | 3.43 ms | 1.03 ms | 842.00 us | 81.58% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 20 | 3.36 ms | 1.13 ms | 834.00 us | 73.74% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 8 | 121 | 3.42 ms | 1.14 ms | 833.00 us | 73.39% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 117 | 3.28 ms | 1.07 ms | 818.00 us | 76.66% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 10 | 116 | 3.18 ms | 939.00 us | 795.00 us | 84.66% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 163 | 3.04 ms | 931.00 us | 766.00 us | 82.27% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 7 | 2.90 ms | 875.00 us | 756.00 us | 86.40% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 28 | 3.00 ms | 9 | 18067 | 9 | 0 | 0 | small |
| 2 | 3 | 1.38 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 3 | 38 | 992.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 199 | 915.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 5 | 49 | 882.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 6 | 27 | 842.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 20 | 834.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 8 | 121 | 833.00 us | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.66 ms | 214.00 us | 84.00 us | 490.00 us |
| 4-7 | 125 | 672 | 1751330 | 53.76 ms | 430.00 us | 79.00 us | 833.00 us |
| 8-11 | 29 | 259 | 639834 | 22.54 ms | 777.00 us | 87.00 us | 3.00 ms |
| 12+ | 1 | 12 | 26041 | 842.00 us | 842.00 us | 70.00 us | 842.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 42.36 us | 36.00 us | 70.00 us | 2.39 ms | 44.81 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 41.98 us | 36.00 us | 70.00 us | 2.38 ms | 44.42 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 32.96 us | 30.00 us | 54.00 us | 226.00 us | 34.87 ms |
| quad_filter | 2.98 us | 3.00 us | 5.00 us | 15.00 us | 3.15 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.1730 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 3.29 ms | 291.00 us | 1.01 ms | 1.35 ms | 934.00 us | 94.00 us | 1.00 us | 66.00 us | 20882 | 8 | 44015 |
| 169 | 3.28 ms | 284.00 us | 1.00 ms | 1.35 ms | 931.00 us | 97.00 us | 1.00 us | 69.00 us | 20835 | 12 | 29067 |
| 116 | 3.18 ms | 180.00 us | 1.01 ms | 1.23 ms | 939.00 us | 86.00 us | 124.00 us | 61.00 us | 18987 | 6 | 40701 |
| 168 | 3.15 ms | 154.00 us | 1.01 ms | 1.32 ms | 822.00 us | 90.00 us | 28.00 us | 178.00 us | 20310 | 10 | 25278 |
| 153 | 3.15 ms | 149.00 us | 994.00 us | 1.21 ms | 946.00 us | 106.00 us | 142.00 us | 54.00 us | 18634 | 11 | 28666 |
| 45 | 3.13 ms | 131.00 us | 999.00 us | 1.28 ms | 855.00 us | 101.00 us | 73.00 us | 145.00 us | 19890 | 11 | 24303 |
| 171 | 3.09 ms | 89.00 us | 994.00 us | 1.27 ms | 821.00 us | 106.00 us | 77.00 us | 179.00 us | 19474 | 9 | 23900 |
| 19 | 3.08 ms | 84.00 us | 1.07 ms | 1.19 ms | 818.00 us | 29.00 us | 157.00 us | 182.00 us | 19270 | 9 | 26825 |
| 155 | 3.08 ms | 79.00 us | 1.01 ms | 1.22 ms | 845.00 us | 86.00 us | 130.00 us | 155.00 us | 18632 | 10 | 27279 |
| 167 | 3.08 ms | 79.00 us | 1.04 ms | 1.21 ms | 830.00 us | 63.00 us | 139.00 us | 170.00 us | 18612 | 11 | 23963 |
| 165 | 3.06 ms | 65.00 us | 1.08 ms | 1.06 ms | 922.00 us | 22.00 us | 285.00 us | 78.00 us | 15847 | 11 | 27423 |
| 126 | 3.06 ms | 63.00 us | 1.06 ms | 1.15 ms | 847.00 us | 35.00 us | 200.00 us | 153.00 us | 17284 | 7 | 42000 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 3 | 240.47 | 2670 |
| mask_excess_over_stage_target_us | 0 | 25.36 | 411 |
| ccl_excess_over_stage_target_us | 0 | 19.67 | 327 |
| roi_excess_over_stage_target_us | 0 | 88.73 | 2175 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 17 |
| ccl | 13 |
| roi | 15 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 28 | 5.67 ms | mixed | 996.00 us | 1.50 ms | 3.17 ms | -2.67 ms | 104.00 us | -148.00 us | -2.17 ms | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 94.45% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 38 | 3.85 ms | mixed | 993.00 us | 1.68 ms | 1.17 ms | -845.00 us | 107.00 us | -327.00 us | -174.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.49% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.71 ms | roi_bound | 1.02 ms | 1.08 ms | 1.60 ms | -711.00 us | 75.00 us | 269.00 us | -604.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.72% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 27 | 3.43 ms | mixed | 992.00 us | 1.41 ms | 1.03 ms | -430.00 us | 108.00 us | -55.00 us | -32.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.58% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 3.42 ms | roi_bound | 996.00 us | 1.28 ms | 1.14 ms | -415.00 us | 104.00 us | 66.00 us | -135.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.39% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 3.39 ms | roi_bound | 1.01 ms | 1.31 ms | 1.06 ms | -387.00 us | 93.00 us | 35.00 us | -65.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 82.81% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 161 | 3.38 ms | roi_bound | 992.00 us | 1.14 ms | 1.24 ms | -379.00 us | 108.00 us | 206.00 us | -243.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 40.78% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 3.36 ms | roi_bound | 1.01 ms | 1.21 ms | 1.13 ms | -357.00 us | 87.00 us | 138.00 us | -131.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.74% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 11 | 3.30 ms | mask_bound | 1.16 ms | 1.14 ms | 990.00 us | -298.00 us | -63.00 us | 206.00 us | 10.00 us | 3123 | 9 | 9 | 25207 | 7 | 69.29% | 59.29% | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 1.01 ms | 1.35 ms | 934.00 us | -291.00 us | 94.00 us | 1.00 us | 66.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.27% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 13 | 3.29 ms | roi_bound | 1.05 ms | 1.11 ms | 1.13 ms | -287.00 us | 51.00 us | 244.00 us | -131.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.75% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 169 | 3.28 ms | aggregate_under_stage_targets | 1.00 ms | 1.35 ms | 931.00 us | -284.00 us | 97.00 us | 1.00 us | 69.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.71% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 117 | 3.28 ms | roi_bound | 1.01 ms | 1.20 ms | 1.07 ms | -280.00 us | 90.00 us | 149.00 us | -67.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.66% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 0 | 3.23 ms | mask_bound | 1.25 ms | 1.19 ms | 787.00 us | -230.00 us | -150.00 us | 158.00 us | 213.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.95% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 199 | 3.23 ms | roi_bound | 990.00 us | 1.03 ms | 1.21 ms | -227.00 us | 110.00 us | 322.00 us | -208.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 75.74% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 30 | 3.19 ms | ccl_bound | 1.01 ms | 1.41 ms | 772.00 us | -193.00 us | 86.00 us | -57.00 us | 228.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 89.11% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 160 | 3.18 ms | roi_bound | 995.00 us | 1.16 ms | 1.03 ms | -183.00 us | 105.00 us | 191.00 us | -28.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.96% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 116 | 3.18 ms | aggregate_under_stage_targets | 1.01 ms | 1.23 ms | 939.00 us | -180.00 us | 86.00 us | 124.00 us | 61.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.66% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 112 | 3.17 ms | mask_bound | 1.16 ms | 1.32 ms | 684.00 us | -170.00 us | -60.00 us | 25.00 us | 316.00 us | 5611 | 5 | 5 | 22176 | 3 | 70.93% | 67.54% | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 168 | 3.15 ms | aggregate_under_stage_targets | 1.01 ms | 1.32 ms | 822.00 us | -154.00 us | 90.00 us | 28.00 us | 178.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.30% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 147 | 3.13 ms | mask_bound | 1.51 ms | 1.06 ms | 556.00 us | -128.00 us | -411.00 us | 290.00 us | 444.00 us | 3855 | 8 | 8 | 18767 | 6 | 63.83% | 63.84% | 2 | 2 | 15472 | 4431 | 10468 | 573 | 14661 | 11696 | 11696 | 0 | 0 | 655 | 576 |
| 67 | 3.05 ms | mask_bound | 1.44 ms | 1.25 ms | 357.00 us | -49.00 us | -339.00 us | 98.00 us | 643.00 us | 5309 | 6 | 6 | 11115 | 3 | 47.60% | 49.01% | 3 | 1 | 18534 | 5748 | 12352 | 434 | 17720 | 13267 | 13267 | 0 | 0 | 481 | 439 |
| 185 | 2.93 ms | on_target | 1.37 ms | 1.06 ms | 497.00 us | 68.00 us | -274.00 us | 290.00 us | 503.00 us | 3672 | 6 | 6 | 16321 | 4 | 48.88% | 57.14% | 2 | 2 | 16358 | 4218 | 11604 | 536 | 15537 | 12770 | 12770 | 0 | 0 | 630 | 546 |
| 87 | 2.64 ms | on_target | 1.32 ms | 945.00 us | 377.00 us | 357.00 us | -219.00 us | 405.00 us | 623.00 us | 3023 | 5 | 5 | 11522 | 4 | 77.43% | 75.06% | 1 | 1 | 13505 | 3449 | 9670 | 386 | 12692 | 10526 | 10526 | 0 | 0 | 470 | 426 |
| 0 | 3.23 ms | mask_bound | 1.25 ms | 1.19 ms | 787.00 us | -230.00 us | -150.00 us | 158.00 us | 213.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 73.95% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 48 | 3.11 ms | mask_bound | 1.18 ms | 1.30 ms | 627.00 us | -106.00 us | -80.00 us | 52.00 us | 373.00 us | 5097 | 8 | 8 | 18476 | 6 | 86.20% | 77.51% | 2 | 1 | 20139 | 5620 | 14033 | 486 | 19331 | 15093 | 15093 | 0 | 0 | 574 | 523 |
| 11 | 3.30 ms | mask_bound | 1.16 ms | 1.14 ms | 990.00 us | -298.00 us | -63.00 us | 206.00 us | 10.00 us | 3123 | 9 | 9 | 25207 | 7 | 69.29% | 59.29% | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 108 | 2.84 ms | on_target | 1.16 ms | 1.11 ms | 565.00 us | 160.00 us | -62.00 us | 237.00 us | 435.00 us | 3930 | 7 | 7 | 18933 | 4 | 50.21% | 53.45% | 3 | 2 | 16881 | 4412 | 12018 | 451 | 16047 | 12990 | 12990 | 0 | 0 | 521 | 482 |
| 112 | 3.17 ms | mask_bound | 1.16 ms | 1.32 ms | 684.00 us | -170.00 us | -60.00 us | 25.00 us | 316.00 us | 5611 | 5 | 5 | 22176 | 3 | 70.93% | 67.54% | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 84 | 2.51 ms | on_target | 1.14 ms | 954.00 us | 411.00 us | 492.00 us | -43.00 us | 396.00 us | 589.00 us | 3447 | 6 | 6 | 12975 | 4 | 62.23% | 66.18% | 2 | 2 | 13697 | 3891 | 9384 | 422 | 12895 | 10305 | 10305 | 0 | 0 | 499 | 444 |
| 10 | 3.08 ms | mask_bound | 1.13 ms | 1.11 ms | 838.00 us | -85.00 us | -31.00 us | 235.00 us | 162.00 us | 3236 | 9 | 9 | 24033 | 7 | 67.44% | 66.10% | 2 | 0 | 17833 | 3834 | 13444 | 555 | 17012 | 14665 | 14665 | 0 | 0 | 666 | 598 |
| 125 | 2.83 ms | on_target | 1.13 ms | 1.21 ms | 491.00 us | 169.00 us | -29.00 us | 140.00 us | 509.00 us | 4891 | 7 | 7 | 16518 | 3 | 41.13% | 43.99% | 4 | 0 | 18036 | 5437 | 12060 | 539 | 17196 | 13207 | 13207 | 0 | 0 | 608 | 546 |
| 127 | 2.59 ms | on_target | 1.12 ms | 1.08 ms | 387.00 us | 409.00 us | -20.00 us | 266.00 us | 613.00 us | 4076 | 5 | 5 | 13080 | 3 | 51.80% | 51.93% | 2 | 1 | 16233 | 4591 | 11156 | 486 | 15398 | 12215 | 12215 | 0 | 0 | 573 | 515 |
| 164 | 3.12 ms | mask_bound | 1.11 ms | 1.09 ms | 914.00 us | -117.00 us | -7.00 us | 256.00 us | 86.00 us | 4197 | 11 | 11 | 28866 | 9 | 81.06% | 75.05% | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |
| 83 | 2.61 ms | on_target | 1.09 ms | 959.00 us | 558.00 us | 390.00 us | 8.00 us | 391.00 us | 442.00 us | 3556 | 8 | 8 | 17041 | 5 | 63.02% | 64.33% | 3 | 2 | 13901 | 3977 | 9527 | 397 | 13100 | 10408 | 10408 | 0 | 0 | 484 | 421 |
| 82 | 2.48 ms | on_target | 1.09 ms | 1.05 ms | 345.00 us | 519.00 us | 11.00 us | 304.00 us | 655.00 us | 4197 | 4 | 4 | 9370 | 3 | 73.85% | 65.79% | 1 | 1 | 15321 | 4623 | 10308 | 390 | 14543 | 11166 | 11166 | 0 | 0 | 468 | 426 |
| 89 | 2.55 ms | on_target | 1.09 ms | 989.00 us | 470.00 us | 453.00 us | 14.00 us | 361.00 us | 530.00 us | 3515 | 6 | 6 | 15225 | 4 | 65.16% | 67.23% | 2 | 2 | 15013 | 3927 | 10704 | 382 | 14207 | 11537 | 11537 | 0 | 0 | 451 | 412 |
| 85 | 2.36 ms | on_target | 1.08 ms | 978.00 us | 306.00 us | 636.00 us | 21.00 us | 372.00 us | 694.00 us | 3379 | 4 | 4 | 9494 | 2 | 47.33% | 57.18% | 2 | 2 | 13842 | 3897 | 9493 | 452 | 13032 | 10497 | 10497 | 0 | 0 | 552 | 518 |
| 165 | 3.06 ms | aggregate_under_stage_targets | 1.08 ms | 1.06 ms | 922.00 us | -65.00 us | 22.00 us | 285.00 us | 78.00 us | 4035 | 11 | 11 | 27423 | 7 | 65.87% | 65.50% | 4 | 2 | 15847 | 4556 | 10787 | 504 | 15028 | 11882 | 11882 | 0 | 0 | 591 | 521 |
| 66 | 2.68 ms | on_target | 1.07 ms | 1.21 ms | 399.00 us | 321.00 us | 28.00 us | 143.00 us | 601.00 us | 5093 | 6 | 6 | 11299 | 4 | 69.86% | 66.16% | 2 | 0 | 18283 | 5530 | 12323 | 430 | 17466 | 13238 | 13238 | 0 | 0 | 485 | 437 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.85 ms | mixed | 993.00 us | 1.68 ms | 1.17 ms | -845.00 us | 107.00 us | -327.00 us | -174.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.49% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.91 ms | on_target | 996.00 us | 1.50 ms | 413.00 us | 91.00 us | 104.00 us | -150.00 us | 587.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 67.07% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 5.67 ms | mixed | 996.00 us | 1.50 ms | 3.17 ms | -2.67 ms | 104.00 us | -148.00 us | -2.17 ms | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 94.45% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 3.06 ms | ccl_bound | 1.04 ms | 1.49 ms | 532.00 us | -65.00 us | 57.00 us | -138.00 us | 468.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.76% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.07 ms | ccl_bound | 991.00 us | 1.46 ms | 625.00 us | -73.00 us | 109.00 us | -107.00 us | 375.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.12% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 3.00 ms | on_target | 1.02 ms | 1.43 ms | 545.00 us | 1.00 us | 75.00 us | -78.00 us | 455.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 81.10% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.19 ms | ccl_bound | 1.01 ms | 1.41 ms | 772.00 us | -193.00 us | 86.00 us | -57.00 us | 228.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 89.11% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.43 ms | mixed | 992.00 us | 1.41 ms | 1.03 ms | -430.00 us | 108.00 us | -55.00 us | -32.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.58% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 40 | 2.96 ms | on_target | 991.00 us | 1.39 ms | 571.00 us | 45.00 us | 109.00 us | -42.00 us | 429.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.40% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 32 | 2.71 ms | on_target | 1.00 ms | 1.39 ms | 322.00 us | 289.00 us | 100.00 us | -37.00 us | 678.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 88.19% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 35 | 3.03 ms | ccl_bound | 1.04 ms | 1.38 ms | 622.00 us | -34.00 us | 64.00 us | -26.00 us | 378.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.93% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 36 | 3.13 ms | ccl_bound | 1.00 ms | 1.37 ms | 759.00 us | -134.00 us | 95.00 us | -20.00 us | 241.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.21% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.15 ms | ccl_bound | 1.00 ms | 1.36 ms | 790.00 us | -150.00 us | 98.00 us | -7.00 us | 210.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.82% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.89 ms | on_target | 997.00 us | 1.36 ms | 537.00 us | 109.00 us | 103.00 us | -6.00 us | 463.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 70.01% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 123 | 2.96 ms | on_target | 1.04 ms | 1.35 ms | 571.00 us | 37.00 us | 64.00 us | -5.00 us | 429.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.19% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 1.01 ms | 1.35 ms | 934.00 us | -291.00 us | 94.00 us | 1.00 us | 66.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.27% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.28 ms | aggregate_under_stage_targets | 1.00 ms | 1.35 ms | 931.00 us | -284.00 us | 97.00 us | 1.00 us | 69.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.71% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 112 | 3.17 ms | mask_bound | 1.16 ms | 1.32 ms | 684.00 us | -170.00 us | -60.00 us | 25.00 us | 316.00 us | 5611 | 5 | 5 | 22176 | 3 | 70.93% | 67.54% | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 168 | 3.15 ms | aggregate_under_stage_targets | 1.01 ms | 1.32 ms | 822.00 us | -154.00 us | 90.00 us | 28.00 us | 178.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.30% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 50 | 2.83 ms | on_target | 1.00 ms | 1.32 ms | 503.00 us | 174.00 us | 96.00 us | 32.00 us | 497.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.35% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 28 | 5.67 ms | mixed | 996.00 us | 1.50 ms | 3.17 ms | -2.67 ms | 104.00 us | -148.00 us | -2.17 ms | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 94.45% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 3 | 3.71 ms | roi_bound | 1.02 ms | 1.08 ms | 1.60 ms | -711.00 us | 75.00 us | 269.00 us | -604.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.72% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.38 ms | roi_bound | 992.00 us | 1.14 ms | 1.24 ms | -379.00 us | 108.00 us | 206.00 us | -243.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 40.78% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.23 ms | roi_bound | 990.00 us | 1.03 ms | 1.21 ms | -227.00 us | 110.00 us | 322.00 us | -208.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 75.74% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.85 ms | mixed | 993.00 us | 1.68 ms | 1.17 ms | -845.00 us | 107.00 us | -327.00 us | -174.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.49% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 3.42 ms | roi_bound | 996.00 us | 1.28 ms | 1.14 ms | -415.00 us | 104.00 us | 66.00 us | -135.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.39% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 3.29 ms | roi_bound | 1.05 ms | 1.11 ms | 1.13 ms | -287.00 us | 51.00 us | 244.00 us | -131.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.75% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 20 | 3.36 ms | roi_bound | 1.01 ms | 1.21 ms | 1.13 ms | -357.00 us | 87.00 us | 138.00 us | -131.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.74% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 117 | 3.28 ms | roi_bound | 1.01 ms | 1.20 ms | 1.07 ms | -280.00 us | 90.00 us | 149.00 us | -67.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.66% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 3.39 ms | roi_bound | 1.01 ms | 1.31 ms | 1.06 ms | -387.00 us | 93.00 us | 35.00 us | -65.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 82.81% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 3.43 ms | mixed | 992.00 us | 1.41 ms | 1.03 ms | -430.00 us | 108.00 us | -55.00 us | -32.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.58% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 160 | 3.18 ms | roi_bound | 995.00 us | 1.16 ms | 1.03 ms | -183.00 us | 105.00 us | 191.00 us | -28.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.96% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 11 | 3.30 ms | mask_bound | 1.16 ms | 1.14 ms | 990.00 us | -298.00 us | -63.00 us | 206.00 us | 10.00 us | 3123 | 9 | 9 | 25207 | 7 | 69.29% | 59.29% | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 150 | 2.99 ms | on_target | 997.00 us | 1.02 ms | 979.00 us | 6.00 us | 103.00 us | 333.00 us | 21.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.60% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 3.15 ms | aggregate_under_stage_targets | 994.00 us | 1.21 ms | 946.00 us | -149.00 us | 106.00 us | 142.00 us | 54.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 69.02% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 3.18 ms | aggregate_under_stage_targets | 1.01 ms | 1.23 ms | 939.00 us | -180.00 us | 86.00 us | 124.00 us | 61.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.66% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 1.01 ms | 1.35 ms | 934.00 us | -291.00 us | 94.00 us | 1.00 us | 66.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.27% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 157 | 3.05 ms | aggregate_under_stage_targets | 996.00 us | 1.12 ms | 933.00 us | -52.00 us | 104.00 us | 228.00 us | 67.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.69% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 163 | 3.04 ms | aggregate_under_stage_targets | 1.01 ms | 1.10 ms | 931.00 us | -40.00 us | 93.00 us | 249.00 us | 69.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 82.27% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 169 | 3.28 ms | aggregate_under_stage_targets | 1.00 ms | 1.35 ms | 931.00 us | -284.00 us | 97.00 us | 1.00 us | 69.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.71% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.42 ms | roi_bound | 996.00 us | 1.28 ms | 1.14 ms | -415.00 us | 104.00 us | 66.00 us | -135.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.39% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.71 ms | roi_bound | 1.02 ms | 1.08 ms | 1.60 ms | -711.00 us | 75.00 us | 269.00 us | -604.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.72% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.28 ms | roi_bound | 1.01 ms | 1.20 ms | 1.07 ms | -280.00 us | 90.00 us | 149.00 us | -67.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.66% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 1.01 ms | 1.35 ms | 934.00 us | -291.00 us | 94.00 us | 1.00 us | 66.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.27% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 3.00 ms | aggregate_under_stage_targets | 1.00 ms | 1.08 ms | 914.00 us | -3.00 us | 95.00 us | 267.00 us | 86.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 65.20% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 3.06 ms | aggregate_under_stage_targets | 1.06 ms | 1.15 ms | 847.00 us | -63.00 us | 35.00 us | 200.00 us | 153.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 56.78% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.18 ms | aggregate_under_stage_targets | 1.01 ms | 1.23 ms | 939.00 us | -180.00 us | 86.00 us | 124.00 us | 61.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.66% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.38 ms | roi_bound | 992.00 us | 1.14 ms | 1.24 ms | -379.00 us | 108.00 us | 206.00 us | -243.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 40.78% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.81 ms | on_target | 996.00 us | 1.03 ms | 784.00 us | 192.00 us | 104.00 us | 322.00 us | 216.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 62.50% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.23 ms | roi_bound | 990.00 us | 1.03 ms | 1.21 ms | -227.00 us | 110.00 us | 322.00 us | -208.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 75.74% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.18 ms | roi_bound | 995.00 us | 1.16 ms | 1.03 ms | -183.00 us | 105.00 us | 191.00 us | -28.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.96% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.29 ms | roi_bound | 1.05 ms | 1.11 ms | 1.13 ms | -287.00 us | 51.00 us | 244.00 us | -131.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.75% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.05 ms | aggregate_under_stage_targets | 996.00 us | 1.12 ms | 933.00 us | -52.00 us | 104.00 us | 228.00 us | 67.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.69% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.36 ms | roi_bound | 1.01 ms | 1.21 ms | 1.13 ms | -357.00 us | 87.00 us | 138.00 us | -131.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.74% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.39 ms | roi_bound | 1.01 ms | 1.31 ms | 1.06 ms | -387.00 us | 93.00 us | 35.00 us | -65.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 82.81% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.85 ms | mixed | 993.00 us | 1.68 ms | 1.17 ms | -845.00 us | 107.00 us | -327.00 us | -174.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.49% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.90 ms | on_target | 998.00 us | 1.03 ms | 875.00 us | 96.00 us | 102.00 us | 320.00 us | 125.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 86.40% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.99 ms | on_target | 997.00 us | 1.02 ms | 979.00 us | 6.00 us | 103.00 us | 333.00 us | 21.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 76.60% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.76 ms | on_target | 987.00 us | 1.04 ms | 732.00 us | 241.00 us | 113.00 us | 311.00 us | 268.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 52.86% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.28 ms | aggregate_under_stage_targets | 1.00 ms | 1.35 ms | 931.00 us | -284.00 us | 97.00 us | 1.00 us | 69.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.71% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.85 ms | mixed | 993.00 us | 1.68 ms | 1.17 ms | -845.00 us | 107.00 us | -327.00 us | -174.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.49% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.91 ms | on_target | 996.00 us | 1.50 ms | 413.00 us | 91.00 us | 104.00 us | -150.00 us | 587.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 67.07% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 5.67 ms | mixed | 996.00 us | 1.50 ms | 3.17 ms | -2.67 ms | 104.00 us | -148.00 us | -2.17 ms | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 94.45% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 3.06 ms | ccl_bound | 1.04 ms | 1.49 ms | 532.00 us | -65.00 us | 57.00 us | -138.00 us | 468.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.76% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.07 ms | ccl_bound | 991.00 us | 1.46 ms | 625.00 us | -73.00 us | 109.00 us | -107.00 us | 375.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.12% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 3.00 ms | on_target | 1.02 ms | 1.43 ms | 545.00 us | 1.00 us | 75.00 us | -78.00 us | 455.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 81.10% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.28 ms | aggregate_under_stage_targets | 1.00 ms | 1.35 ms | 931.00 us | -284.00 us | 97.00 us | 1.00 us | 69.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.71% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.19 ms | ccl_bound | 1.01 ms | 1.41 ms | 772.00 us | -193.00 us | 86.00 us | -57.00 us | 228.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 89.11% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.96 ms | on_target | 991.00 us | 1.39 ms | 571.00 us | 45.00 us | 109.00 us | -42.00 us | 429.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.40% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 1.01 ms | 1.35 ms | 934.00 us | -291.00 us | 94.00 us | 1.00 us | 66.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.27% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.15 ms | aggregate_under_stage_targets | 1.01 ms | 1.32 ms | 822.00 us | -154.00 us | 90.00 us | 28.00 us | 178.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.30% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.71 ms | on_target | 1.00 ms | 1.39 ms | 322.00 us | 289.00 us | 100.00 us | -37.00 us | 678.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 88.19% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.96 ms | on_target | 1.04 ms | 1.35 ms | 571.00 us | 37.00 us | 64.00 us | -5.00 us | 429.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.19% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.94 ms | on_target | 1.03 ms | 1.30 ms | 616.00 us | 60.00 us | 74.00 us | 53.00 us | 384.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 54.87% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.43 ms | mixed | 992.00 us | 1.41 ms | 1.03 ms | -430.00 us | 108.00 us | -55.00 us | -32.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.58% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.13 ms | ccl_bound | 1.00 ms | 1.37 ms | 759.00 us | -134.00 us | 95.00 us | -20.00 us | 241.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.21% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.09 ms | aggregate_under_stage_targets | 994.00 us | 1.27 ms | 821.00 us | -89.00 us | 106.00 us | 77.00 us | 179.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 69.79% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.91 ms | on_target | 990.00 us | 1.31 ms | 606.00 us | 87.00 us | 110.00 us | 35.00 us | 394.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.96% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.03 ms | ccl_bound | 1.04 ms | 1.38 ms | 622.00 us | -34.00 us | 64.00 us | -26.00 us | 378.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.93% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.89 ms | on_target | 997.00 us | 1.36 ms | 537.00 us | 109.00 us | 103.00 us | -6.00 us | 463.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 70.01% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.85 ms | mixed | 993.00 us | 1.68 ms | 1.17 ms | -845.00 us | 107.00 us | -327.00 us | -174.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.49% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.91 ms | on_target | 996.00 us | 1.50 ms | 413.00 us | 91.00 us | 104.00 us | -150.00 us | 587.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 67.07% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 5.67 ms | mixed | 996.00 us | 1.50 ms | 3.17 ms | -2.67 ms | 104.00 us | -148.00 us | -2.17 ms | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 94.45% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.07 ms | ccl_bound | 991.00 us | 1.46 ms | 625.00 us | -73.00 us | 109.00 us | -107.00 us | 375.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 77.12% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 3.06 ms | ccl_bound | 1.04 ms | 1.49 ms | 532.00 us | -65.00 us | 57.00 us | -138.00 us | 468.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.76% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 3.00 ms | on_target | 1.02 ms | 1.43 ms | 545.00 us | 1.00 us | 75.00 us | -78.00 us | 455.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 81.10% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.19 ms | ccl_bound | 1.01 ms | 1.41 ms | 772.00 us | -193.00 us | 86.00 us | -57.00 us | 228.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 89.11% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.43 ms | mixed | 992.00 us | 1.41 ms | 1.03 ms | -430.00 us | 108.00 us | -55.00 us | -32.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 81.58% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.03 ms | ccl_bound | 1.04 ms | 1.38 ms | 622.00 us | -34.00 us | 64.00 us | -26.00 us | 378.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 78.93% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.71 ms | on_target | 1.00 ms | 1.39 ms | 322.00 us | 289.00 us | 100.00 us | -37.00 us | 678.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 88.19% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.13 ms | ccl_bound | 1.00 ms | 1.37 ms | 759.00 us | -134.00 us | 95.00 us | -20.00 us | 241.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 82.21% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.15 ms | ccl_bound | 1.00 ms | 1.36 ms | 790.00 us | -150.00 us | 98.00 us | -7.00 us | 210.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.82% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.89 ms | on_target | 997.00 us | 1.36 ms | 537.00 us | 109.00 us | 103.00 us | -6.00 us | 463.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 70.01% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.96 ms | on_target | 991.00 us | 1.39 ms | 571.00 us | 45.00 us | 109.00 us | -42.00 us | 429.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.40% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 1.01 ms | 1.35 ms | 934.00 us | -291.00 us | 94.00 us | 1.00 us | 66.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.27% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.28 ms | aggregate_under_stage_targets | 1.00 ms | 1.35 ms | 931.00 us | -284.00 us | 97.00 us | 1.00 us | 69.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 56.71% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.96 ms | on_target | 1.04 ms | 1.35 ms | 571.00 us | 37.00 us | 64.00 us | -5.00 us | 429.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.19% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.83 ms | on_target | 1.00 ms | 1.32 ms | 503.00 us | 174.00 us | 96.00 us | 32.00 us | 497.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.35% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.91 ms | on_target | 990.00 us | 1.31 ms | 606.00 us | 87.00 us | 110.00 us | 35.00 us | 394.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 86.96% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.91 ms | on_target | 1.00 ms | 1.29 ms | 617.00 us | 86.00 us | 95.00 us | 58.00 us | 383.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 71.47% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

