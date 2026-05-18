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
| estimated_total | 2.79 ms | 2.78 ms | 3.30 ms | 3.86 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.02 ms | 1.00 ms | 1.07 ms | 1.54 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.14 ms | 1.14 ms | 1.39 ms | 1.66 ms |
| run_length_ccl_scan | 1.11 ms | 1.10 ms | 1.35 ms | 1.61 ms |
| run_length_ccl_finalize | 27.77 us | 27.06 us | 37.74 us | 46.28 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 27.77 us | 27.06 us | 37.74 us | 46.28 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 626.12 us | 610.70 us | 1.05 ms | 1.60 ms |
| roi_decode | 10.14 us | 9.55 us | 20.18 us | 24.22 us |
| roi_prefilter_candidate_decode_total | 636.95 us | 618.24 us | 1.06 ms | 1.61 ms |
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
| > 3.00 ms | 41 |
| > 3.50 ms | 2 |
| > 4.00 ms | 0 |
| real max | 3.86 ms |
| diagnostic max without single slowest frame | 3.73 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 6 |
| ccl_bound | 7 |
| roi_bound | 9 |
| mixed | 2 |
| aggregate_under_stage_targets | 17 |
| total | 41 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 6 |
| ccl | 7 |
| roi | 9 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 17 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 41 |
| avg_zero_quad_area_share | 73.16% |
| avg_zero_quad_time_share | 68.70% |
| frames_zero_quad_area_ge_75pct | 23 |
| frames_zero_quad_time_ge_75pct | 18 |
| avg_zero_quad_rois | 7.29 |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 6 | 7.67 | 19401.00 | 23796 | 195 | 5.50 | 64.43% | 62.69% | 88.58% | 54 | 2 |
| ccl_bound | 7 | 9.29 | 22862.14 | 44015 | 124 | 7.14 | 77.20% | 68.92% | 88.63% | 30 | 4 |
| roi_bound | 9 | 10.22 | 40895.44 | 57681 | 121 | 7.67 | 71.37% | 66.30% | 85.88% | 3 | 4 |
| mixed | 2 | 13.50 | 29478.50 | 30351 | 38 | 11.50 | 92.04% | 83.42% | 84.75% | 38 | 2 |
| aggregate_under_stage_targets | 17 | 10.00 | 27281.00 | 40701 | 116 | 7.29 | 73.31% | 70.28% | 84.19% | 116 | 6 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound max_area | mixed_or_moderate | 195 | 3.30 ms | 1.46 ms | 1.17 ms | 665.00 us | 17697 | 27.41% | 69.51% | 3.06% | 8 | 23796 | 8 | 23796 | 5328 | 5 | 46.98% | 57.29% | 4303 |
| mask_bound max_zero_quad_time | high_zero_quad | 54 | 3.27 ms | 1.33 ms | 1.29 ms | 648.00 us | 19816 | 29.58% | 68.02% | 2.39% | 7 | 17320 | 7 | 17320 | 5047 | 7 | 100.00% | 88.58% | 5330 |
| ccl_bound max_area | large_area | 124 | 3.28 ms | 995.00 us | 1.35 ms | 931.00 us | 20882 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 2 | 11.90% | 19.33% | 6118 |
| ccl_bound max_zero_quad_time | high_zero_quad | 30 | 3.10 ms | 996.00 us | 1.41 ms | 695.00 us | 22296 | 30.74% | 66.91% | 2.34% | 8 | 17452 | 8 | 17452 | 3420 | 8 | 100.00% | 88.63% | 6244 |
| roi_bound max_area | large_area | 121 | 3.42 ms | 1.01 ms | 1.29 ms | 1.12 ms | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 6 | 88.21% | 73.43% | 5549 |
| roi_bound max_zero_quad_time | mixed_high_zero_quad_large_area | 3 | 3.73 ms | 1.03 ms | 1.09 ms | 1.60 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.88% | 2748 |
| mixed max_area | high_zero_quad | 38 | 3.86 ms | 1.01 ms | 1.66 ms | 1.19 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.75% | 7905 |
| aggregate_under_stage_targets max_area | mixed_high_zero_quad_large_area | 116 | 3.23 ms | 1.01 ms | 1.26 ms | 949.00 us | 18987 | 29.55% | 67.74% | 2.70% | 6 | 40701 | 6 | 40701 | 28270 | 6 | 100.00% | 84.19% | 5045 |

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
| total | 38 | 3.86 ms | 1.01 ms | 1.66 ms | 1.19 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.75% | 7905 |
| ccl | 38 | 3.86 ms | 1.01 ms | 1.66 ms | 1.19 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 84.75% | 7905 |
| roi | 3 | 3.73 ms | 1.03 ms | 1.09 ms | 1.60 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 85.88% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.86 ms | 1.66 ms | 1.19 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.86 ms | 1.66 ms | 1.19 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.73 ms | 1.09 ms | 1.60 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.73 ms | 1.03 ms | 1.09 ms | 1.60 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 85.88% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.36 ms | 993.00 us | 1.14 ms | 1.23 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 41.10% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.23 ms | 1.00 ms | 1.03 ms | 1.20 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 76.44% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.16 ms | 996.00 us | 1.06 ms | 1.10 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 66.99% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.60 ms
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
- roi_time: 1.60 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 392.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.48% | 31.60% |
| 2 | 342.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.36% | 25.59% |
| 3 | 114.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.12% | 7.12% |
| 4 | 90.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.62% | 5.47% |
| 5 | 87.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.43% | 5.21% |
| 6 | 65.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.05% | 4.01% |
| 7 | 61.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.81% | 4.05% |
| 8 | 60.00 us | 1974 | 415 | 21.02% | 92 | 372 | 2 | 40 | 0 | 3.74% | 3.81% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 72.18 ms | 81.59% | 367 | 16.28 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 88.46 ms | 65.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 10.06 ms | 63.07% | 72 | 5.89 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 15.94 ms | 118.00 us | 20 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.35 ms | 70.58% | 2 | 979.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.33 ms | 416.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 487.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 430.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 1.08% |
| 3 | 415.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 1.57% |
| 4 | 392.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.03% |
| 5 | 376.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.44% | 2.48% |
| 6 | 362.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.42% | 2.91% |
| 7 | 354.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.41% | 3.32% |
| 8 | 342.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 3.73% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.73 ms | 1.60 ms | 1.38 ms | 85.88% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 3.86 ms | 1.19 ms | 1.01 ms | 84.75% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 3.23 ms | 1.20 ms | 915.00 us | 76.44% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 3.34 ms | 1.05 ms | 878.00 us | 83.61% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 27 | 3.47 ms | 1.03 ms | 849.00 us | 82.10% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 6 | 20 | 3.36 ms | 1.13 ms | 833.00 us | 73.97% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 7 | 121 | 3.42 ms | 1.12 ms | 821.00 us | 73.43% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 8 | 117 | 3.32 ms | 1.07 ms | 821.00 us | 76.44% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 116 | 3.23 ms | 949.00 us | 799.00 us | 84.19% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 163 | 3.01 ms | 929.00 us | 765.00 us | 82.34% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 11 | 150 | 2.97 ms | 983.00 us | 760.00 us | 77.31% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |
| 12 | 70 | 3.02 ms | 899.00 us | 753.00 us | 83.75% | 23129 | 91.28% | 9 | 10 | 25338 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.38 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 1.01 ms | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 915.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 878.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 27 | 849.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 6 | 20 | 833.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 7 | 121 | 821.00 us | 6 | 50883 | 5 | 0 | 1 | small |
| 8 | 117 | 821.00 us | 6 | 38988 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 9.67 ms | 214.00 us | 84.00 us | 507.00 us |
| 4-7 | 125 | 672 | 1751330 | 53.93 ms | 431.00 us | 80.00 us | 821.00 us |
| 8-11 | 29 | 259 | 639834 | 20.14 ms | 694.00 us | 77.00 us | 1.38 ms |
| 12+ | 1 | 12 | 26041 | 849.00 us | 849.00 us | 70.00 us | 849.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 40.38 us | 36.00 us | 69.00 us | 246.00 us | 42.73 ms |
| background_clear | 2 ns | 0 ns | 0 ns | 1.00 us | 3.00 us |
| background_scan | 40.05 us | 36.00 us | 69.00 us | 245.00 us | 42.37 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 32.82 us | 30.00 us | 55.00 us | 226.00 us | 34.73 ms |
| quad_filter | 2.98 us | 3.00 us | 5.00 us | 29.00 us | 3.15 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2837 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 169 | 3.30 ms | 302.00 us | 999.00 us | 1.33 ms | 968.00 us | 101.00 us | 16.00 us | 32.00 us | 20835 | 12 | 29067 |
| 155 | 3.28 ms | 277.00 us | 1.04 ms | 1.26 ms | 981.00 us | 64.00 us | 91.00 us | 19.00 us | 18632 | 10 | 27279 |
| 116 | 3.23 ms | 227.00 us | 1.01 ms | 1.26 ms | 949.00 us | 86.00 us | 87.00 us | 51.00 us | 18987 | 6 | 40701 |
| 153 | 3.15 ms | 154.00 us | 1.00 ms | 1.21 ms | 941.00 us | 100.00 us | 137.00 us | 59.00 us | 18634 | 11 | 28666 |
| 168 | 3.12 ms | 125.00 us | 993.00 us | 1.30 ms | 830.00 us | 107.00 us | 49.00 us | 170.00 us | 20310 | 10 | 25278 |
| 115 | 3.12 ms | 124.00 us | 1.04 ms | 1.29 ms | 790.00 us | 57.00 us | 60.00 us | 210.00 us | 19216 | 6 | 24125 |
| 173 | 3.11 ms | 108.00 us | 1.07 ms | 1.16 ms | 878.00 us | 29.00 us | 192.00 us | 122.00 us | 17435 | 12 | 27959 |
| 45 | 3.10 ms | 98.00 us | 996.00 us | 1.25 ms | 850.00 us | 104.00 us | 99.00 us | 150.00 us | 19890 | 11 | 24303 |
| 157 | 3.10 ms | 96.00 us | 1.01 ms | 1.15 ms | 937.00 us | 89.00 us | 202.00 us | 63.00 us | 16723 | 12 | 34474 |
| 171 | 3.09 ms | 88.00 us | 1.01 ms | 1.26 ms | 816.00 us | 89.00 us | 90.00 us | 184.00 us | 19474 | 9 | 23900 |
| 167 | 3.03 ms | 28.00 us | 997.00 us | 1.20 ms | 832.00 us | 103.00 us | 152.00 us | 168.00 us | 18612 | 11 | 23963 |
| 159 | 3.02 ms | 25.00 us | 1.00 ms | 1.15 ms | 873.00 us | 97.00 us | 202.00 us | 127.00 us | 17262 | 12 | 26828 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 8 | 215.88 | 862 |
| mask_excess_over_stage_target_us | 0 | 45.37 | 442 |
| ccl_excess_over_stage_target_us | 0 | 19.22 | 311 |
| roi_excess_over_stage_target_us | 0 | 43.12 | 601 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 14 |
| ccl | 12 |
| roi | 15 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.86 ms | mixed | 1.01 ms | 1.66 ms | 1.19 ms | -862.00 us | 94.00 us | -311.00 us | -194.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.75% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.73 ms | roi_bound | 1.03 ms | 1.09 ms | 1.60 ms | -725.00 us | 65.00 us | 263.00 us | -601.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.88% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 27 | 3.47 ms | mixed | 1.03 ms | 1.40 ms | 1.03 ms | -469.00 us | 68.00 us | -52.00 us | -34.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.10% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 3.42 ms | roi_bound | 1.01 ms | 1.29 ms | 1.12 ms | -416.00 us | 89.00 us | 64.00 us | -118.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.43% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 161 | 3.36 ms | roi_bound | 993.00 us | 1.14 ms | 1.23 ms | -360.00 us | 107.00 us | 209.00 us | -226.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.10% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 3.36 ms | roi_bound | 1.01 ms | 1.22 ms | 1.13 ms | -356.00 us | 87.00 us | 133.00 us | -126.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.97% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.34 ms | roi_bound | 994.00 us | 1.30 ms | 1.05 ms | -341.00 us | 106.00 us | 54.00 us | -50.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.61% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 117 | 3.32 ms | roi_bound | 1.02 ms | 1.23 ms | 1.07 ms | -324.00 us | 83.00 us | 118.00 us | -74.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.44% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 169 | 3.30 ms | aggregate_under_stage_targets | 999.00 us | 1.33 ms | 968.00 us | -302.00 us | 101.00 us | 16.00 us | 32.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 58.98% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 195 | 3.30 ms | mask_bound | 1.46 ms | 1.17 ms | 665.00 us | -299.00 us | -362.00 us | 179.00 us | 335.00 us | 4303 | 8 | 8 | 23796 | 5 | 46.98% | 57.29% | 3 | 2 | 17697 | 4852 | 12302 | 543 | 16857 | 13485 | 13485 | 0 | 0 | 640 | 549 |
| 74 | 3.29 ms | mask_bound | 1.48 ms | 1.04 ms | 774.00 us | -290.00 us | -377.00 us | 312.00 us | 226.00 us | 3538 | 10 | 9 | 22669 | 7 | 81.31% | 76.74% | 2 | 0 | 14928 | 4004 | 10487 | 437 | 14112 | 11432 | 11432 | 0 | 0 | 508 | 466 |
| 124 | 3.28 ms | ccl_bound | 995.00 us | 1.35 ms | 931.00 us | -280.00 us | 105.00 us | -3.00 us | 69.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.33% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 0 | 3.28 ms | mask_bound | 1.26 ms | 1.20 ms | 815.00 us | -278.00 us | -158.00 us | 146.00 us | 185.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 74.84% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 155 | 3.28 ms | aggregate_under_stage_targets | 1.04 ms | 1.26 ms | 981.00 us | -277.00 us | 64.00 us | 91.00 us | 19.00 us | 5415 | 10 | 10 | 27279 | 6 | 51.24% | 52.70% | 4 | 1 | 18632 | 5995 | 12067 | 570 | 17792 | 13294 | 13294 | 0 | 0 | 657 | 580 |
| 34 | 3.27 ms | ccl_bound | 1.07 ms | 1.37 ms | 832.00 us | -269.00 us | 29.00 us | -16.00 us | 168.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.74% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 54 | 3.27 ms | mask_bound | 1.33 ms | 1.29 ms | 648.00 us | -267.00 us | -232.00 us | 64.00 us | 352.00 us | 5330 | 7 | 7 | 17320 | 7 | 100.00% | 88.58% | 0 | 0 | 19816 | 5862 | 13480 | 474 | 19009 | 14525 | 14525 | 0 | 0 | 571 | 532 |
| 28 | 3.25 ms | ccl_bound | 1.03 ms | 1.47 ms | 754.00 us | -252.00 us | 70.00 us | -116.00 us | 246.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.90% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 199 | 3.23 ms | roi_bound | 1.00 ms | 1.03 ms | 1.20 ms | -229.00 us | 98.00 us | 321.00 us | -197.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.44% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 116 | 3.23 ms | aggregate_under_stage_targets | 1.01 ms | 1.26 ms | 949.00 us | -227.00 us | 86.00 us | 87.00 us | 51.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.19% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 36 | 3.21 ms | ccl_bound | 1.02 ms | 1.38 ms | 811.00 us | -205.00 us | 83.00 us | -26.00 us | 189.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 77.18% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 93 | 3.03 ms | mask_bound | 1.54 ms | 1.22 ms | 270.00 us | -32.00 us | -442.00 us | 130.00 us | 730.00 us | 5188 | 4 | 4 | 10258 | 1 | 18.16% | 19.25% | 3 | 2 | 18169 | 5662 | 12065 | 442 | 17343 | 13012 | 13012 | 0 | 0 | 505 | 474 |
| 74 | 3.29 ms | mask_bound | 1.48 ms | 1.04 ms | 774.00 us | -290.00 us | -377.00 us | 312.00 us | 226.00 us | 3538 | 10 | 9 | 22669 | 7 | 81.31% | 76.74% | 2 | 0 | 14928 | 4004 | 10487 | 437 | 14112 | 11432 | 11432 | 0 | 0 | 508 | 466 |
| 195 | 3.30 ms | mask_bound | 1.46 ms | 1.17 ms | 665.00 us | -299.00 us | -362.00 us | 179.00 us | 335.00 us | 4303 | 8 | 8 | 23796 | 5 | 46.98% | 57.29% | 3 | 2 | 17697 | 4852 | 12302 | 543 | 16857 | 13485 | 13485 | 0 | 0 | 640 | 549 |
| 95 | 3.15 ms | mask_bound | 1.39 ms | 1.14 ms | 624.00 us | -154.00 us | -289.00 us | 210.00 us | 376.00 us | 4777 | 9 | 9 | 20419 | 6 | 58.74% | 59.45% | 3 | 2 | 16662 | 5227 | 11007 | 428 | 15841 | 11924 | 11924 | 0 | 0 | 489 | 450 |
| 54 | 3.27 ms | mask_bound | 1.33 ms | 1.29 ms | 648.00 us | -267.00 us | -232.00 us | 64.00 us | 352.00 us | 5330 | 7 | 7 | 17320 | 7 | 100.00% | 88.58% | 0 | 0 | 19816 | 5862 | 13480 | 474 | 19009 | 14525 | 14525 | 0 | 0 | 571 | 532 |
| 0 | 3.28 ms | mask_bound | 1.26 ms | 1.20 ms | 815.00 us | -278.00 us | -158.00 us | 146.00 us | 185.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 74.84% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 114 | 2.85 ms | on_target | 1.10 ms | 1.27 ms | 478.00 us | 150.00 us | 4.00 us | 75.00 us | 522.00 us | 5362 | 6 | 6 | 15559 | 4 | 58.94% | 65.69% | 2 | 0 | 19517 | 5919 | 13072 | 526 | 18687 | 14197 | 14197 | 0 | 0 | 599 | 557 |
| 15 | 2.81 ms | on_target | 1.08 ms | 1.06 ms | 673.00 us | 188.00 us | 21.00 us | 291.00 us | 327.00 us | 3161 | 7 | 7 | 22012 | 5 | 59.04% | 62.10% | 2 | 0 | 16978 | 3638 | 12930 | 410 | 16158 | 13859 | 13859 | 0 | 0 | 519 | 477 |
| 134 | 2.33 ms | on_target | 1.08 ms | 939.00 us | 314.00 us | 669.00 us | 23.00 us | 411.00 us | 686.00 us | 2775 | 5 | 5 | 11931 | 2 | 31.35% | 41.40% | 3 | 2 | 13647 | 3280 | 9872 | 495 | 12845 | 10935 | 10935 | 0 | 0 | 568 | 505 |
| 34 | 3.27 ms | ccl_bound | 1.07 ms | 1.37 ms | 832.00 us | -269.00 us | 29.00 us | -16.00 us | 168.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.74% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 173 | 3.11 ms | aggregate_under_stage_targets | 1.07 ms | 1.16 ms | 878.00 us | -108.00 us | 29.00 us | 192.00 us | 122.00 us | 4671 | 12 | 12 | 27959 | 7 | 50.42% | 54.21% | 5 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |
| 174 | 2.91 ms | on_target | 1.07 ms | 1.17 ms | 670.00 us | 91.00 us | 31.00 us | 181.00 us | 330.00 us | 4031 | 8 | 8 | 21631 | 4 | 44.23% | 46.86% | 4 | 2 | 16217 | 4545 | 11170 | 502 | 15401 | 12261 | 12261 | 0 | 0 | 589 | 514 |
| 154 | 2.98 ms | on_target | 1.07 ms | 1.26 ms | 645.00 us | 24.00 us | 34.00 us | 86.00 us | 355.00 us | 5414 | 7 | 7 | 20709 | 5 | 59.69% | 63.25% | 2 | 1 | 19032 | 5978 | 12498 | 556 | 18213 | 13692 | 13692 | 0 | 0 | 638 | 564 |
| 193 | 2.74 ms | on_target | 1.05 ms | 1.10 ms | 589.00 us | 260.00 us | 46.00 us | 253.00 us | 411.00 us | 3805 | 7 | 7 | 19508 | 3 | 30.17% | 33.78% | 4 | 2 | 16845 | 4370 | 11924 | 551 | 16014 | 13125 | 13125 | 0 | 0 | 650 | 565 |
| 107 | 2.37 ms | on_target | 1.05 ms | 1.04 ms | 276.00 us | 629.00 us | 50.00 us | 307.00 us | 724.00 us | 3742 | 3 | 3 | 9519 | 2 | 62.81% | 64.13% | 1 | 1 | 15932 | 4191 | 11324 | 417 | 15082 | 12216 | 12216 | 0 | 0 | 475 | 449 |
| 115 | 3.12 ms | aggregate_under_stage_targets | 1.04 ms | 1.29 ms | 790.00 us | -124.00 us | 57.00 us | 60.00 us | 210.00 us | 5110 | 6 | 6 | 24125 | 4 | 73.28% | 67.97% | 2 | 2 | 19216 | 5677 | 13005 | 534 | 18392 | 14145 | 14145 | 0 | 0 | 606 | 567 |
| 6 | 2.55 ms | on_target | 1.04 ms | 1.04 ms | 465.00 us | 451.00 us | 59.00 us | 308.00 us | 535.00 us | 2692 | 5 | 5 | 16160 | 4 | 55.81% | 58.70% | 1 | 0 | 16975 | 3163 | 13370 | 442 | 16154 | 14339 | 14339 | 0 | 0 | 527 | 471 |
| 35 | 3.17 ms | ccl_bound | 1.04 ms | 1.45 ms | 673.00 us | -169.00 us | 59.00 us | -104.00 us | 327.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 73.99% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 5 | 2.86 ms | on_target | 1.04 ms | 1.09 ms | 734.00 us | 137.00 us | 61.00 us | 261.00 us | 266.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 64.71% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 16 | 2.79 ms | on_target | 1.04 ms | 1.06 ms | 682.00 us | 214.00 us | 61.00 us | 286.00 us | 318.00 us | 3090 | 8 | 8 | 17698 | 8 | 100.00% | 82.99% | 0 | 0 | 16747 | 3600 | 12711 | 436 | 15931 | 13683 | 13683 | 0 | 0 | 536 | 510 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.86 ms | mixed | 1.01 ms | 1.66 ms | 1.19 ms | -862.00 us | 94.00 us | -311.00 us | -194.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.75% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.90 ms | on_target | 1.00 ms | 1.49 ms | 411.00 us | 99.00 us | 98.00 us | -137.00 us | 589.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.90% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.25 ms | ccl_bound | 1.03 ms | 1.47 ms | 754.00 us | -252.00 us | 70.00 us | -116.00 us | 246.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.90% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 35 | 3.17 ms | ccl_bound | 1.04 ms | 1.45 ms | 673.00 us | -169.00 us | 59.00 us | -104.00 us | 327.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 73.99% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 37 | 3.10 ms | ccl_bound | 1.03 ms | 1.45 ms | 627.00 us | -104.00 us | 74.00 us | -100.00 us | 373.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.71% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.96 ms | on_target | 991.00 us | 1.44 ms | 524.00 us | 44.00 us | 109.00 us | -90.00 us | 476.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.53% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 2.93 ms | on_target | 1.03 ms | 1.43 ms | 475.00 us | 69.00 us | 73.00 us | -78.00 us | 525.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.68% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 30 | 3.10 ms | ccl_bound | 996.00 us | 1.41 ms | 695.00 us | -102.00 us | 104.00 us | -60.00 us | 305.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.63% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.47 ms | mixed | 1.03 ms | 1.40 ms | 1.03 ms | -469.00 us | 68.00 us | -52.00 us | -34.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.10% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 32 | 2.72 ms | on_target | 994.00 us | 1.39 ms | 330.00 us | 282.00 us | 106.00 us | -44.00 us | 670.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.57% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 40 | 2.94 ms | on_target | 993.00 us | 1.38 ms | 569.00 us | 57.00 us | 107.00 us | -30.00 us | 431.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.47% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 36 | 3.21 ms | ccl_bound | 1.02 ms | 1.38 ms | 811.00 us | -205.00 us | 83.00 us | -26.00 us | 189.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 77.18% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.27 ms | ccl_bound | 1.07 ms | 1.37 ms | 832.00 us | -269.00 us | 29.00 us | -16.00 us | 168.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.74% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.93 ms | on_target | 994.00 us | 1.36 ms | 569.00 us | 74.00 us | 106.00 us | -12.00 us | 431.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.42% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 124 | 3.28 ms | ccl_bound | 995.00 us | 1.35 ms | 931.00 us | -280.00 us | 105.00 us | -3.00 us | 69.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.33% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.30 ms | aggregate_under_stage_targets | 999.00 us | 1.33 ms | 968.00 us | -302.00 us | 101.00 us | 16.00 us | 32.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 58.98% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.91 ms | on_target | 1.01 ms | 1.33 ms | 569.00 us | 87.00 us | 88.00 us | 20.00 us | 431.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.75% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 120 | 2.90 ms | on_target | 998.00 us | 1.31 ms | 591.00 us | 97.00 us | 102.00 us | 37.00 us | 409.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 87.30% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 50 | 2.80 ms | on_target | 992.00 us | 1.31 ms | 496.00 us | 198.00 us | 108.00 us | 38.00 us | 504.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.59% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 118 | 2.63 ms | on_target | 997.00 us | 1.31 ms | 325.00 us | 365.00 us | 103.00 us | 38.00 us | 675.00 us | 5604 | 4 | 4 | 10818 | 3 | 67.82% | 69.53% | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.73 ms | roi_bound | 1.03 ms | 1.09 ms | 1.60 ms | -725.00 us | 65.00 us | 263.00 us | -601.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.88% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.36 ms | roi_bound | 993.00 us | 1.14 ms | 1.23 ms | -360.00 us | 107.00 us | 209.00 us | -226.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.10% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.23 ms | roi_bound | 1.00 ms | 1.03 ms | 1.20 ms | -229.00 us | 98.00 us | 321.00 us | -197.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.44% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.86 ms | mixed | 1.01 ms | 1.66 ms | 1.19 ms | -862.00 us | 94.00 us | -311.00 us | -194.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.75% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 3.36 ms | roi_bound | 1.01 ms | 1.22 ms | 1.13 ms | -356.00 us | 87.00 us | 133.00 us | -126.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.97% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 3.42 ms | roi_bound | 1.01 ms | 1.29 ms | 1.12 ms | -416.00 us | 89.00 us | 64.00 us | -118.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.43% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 13 | 3.16 ms | roi_bound | 996.00 us | 1.06 ms | 1.10 ms | -158.00 us | 104.00 us | 292.00 us | -103.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.99% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.32 ms | roi_bound | 1.02 ms | 1.23 ms | 1.07 ms | -324.00 us | 83.00 us | 118.00 us | -74.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.44% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 3.34 ms | roi_bound | 994.00 us | 1.30 ms | 1.05 ms | -341.00 us | 106.00 us | 54.00 us | -50.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.61% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 3.20 ms | roi_bound | 995.00 us | 1.16 ms | 1.04 ms | -200.00 us | 105.00 us | 191.00 us | -45.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.85% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.47 ms | mixed | 1.03 ms | 1.40 ms | 1.03 ms | -469.00 us | 68.00 us | -52.00 us | -34.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.10% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 2.97 ms | on_target | 989.00 us | 999.00 us | 983.00 us | 28.00 us | 111.00 us | 351.00 us | 17.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.31% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 155 | 3.28 ms | aggregate_under_stage_targets | 1.04 ms | 1.26 ms | 981.00 us | -277.00 us | 64.00 us | 91.00 us | 19.00 us | 5415 | 10 | 10 | 27279 | 6 | 51.24% | 52.70% | 4 | 1 | 18632 | 5995 | 12067 | 570 | 17792 | 13294 | 13294 | 0 | 0 | 657 | 580 |
| 169 | 3.30 ms | aggregate_under_stage_targets | 999.00 us | 1.33 ms | 968.00 us | -302.00 us | 101.00 us | 16.00 us | 32.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 58.98% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 116 | 3.23 ms | aggregate_under_stage_targets | 1.01 ms | 1.26 ms | 949.00 us | -227.00 us | 86.00 us | 87.00 us | 51.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.19% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 3.15 ms | aggregate_under_stage_targets | 1.00 ms | 1.21 ms | 941.00 us | -154.00 us | 100.00 us | 137.00 us | 59.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 69.18% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 157 | 3.10 ms | aggregate_under_stage_targets | 1.01 ms | 1.15 ms | 937.00 us | -96.00 us | 89.00 us | 202.00 us | 63.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.76% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 124 | 3.28 ms | ccl_bound | 995.00 us | 1.35 ms | 931.00 us | -280.00 us | 105.00 us | -3.00 us | 69.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.33% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 163 | 3.01 ms | aggregate_under_stage_targets | 993.00 us | 1.09 ms | 929.00 us | -9.00 us | 107.00 us | 264.00 us | 71.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 82.34% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 77 | 2.90 ms | on_target | 1.00 ms | 979.00 us | 925.00 us | 95.00 us | 100.00 us | 371.00 us | 75.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 78.81% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.42 ms | roi_bound | 1.01 ms | 1.29 ms | 1.12 ms | -416.00 us | 89.00 us | 64.00 us | -118.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 73.43% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.73 ms | roi_bound | 1.03 ms | 1.09 ms | 1.60 ms | -725.00 us | 65.00 us | 263.00 us | -601.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 85.88% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.32 ms | roi_bound | 1.02 ms | 1.23 ms | 1.07 ms | -324.00 us | 83.00 us | 118.00 us | -74.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 76.44% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.28 ms | ccl_bound | 995.00 us | 1.35 ms | 931.00 us | -280.00 us | 105.00 us | -3.00 us | 69.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.33% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.99 ms | on_target | 997.00 us | 1.08 ms | 910.00 us | 14.00 us | 103.00 us | 271.00 us | 90.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 65.60% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.97 ms | on_target | 993.00 us | 1.14 ms | 842.00 us | 29.00 us | 107.00 us | 214.00 us | 158.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 58.43% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.23 ms | aggregate_under_stage_targets | 1.01 ms | 1.26 ms | 949.00 us | -227.00 us | 86.00 us | 87.00 us | 51.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 84.19% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.36 ms | roi_bound | 993.00 us | 1.14 ms | 1.23 ms | -360.00 us | 107.00 us | 209.00 us | -226.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 41.10% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.81 ms | on_target | 993.00 us | 1.01 ms | 797.00 us | 195.00 us | 107.00 us | 337.00 us | 203.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 63.61% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.23 ms | roi_bound | 1.00 ms | 1.03 ms | 1.20 ms | -229.00 us | 98.00 us | 321.00 us | -197.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 76.44% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.20 ms | roi_bound | 995.00 us | 1.16 ms | 1.04 ms | -200.00 us | 105.00 us | 191.00 us | -45.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 18.85% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.16 ms | roi_bound | 996.00 us | 1.06 ms | 1.10 ms | -158.00 us | 104.00 us | 292.00 us | -103.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 66.99% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.10 ms | aggregate_under_stage_targets | 1.01 ms | 1.15 ms | 937.00 us | -96.00 us | 89.00 us | 202.00 us | 63.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 59.76% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.36 ms | roi_bound | 1.01 ms | 1.22 ms | 1.13 ms | -356.00 us | 87.00 us | 133.00 us | -126.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 73.97% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.34 ms | roi_bound | 994.00 us | 1.30 ms | 1.05 ms | -341.00 us | 106.00 us | 54.00 us | -50.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 83.61% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.86 ms | mixed | 1.01 ms | 1.66 ms | 1.19 ms | -862.00 us | 94.00 us | -311.00 us | -194.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.75% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.91 ms | on_target | 999.00 us | 1.05 ms | 863.00 us | 90.00 us | 101.00 us | 304.00 us | 137.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 86.67% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.97 ms | on_target | 989.00 us | 999.00 us | 983.00 us | 28.00 us | 111.00 us | 351.00 us | 17.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 77.31% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.82 ms | on_target | 1.02 ms | 1.06 ms | 736.00 us | 183.00 us | 80.00 us | 290.00 us | 264.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 52.44% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.30 ms | aggregate_under_stage_targets | 999.00 us | 1.33 ms | 968.00 us | -302.00 us | 101.00 us | 16.00 us | 32.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 58.98% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.86 ms | mixed | 1.01 ms | 1.66 ms | 1.19 ms | -862.00 us | 94.00 us | -311.00 us | -194.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.75% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.90 ms | on_target | 1.00 ms | 1.49 ms | 411.00 us | 99.00 us | 98.00 us | -137.00 us | 589.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.90% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.25 ms | ccl_bound | 1.03 ms | 1.47 ms | 754.00 us | -252.00 us | 70.00 us | -116.00 us | 246.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.90% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.93 ms | on_target | 1.03 ms | 1.43 ms | 475.00 us | 69.00 us | 73.00 us | -78.00 us | 525.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.68% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.10 ms | ccl_bound | 1.03 ms | 1.45 ms | 627.00 us | -104.00 us | 74.00 us | -100.00 us | 373.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.71% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.96 ms | on_target | 991.00 us | 1.44 ms | 524.00 us | 44.00 us | 109.00 us | -90.00 us | 476.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.53% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.30 ms | aggregate_under_stage_targets | 999.00 us | 1.33 ms | 968.00 us | -302.00 us | 101.00 us | 16.00 us | 32.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 58.98% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.10 ms | ccl_bound | 996.00 us | 1.41 ms | 695.00 us | -102.00 us | 104.00 us | -60.00 us | 305.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.63% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.94 ms | on_target | 993.00 us | 1.38 ms | 569.00 us | 57.00 us | 107.00 us | -30.00 us | 431.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.47% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.28 ms | ccl_bound | 995.00 us | 1.35 ms | 931.00 us | -280.00 us | 105.00 us | -3.00 us | 69.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.33% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.12 ms | aggregate_under_stage_targets | 993.00 us | 1.30 ms | 830.00 us | -125.00 us | 107.00 us | 49.00 us | 170.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 66.98% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.72 ms | on_target | 994.00 us | 1.39 ms | 330.00 us | 282.00 us | 106.00 us | -44.00 us | 670.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.57% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.91 ms | on_target | 1.01 ms | 1.33 ms | 569.00 us | 87.00 us | 88.00 us | 20.00 us | 431.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.75% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.88 ms | on_target | 987.00 us | 1.28 ms | 612.00 us | 117.00 us | 113.00 us | 66.00 us | 388.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 54.90% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.47 ms | mixed | 1.03 ms | 1.40 ms | 1.03 ms | -469.00 us | 68.00 us | -52.00 us | -34.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.10% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.21 ms | ccl_bound | 1.02 ms | 1.38 ms | 811.00 us | -205.00 us | 83.00 us | -26.00 us | 189.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 77.18% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.09 ms | aggregate_under_stage_targets | 1.01 ms | 1.26 ms | 816.00 us | -88.00 us | 89.00 us | 90.00 us | 184.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 70.22% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.90 ms | on_target | 998.00 us | 1.31 ms | 591.00 us | 97.00 us | 102.00 us | 37.00 us | 409.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 87.30% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.17 ms | ccl_bound | 1.04 ms | 1.45 ms | 673.00 us | -169.00 us | 59.00 us | -104.00 us | 327.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 73.99% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.93 ms | on_target | 994.00 us | 1.36 ms | 569.00 us | 74.00 us | 106.00 us | -12.00 us | 431.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.42% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.86 ms | mixed | 1.01 ms | 1.66 ms | 1.19 ms | -862.00 us | 94.00 us | -311.00 us | -194.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 84.75% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.90 ms | on_target | 1.00 ms | 1.49 ms | 411.00 us | 99.00 us | 98.00 us | -137.00 us | 589.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 66.90% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.25 ms | ccl_bound | 1.03 ms | 1.47 ms | 754.00 us | -252.00 us | 70.00 us | -116.00 us | 246.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 80.90% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.10 ms | ccl_bound | 1.03 ms | 1.45 ms | 627.00 us | -104.00 us | 74.00 us | -100.00 us | 373.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 76.71% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.93 ms | on_target | 1.03 ms | 1.43 ms | 475.00 us | 69.00 us | 73.00 us | -78.00 us | 525.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 81.68% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.96 ms | on_target | 991.00 us | 1.44 ms | 524.00 us | 44.00 us | 109.00 us | -90.00 us | 476.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 80.53% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.10 ms | ccl_bound | 996.00 us | 1.41 ms | 695.00 us | -102.00 us | 104.00 us | -60.00 us | 305.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 88.63% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.47 ms | mixed | 1.03 ms | 1.40 ms | 1.03 ms | -469.00 us | 68.00 us | -52.00 us | -34.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 82.10% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.17 ms | ccl_bound | 1.04 ms | 1.45 ms | 673.00 us | -169.00 us | 59.00 us | -104.00 us | 327.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 73.99% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.72 ms | on_target | 994.00 us | 1.39 ms | 330.00 us | 282.00 us | 106.00 us | -44.00 us | 670.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 87.57% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.21 ms | ccl_bound | 1.02 ms | 1.38 ms | 811.00 us | -205.00 us | 83.00 us | -26.00 us | 189.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 77.18% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.27 ms | ccl_bound | 1.07 ms | 1.37 ms | 832.00 us | -269.00 us | 29.00 us | -16.00 us | 168.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 65.74% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.93 ms | on_target | 994.00 us | 1.36 ms | 569.00 us | 74.00 us | 106.00 us | -12.00 us | 431.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 69.42% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.94 ms | on_target | 993.00 us | 1.38 ms | 569.00 us | 57.00 us | 107.00 us | -30.00 us | 431.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 70.47% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.28 ms | ccl_bound | 995.00 us | 1.35 ms | 931.00 us | -280.00 us | 105.00 us | -3.00 us | 69.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 19.33% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.30 ms | aggregate_under_stage_targets | 999.00 us | 1.33 ms | 968.00 us | -302.00 us | 101.00 us | 16.00 us | 32.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 58.98% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.91 ms | on_target | 1.01 ms | 1.33 ms | 569.00 us | 87.00 us | 88.00 us | 20.00 us | 431.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 59.75% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.80 ms | on_target | 992.00 us | 1.31 ms | 496.00 us | 198.00 us | 108.00 us | 38.00 us | 504.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 74.59% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.90 ms | on_target | 998.00 us | 1.31 ms | 591.00 us | 97.00 us | 102.00 us | 37.00 us | 409.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 87.30% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.89 ms | on_target | 1.00 ms | 1.29 ms | 594.00 us | 111.00 us | 97.00 us | 60.00 us | 406.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 71.21% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

