# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- size: 1280x800
- frames: 200
- prefilter: roi_ccl=run_length, mask_mode=box_local_high_pass, roi_contour_algorithm=suzuki_external, roi_report_mode=fast_no_report, roi_timing_diagnostics=true, min_width=20, min_height=20, min_area=300, max_area=4294967295, min_extent_percent=15, max_extent_percent=90, min_aspect_x100=0, max_aspect_x100=300, roi_pad=2, roi_pad_max=2, roi_pad_divisor=8, merge_gap=0, max_rois=18446744073709551615, mask_row_bands=1, ccl_bands=4

| Diagnostic Feature | Active |
| --- | ---: |
| ccl-substage-timing | true |
| ccl-root-hit-diagnostics | false |
| threshold-substage-timing | false |

| roi-timing-diagnostics | true |

> Diagnostic features are active; use these timings for attribution, not production gate comparison.

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| estimated_total | 3.93 ms | 3.89 ms | 4.95 ms | 5.86 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 265.32 us | 258.74 us | 311.68 us | 667.97 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 3.40 ms | 3.36 ms | 4.33 ms | 5.10 ms |
| run_length_ccl_scan | 3.21 ms | 3.17 ms | 4.07 ms | 4.76 ms |
| run_length_ccl_finalize | 190.77 us | 187.32 us | 274.90 us | 344.70 us |
| run_length_row_scan | 469.56 us | 466.07 us | 591.35 us | 664.35 us |
| run_length_run_emit | 367.45 us | 364.28 us | 468.81 us | 537.91 us |
| run_length_overlap_resolve | 398.50 us | 393.45 us | 510.73 us | 595.80 us |
| run_length_component_stats | 412.19 us | 407.94 us | 529.03 us | 663.40 us |
| run_length_filter | 90.33 us | 89.58 us | 128.30 us | 163.11 us |
| run_length_final_compact | 100.44 us | 98.15 us | 145.44 us | 181.59 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 265.77 us | 256.19 us | 457.89 us | 693.63 us |
| roi_decode | 4.37 us | 4.01 us | 8.22 us | 11.42 us |
| roi_prefilter_candidate_decode_total | 270.31 us | 260.39 us | 467.94 us | 698.06 us |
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
| > 2.50 ms | 200 |
| > 3.00 ms | 198 |
| > 3.50 ms | 161 |
| > 4.00 ms | 78 |
| real max | 5.86 ms |
| diagnostic max without single slowest frame | 5.37 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 0 |
| ccl_bound | 198 |
| roi_bound | 0 |
| mixed | 0 |
| aggregate_under_stage_targets | 0 |
| total | 198 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 0 |
| ccl | 198 |
| roi | 0 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 0 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 0 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 198 |
| avg_zero_quad_area_share | 67.37% |
| avg_zero_quad_time_share | 63.12% |
| frames_zero_quad_area_ge_75pct | 72 |
| frames_zero_quad_time_ge_75pct | 41 |
| avg_zero_quad_rois | 5.32 |

- ROI tail class thresholds: `high_zero_quad` means zero-quad ROI time >= 75.00%; `large_area` means merged ROI area >= 40000 px.

| ROI Tail Class | Over-3ms Frames |
| --- | ---: |
| high_zero_quad | 39 |
| large_area | 5 |
| mixed_high_zero_quad_large_area | 2 |
| mixed_or_moderate | 152 |

| ROI Tail Class | mask_bound | ccl_bound | roi_bound | mixed | aggregate_under_stage_targets |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 0 | 39 | 0 | 0 | 0 |
| large_area | 0 | 5 | 0 | 0 | 0 |
| mixed_high_zero_quad_large_area | 0 | 2 | 0 | 0 | 0 |
| mixed_or_moderate | 0 | 152 | 0 | 0 | 0 |

| ROI Tail Class | Frames | Avg Total | Avg Mask | Avg CCL | Avg ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 39 | 4.26 ms | 262.00 us | 3.71 ms | 291.00 us |
| large_area | 5 | 4.33 ms | 262.00 us | 3.65 ms | 421.00 us |
| mixed_high_zero_quad_large_area | 2 | 4.34 ms | 258.00 us | 3.54 ms | 546.00 us |
| mixed_or_moderate | 152 | 3.84 ms | 265.00 us | 3.32 ms | 251.00 us |

| ROI Tail Class | Frames | P95 Total | P95 Mask | P95 CCL | P95 ROI | Dominant P95 Stage |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| high_zero_quad | 39 | 5.37 ms | 293.00 us | 4.70 ms | 439.00 us | ccl |
| large_area | 5 | 4.84 ms | 266.00 us | 4.17 ms | 479.00 us | ccl |
| mixed_high_zero_quad_large_area | 2 | 4.37 ms | 258.00 us | 3.66 ms | 693.00 us | ccl |
| mixed_or_moderate | 152 | 4.71 ms | 312.00 us | 4.01 ms | 414.00 us | ccl |

| ROI Tail Class | Frames | Max Total | Total Frame | Max Mask | Mask Frame | Max CCL | CCL Frame | Max ROI | ROI Frame | Dominant Max Stage |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| high_zero_quad | 39 | 5.86 ms | 38 | 340.00 us | 29 | 5.10 ms | 38 | 501.00 us | 38 | ccl |
| large_area | 5 | 4.84 ms | 124 | 266.00 us | 124 | 4.17 ms | 124 | 479.00 us | 121 | ccl |
| mixed_high_zero_quad_large_area | 2 | 4.37 ms | 3 | 258.00 us | 3 | 3.66 ms | 116 | 693.00 us | 3 | ccl |
| mixed_or_moderate | 152 | 5.11 ms | 35 | 667.00 us | 0 | 4.63 ms | 39 | 515.00 us | 161 | ccl |

| Stable Dominant Stage | Matching ROI Tail Classes |
| --- | --- |
| mask | none |
| ccl | high_zero_quad, large_area, mixed_high_zero_quad_large_area, mixed_or_moderate |
| roi | none |

| ROI Tail Class | Dominant P95 Stage | Dominant Max Stage | Mismatch |
| --- | --- | --- | --- |
| high_zero_quad | ccl | ccl | no |
| large_area | ccl | ccl | no |
| mixed_high_zero_quad_large_area | ccl | ccl | no |
| mixed_or_moderate | ccl | ccl | no |

| ROI Tail Class | Diagnostic Implementation Implication |
| --- | --- |
| high_zero_quad | Prioritize no-candidate ROI scan/setup reduction; preserve all ROIs and contour outputs. |
| large_area | Prioritize broad ROI row-scan cost and area-proportional work; do not cap or shrink valid ROI coverage. |
| mixed_high_zero_quad_large_area | Prioritize reusable ROI scratch/setup plus row-scan reduction before run-list input experiments. |
| mixed_or_moderate | Treat as distributed pressure; look for common overhead and mask/CCL/ROI shaving rather than class-specific shortcuts. |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 0 | 0.00 | 0.00 | 0 | - | 0.00 | 0.00% | 0.00% | 0.00% | - | 0 |
| ccl_bound | 198 | 7.53 | 20189.84 | 57681 | 121 | 5.32 | 67.37% | 63.12% | 85.61% | 44 | 41 |
| roi_bound | 0 | 0.00 | 0.00 | 0 | - | 0.00 | 0.00% | 0.00% | 0.00% | - | 0 |
| mixed | 0 | 0.00 | 0.00 | 0 | - | 0.00 | 0.00% | 0.00% | 0.00% | - | 0 |
| aggregate_under_stage_targets | 0 | 0.00 | 0.00 | 0 | - | 0.00 | 0.00% | 0.00% | 0.00% | - | 0 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ccl_bound max_area | large_area | 121 | 4.67 ms | 260.00 us | 3.93 ms | 479.00 us | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 6 | 88.21% | 68.47% | 5549 |
| ccl_bound max_zero_quad_time | high_zero_quad | 44 | 4.06 ms | 260.00 us | 3.52 ms | 278.00 us | 18720 | 25.73% | 71.81% | 2.45% | 7 | 18036 | 7 | 18036 | 4794 | 7 | 100.00% | 85.61% | 4328 |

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
| total | 38 | 5.86 ms | 258.00 us | 5.10 ms | 501.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 81.23% | 7905 |
| ccl | 38 | 5.86 ms | 258.00 us | 5.10 ms | 501.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 81.23% | 7905 |
| roi | 3 | 4.37 ms | 258.00 us | 3.42 ms | 693.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 82.25% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 5.86 ms | 5.10 ms | 501.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 5.86 ms | 5.10 ms | 501.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 4.37 ms | 3.42 ms | 693.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 693.00 us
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
- roi_time: 693.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 166.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 23.95% | 31.60% |
| 2 | 148.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.35% | 25.59% |
| 3 | 45.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.49% | 7.12% |
| 4 | 35.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.05% | 5.47% |
| 5 | 34.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 4.90% | 5.21% |
| 6 | 26.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.75% | 4.01% |
| 7 | 25.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.60% | 4.05% |
| 8 | 24.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.46% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 29.22 ms | 82.10% | 367 | 6.37 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 35.59 ms | 26.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 4.02 ms | 63.78% | 72 | 2.28 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 6.30 ms | 46.00 us | 8 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 924.00 us | 70.48% | 2 | 387.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.31 ms | 163.00 us | 6 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 196.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 167.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.48% | 1.06% |
| 3 | 166.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.48% | 1.54% |
| 4 | 163.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.47% | 2.02% |
| 5 | 148.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.43% | 2.45% |
| 6 | 145.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.88% |
| 7 | 138.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.28% |
| 8 | 125.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.36% | 3.65% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 4.37 ms | 693.00 us | 570.00 us | 82.25% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 5.86 ms | 501.00 us | 407.00 us | 81.23% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 49 | 4.58 ms | 439.00 us | 351.00 us | 79.95% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 4 | 199 | 3.77 ms | 475.00 us | 348.00 us | 73.26% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 5 | 20 | 4.55 ms | 486.00 us | 347.00 us | 71.39% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 6 | 117 | 4.29 ms | 465.00 us | 332.00 us | 71.39% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 7 | 27 | 5.00 ms | 435.00 us | 331.00 us | 76.09% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 8 | 28 | 5.37 ms | 422.00 us | 329.00 us | 77.96% | 18067 | 88.97% | 9 | 11 | 20305 | 2 |
| 9 | 121 | 4.67 ms | 479.00 us | 328.00 us | 68.47% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 10 | 116 | 4.32 ms | 399.00 us | 314.00 us | 78.69% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 163 | 3.82 ms | 393.00 us | 308.00 us | 78.37% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 13 | 3.98 ms | 474.00 us | 305.00 us | 64.34% | 27412 | 77.38% | 7 | 9 | 35425 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 570.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 407.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 49 | 351.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 4 | 199 | 348.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 5 | 20 | 347.00 us | 10 | 26715 | 9 | 1 | 0 | small |
| 6 | 117 | 332.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 7 | 27 | 331.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 8 | 28 | 329.00 us | 9 | 18067 | 9 | 0 | 0 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.87 ms | 85.00 us | 33.00 us | 200.00 us |
| 4-7 | 125 | 672 | 1751330 | 21.77 ms | 174.00 us | 32.00 us | 332.00 us |
| 8-11 | 29 | 259 | 639834 | 8.19 ms | 282.00 us | 31.00 us | 570.00 us |
| 12+ | 1 | 12 | 26041 | 331.00 us | 331.00 us | 27.00 us | 331.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 14.17 us | 13.00 us | 25.00 us | 84.00 us | 14.99 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 14.05 us | 13.00 us | 25.00 us | 84.00 us | 14.87 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 14.20 us | 13.00 us | 23.00 us | 98.00 us | 15.03 ms |
| quad_filter | 1.86 us | 2.00 us | 3.00 us | 11.00 us | 1.97 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.3044 |


## Count Equality Against Baseline CSV

- baseline: `metrics/current/component_prefilter_ccl_direct_index_overlap_x86_1280x800_200f.csv`
- baseline_frames: 200
- compared_frames: 200
- mismatches: 0

Counts match for compared frames.


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 50 | 939.77 | 2860 |
| mask_excess_over_stage_target_us | 0 | 0.00 | 0 |
| ccl_excess_over_stage_target_us | 1233 | 2057.31 | 3750 |
| roi_excess_over_stage_target_us | 0 | 0.00 | 0 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 0 |
| ccl | 198 |
| roi | 0 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 5.86 ms | ccl_bound | 258.00 us | 5.10 ms | 501.00 us | -2.86 ms | 842.00 us | -3.75 ms | 499.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.23% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 28 | 5.37 ms | ccl_bound | 248.00 us | 4.70 ms | 422.00 us | -2.37 ms | 852.00 us | -3.35 ms | 578.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 77.96% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 35 | 5.11 ms | ccl_bound | 257.00 us | 4.55 ms | 300.00 us | -2.11 ms | 843.00 us | -3.20 ms | 700.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 70.66% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 37 | 5.08 ms | ccl_bound | 259.00 us | 4.56 ms | 265.00 us | -2.08 ms | 841.00 us | -3.21 ms | 735.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 73.96% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 39 | 5.06 ms | ccl_bound | 258.00 us | 4.63 ms | 176.00 us | -2.06 ms | 842.00 us | -3.28 ms | 824.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.63% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 29 | 5.06 ms | ccl_bound | 340.00 us | 4.51 ms | 209.00 us | -2.06 ms | 760.00 us | -3.16 ms | 791.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.51% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 27 | 5.00 ms | ccl_bound | 293.00 us | 4.27 ms | 435.00 us | -2.00 ms | 807.00 us | -2.92 ms | 565.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 76.09% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 31 | 4.99 ms | ccl_bound | 293.00 us | 4.46 ms | 242.00 us | -1.99 ms | 807.00 us | -3.11 ms | 758.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.85% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 34 | 4.95 ms | ccl_bound | 296.00 us | 4.29 ms | 365.00 us | -1.95 ms | 804.00 us | -2.94 ms | 635.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 60.00% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 30 | 4.95 ms | ccl_bound | 270.00 us | 4.38 ms | 300.00 us | -1.95 ms | 830.00 us | -3.03 ms | 700.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.33% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 36 | 4.92 ms | ccl_bound | 262.00 us | 4.33 ms | 333.00 us | -1.92 ms | 838.00 us | -2.98 ms | 667.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.37% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 33 | 4.88 ms | ccl_bound | 282.00 us | 4.33 ms | 268.00 us | -1.88 ms | 818.00 us | -2.98 ms | 732.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 59.32% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 4.86 ms | ccl_bound | 321.00 us | 4.28 ms | 263.00 us | -1.86 ms | 779.00 us | -2.93 ms | 737.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 60.45% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 4.84 ms | ccl_bound | 266.00 us | 4.17 ms | 403.00 us | -1.84 ms | 834.00 us | -2.82 ms | 597.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.61% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 32 | 4.74 ms | ccl_bound | 262.00 us | 4.34 ms | 141.00 us | -1.74 ms | 838.00 us | -2.99 ms | 859.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 83.68% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 0 | 4.73 ms | ccl_bound | 667.00 us | 3.67 ms | 395.00 us | -1.73 ms | 433.00 us | -2.32 ms | 605.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 68.10% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 171 | 4.71 ms | ccl_bound | 312.00 us | 3.98 ms | 414.00 us | -1.71 ms | 788.00 us | -2.63 ms | 586.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 62.07% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 121 | 4.67 ms | ccl_bound | 260.00 us | 3.93 ms | 479.00 us | -1.67 ms | 840.00 us | -2.58 ms | 521.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.47% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 169 | 4.66 ms | ccl_bound | 255.00 us | 4.01 ms | 395.00 us | -1.66 ms | 845.00 us | -2.66 ms | 605.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.43% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 4.63 ms | ccl_bound | 266.00 us | 4.11 ms | 248.00 us | -1.63 ms | 834.00 us | -2.76 ms | 752.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.04% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 4.73 ms | ccl_bound | 667.00 us | 3.67 ms | 395.00 us | -1.73 ms | 433.00 us | -2.32 ms | 605.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 68.10% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 6 | 3.83 ms | ccl_bound | 408.00 us | 3.22 ms | 200.00 us | -831.00 us | 692.00 us | -1.87 ms | 800.00 us | 2692 | 5 | 5 | 16160 | 4 | 55.81% | 56.50% | 1 | 0 | 16975 | 3163 | 13370 | 442 | 16154 | 14339 | 14339 | 0 | 0 | 527 | 471 |
| 91 | 3.83 ms | ccl_bound | 357.00 us | 3.36 ms | 113.00 us | -833.00 us | 743.00 us | -2.01 ms | 887.00 us | 4830 | 4 | 4 | 9908 | 2 | 55.65% | 49.55% | 2 | 1 | 17386 | 5258 | 11722 | 406 | 16554 | 12596 | 12596 | 0 | 0 | 468 | 428 |
| 128 | 3.77 ms | ccl_bound | 345.00 us | 3.22 ms | 203.00 us | -773.00 us | 755.00 us | -1.87 ms | 797.00 us | 4123 | 5 | 5 | 14079 | 4 | 73.15% | 70.93% | 1 | 1 | 16119 | 4606 | 11055 | 458 | 15301 | 12055 | 12055 | 0 | 0 | 542 | 483 |
| 29 | 5.06 ms | ccl_bound | 340.00 us | 4.51 ms | 209.00 us | -2.06 ms | 760.00 us | -3.16 ms | 791.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.51% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 61 | 4.14 ms | ccl_bound | 326.00 us | 3.56 ms | 260.00 us | -1.14 ms | 774.00 us | -2.21 ms | 740.00 us | 4614 | 7 | 7 | 17614 | 5 | 80.68% | 72.69% | 2 | 1 | 18053 | 5138 | 12427 | 488 | 17245 | 13484 | 13484 | 0 | 0 | 569 | 524 |
| 40 | 4.86 ms | ccl_bound | 321.00 us | 4.28 ms | 263.00 us | -1.86 ms | 779.00 us | -2.93 ms | 737.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 60.45% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 77 | 3.50 ms | ccl_bound | 313.00 us | 2.79 ms | 396.00 us | -503.00 us | 787.00 us | -1.44 ms | 604.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 74.24% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 171 | 4.71 ms | ccl_bound | 312.00 us | 3.98 ms | 414.00 us | -1.71 ms | 788.00 us | -2.63 ms | 586.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 62.07% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 172 | 4.02 ms | ccl_bound | 311.00 us | 3.48 ms | 233.00 us | -1.02 ms | 789.00 us | -2.12 ms | 767.00 us | 5044 | 7 | 7 | 19249 | 4 | 43.21% | 45.92% | 3 | 1 | 18059 | 5558 | 11969 | 532 | 17264 | 13101 | 13101 | 0 | 0 | 600 | 514 |
| 34 | 4.95 ms | ccl_bound | 296.00 us | 4.29 ms | 365.00 us | -1.95 ms | 804.00 us | -2.94 ms | 635.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 60.00% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 59 | 3.88 ms | ccl_bound | 295.00 us | 3.43 ms | 148.00 us | -878.00 us | 805.00 us | -2.08 ms | 852.00 us | 4254 | 5 | 5 | 9566 | 3 | 64.39% | 59.45% | 2 | 0 | 17434 | 4738 | 12237 | 459 | 16621 | 13230 | 13230 | 0 | 0 | 534 | 484 |
| 27 | 5.00 ms | ccl_bound | 293.00 us | 4.27 ms | 435.00 us | -2.00 ms | 807.00 us | -2.92 ms | 565.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 76.09% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 31 | 4.99 ms | ccl_bound | 293.00 us | 4.46 ms | 242.00 us | -1.99 ms | 807.00 us | -3.11 ms | 758.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.85% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 137 | 3.67 ms | ccl_bound | 288.00 us | 3.14 ms | 242.00 us | -673.00 us | 812.00 us | -1.79 ms | 758.00 us | 3830 | 6 | 6 | 18881 | 4 | 60.49% | 54.95% | 2 | 2 | 15809 | 4286 | 11057 | 466 | 14996 | 12042 | 12042 | 0 | 0 | 519 | 456 |
| 19 | 4.35 ms | ccl_bound | 284.00 us | 3.70 ms | 361.00 us | -1.35 ms | 816.00 us | -2.35 ms | 639.00 us | 4210 | 9 | 9 | 26825 | 7 | 93.10% | 77.28% | 2 | 1 | 19270 | 4697 | 14125 | 448 | 18451 | 15118 | 15118 | 0 | 0 | 545 | 487 |
| 68 | 4.11 ms | ccl_bound | 284.00 us | 3.54 ms | 285.00 us | -1.11 ms | 816.00 us | -2.19 ms | 715.00 us | 5284 | 9 | 9 | 19327 | 7 | 81.28% | 73.68% | 2 | 1 | 18358 | 5732 | 12184 | 442 | 17522 | 13124 | 13124 | 0 | 0 | 498 | 448 |
| 33 | 4.88 ms | ccl_bound | 282.00 us | 4.33 ms | 268.00 us | -1.88 ms | 818.00 us | -2.98 ms | 732.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 59.32% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 7 | 3.84 ms | ccl_bound | 281.00 us | 3.19 ms | 365.00 us | -842.00 us | 819.00 us | -1.84 ms | 635.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 82.19% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 112 | 4.41 ms | ccl_bound | 275.00 us | 3.87 ms | 262.00 us | -1.41 ms | 825.00 us | -2.52 ms | 738.00 us | 5611 | 5 | 5 | 22176 | 3 | 70.93% | 68.70% | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 5.86 ms | ccl_bound | 258.00 us | 5.10 ms | 501.00 us | -2.86 ms | 842.00 us | -3.75 ms | 499.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.23% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 28 | 5.37 ms | ccl_bound | 248.00 us | 4.70 ms | 422.00 us | -2.37 ms | 852.00 us | -3.35 ms | 578.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 77.96% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 39 | 5.06 ms | ccl_bound | 258.00 us | 4.63 ms | 176.00 us | -2.06 ms | 842.00 us | -3.28 ms | 824.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.63% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 37 | 5.08 ms | ccl_bound | 259.00 us | 4.56 ms | 265.00 us | -2.08 ms | 841.00 us | -3.21 ms | 735.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 73.96% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 35 | 5.11 ms | ccl_bound | 257.00 us | 4.55 ms | 300.00 us | -2.11 ms | 843.00 us | -3.20 ms | 700.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 70.66% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 29 | 5.06 ms | ccl_bound | 340.00 us | 4.51 ms | 209.00 us | -2.06 ms | 760.00 us | -3.16 ms | 791.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.51% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 4.99 ms | ccl_bound | 293.00 us | 4.46 ms | 242.00 us | -1.99 ms | 807.00 us | -3.11 ms | 758.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.85% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 4.95 ms | ccl_bound | 270.00 us | 4.38 ms | 300.00 us | -1.95 ms | 830.00 us | -3.03 ms | 700.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.33% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 32 | 4.74 ms | ccl_bound | 262.00 us | 4.34 ms | 141.00 us | -1.74 ms | 838.00 us | -2.99 ms | 859.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 83.68% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 33 | 4.88 ms | ccl_bound | 282.00 us | 4.33 ms | 268.00 us | -1.88 ms | 818.00 us | -2.98 ms | 732.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 59.32% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 36 | 4.92 ms | ccl_bound | 262.00 us | 4.33 ms | 333.00 us | -1.92 ms | 838.00 us | -2.98 ms | 667.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.37% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 4.95 ms | ccl_bound | 296.00 us | 4.29 ms | 365.00 us | -1.95 ms | 804.00 us | -2.94 ms | 635.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 60.00% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 40 | 4.86 ms | ccl_bound | 321.00 us | 4.28 ms | 263.00 us | -1.86 ms | 779.00 us | -2.93 ms | 737.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 60.45% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 27 | 5.00 ms | ccl_bound | 293.00 us | 4.27 ms | 435.00 us | -2.00 ms | 807.00 us | -2.92 ms | 565.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 76.09% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 124 | 4.84 ms | ccl_bound | 266.00 us | 4.17 ms | 403.00 us | -1.84 ms | 834.00 us | -2.82 ms | 597.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.61% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 123 | 4.63 ms | ccl_bound | 266.00 us | 4.11 ms | 248.00 us | -1.63 ms | 834.00 us | -2.76 ms | 752.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.04% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 120 | 4.56 ms | ccl_bound | 263.00 us | 4.05 ms | 250.00 us | -1.56 ms | 837.00 us | -2.70 ms | 750.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 81.60% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 169 | 4.66 ms | ccl_bound | 255.00 us | 4.01 ms | 395.00 us | -1.66 ms | 845.00 us | -2.66 ms | 605.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.43% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 50 | 4.45 ms | ccl_bound | 259.00 us | 3.98 ms | 211.00 us | -1.45 ms | 841.00 us | -2.63 ms | 789.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.56% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 168 | 4.58 ms | ccl_bound | 255.00 us | 3.98 ms | 347.00 us | -1.58 ms | 845.00 us | -2.63 ms | 653.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 63.11% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 4.37 ms | ccl_bound | 258.00 us | 3.42 ms | 693.00 us | -1.37 ms | 842.00 us | -2.07 ms | 307.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.25% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 4.18 ms | ccl_bound | 274.00 us | 3.40 ms | 515.00 us | -1.19 ms | 826.00 us | -2.04 ms | 485.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.41% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 5.86 ms | ccl_bound | 258.00 us | 5.10 ms | 501.00 us | -2.86 ms | 842.00 us | -3.75 ms | 499.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.23% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 4.55 ms | ccl_bound | 268.00 us | 3.80 ms | 486.00 us | -1.55 ms | 832.00 us | -2.45 ms | 514.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.39% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 4.67 ms | ccl_bound | 260.00 us | 3.93 ms | 479.00 us | -1.67 ms | 840.00 us | -2.58 ms | 521.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.47% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 199 | 3.77 ms | ccl_bound | 266.00 us | 3.02 ms | 475.00 us | -767.00 us | 834.00 us | -1.68 ms | 525.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.26% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 13 | 3.98 ms | ccl_bound | 258.00 us | 3.25 ms | 474.00 us | -978.00 us | 842.00 us | -1.90 ms | 526.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 64.34% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 5 | 4.31 ms | ccl_bound | 257.00 us | 3.59 ms | 466.00 us | -1.31 ms | 843.00 us | -2.24 ms | 534.00 us | 2901 | 9 | 9 | 23413 | 7 | 64.18% | 60.94% | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 117 | 4.29 ms | ccl_bound | 265.00 us | 3.56 ms | 465.00 us | -1.29 ms | 835.00 us | -2.21 ms | 535.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 71.39% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 4.33 ms | ccl_bound | 264.00 us | 3.61 ms | 457.00 us | -1.33 ms | 836.00 us | -2.26 ms | 543.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.72% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 49 | 4.58 ms | ccl_bound | 260.00 us | 3.88 ms | 439.00 us | -1.57 ms | 840.00 us | -2.53 ms | 561.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.95% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 5.00 ms | ccl_bound | 293.00 us | 4.27 ms | 435.00 us | -2.00 ms | 807.00 us | -2.92 ms | 565.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 76.09% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 165 | 3.90 ms | ccl_bound | 255.00 us | 3.22 ms | 423.00 us | -896.00 us | 845.00 us | -1.87 ms | 577.00 us | 4035 | 11 | 11 | 27423 | 7 | 65.87% | 58.86% | 4 | 2 | 15847 | 4556 | 10787 | 504 | 15028 | 11882 | 11882 | 0 | 0 | 591 | 521 |
| 28 | 5.37 ms | ccl_bound | 248.00 us | 4.70 ms | 422.00 us | -2.37 ms | 852.00 us | -3.35 ms | 578.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 77.96% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 171 | 4.71 ms | ccl_bound | 312.00 us | 3.98 ms | 414.00 us | -1.71 ms | 788.00 us | -2.63 ms | 586.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 62.07% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 150 | 3.53 ms | ccl_bound | 257.00 us | 2.86 ms | 410.00 us | -527.00 us | 843.00 us | -1.51 ms | 590.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 72.19% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 124 | 4.84 ms | ccl_bound | 266.00 us | 4.17 ms | 403.00 us | -1.84 ms | 834.00 us | -2.82 ms | 597.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.61% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 116 | 4.32 ms | ccl_bound | 258.00 us | 3.66 ms | 399.00 us | -1.32 ms | 842.00 us | -2.31 ms | 601.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 78.69% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 130 | 3.81 ms | ccl_bound | 263.00 us | 3.15 ms | 399.00 us | -809.00 us | 837.00 us | -1.80 ms | 601.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 60.90% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 153 | 4.20 ms | ccl_bound | 250.00 us | 3.55 ms | 397.00 us | -1.20 ms | 850.00 us | -2.20 ms | 603.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 65.99% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 4.67 ms | ccl_bound | 260.00 us | 3.93 ms | 479.00 us | -1.67 ms | 840.00 us | -2.58 ms | 521.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 68.47% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 4.37 ms | ccl_bound | 258.00 us | 3.42 ms | 693.00 us | -1.37 ms | 842.00 us | -2.07 ms | 307.00 us | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 82.25% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 4.29 ms | ccl_bound | 265.00 us | 3.56 ms | 465.00 us | -1.29 ms | 835.00 us | -2.21 ms | 535.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 71.39% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 4.84 ms | ccl_bound | 266.00 us | 4.17 ms | 403.00 us | -1.84 ms | 834.00 us | -2.82 ms | 597.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.61% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 3.81 ms | ccl_bound | 263.00 us | 3.15 ms | 399.00 us | -809.00 us | 837.00 us | -1.80 ms | 601.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 60.90% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 4.07 ms | ccl_bound | 260.00 us | 3.44 ms | 363.00 us | -1.07 ms | 840.00 us | -2.10 ms | 637.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 55.09% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 4.32 ms | ccl_bound | 258.00 us | 3.66 ms | 399.00 us | -1.32 ms | 842.00 us | -2.31 ms | 601.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 78.69% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 4.18 ms | ccl_bound | 274.00 us | 3.40 ms | 515.00 us | -1.19 ms | 826.00 us | -2.04 ms | 485.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 39.41% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 3.56 ms | ccl_bound | 257.00 us | 2.97 ms | 331.00 us | -557.00 us | 843.00 us | -1.62 ms | 669.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 59.81% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.77 ms | ccl_bound | 266.00 us | 3.02 ms | 475.00 us | -767.00 us | 834.00 us | -1.68 ms | 525.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 73.26% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 4.33 ms | ccl_bound | 264.00 us | 3.61 ms | 457.00 us | -1.33 ms | 836.00 us | -2.26 ms | 543.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 17.72% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.98 ms | ccl_bound | 258.00 us | 3.25 ms | 474.00 us | -978.00 us | 842.00 us | -1.90 ms | 526.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 64.34% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.92 ms | ccl_bound | 262.00 us | 3.26 ms | 393.00 us | -917.00 us | 838.00 us | -1.91 ms | 607.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 55.47% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 4.55 ms | ccl_bound | 268.00 us | 3.80 ms | 486.00 us | -1.55 ms | 832.00 us | -2.45 ms | 514.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 71.39% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 4.58 ms | ccl_bound | 260.00 us | 3.88 ms | 439.00 us | -1.57 ms | 840.00 us | -2.53 ms | 561.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 79.95% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 5.86 ms | ccl_bound | 258.00 us | 5.10 ms | 501.00 us | -2.86 ms | 842.00 us | -3.75 ms | 499.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.23% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 3.84 ms | ccl_bound | 281.00 us | 3.19 ms | 365.00 us | -842.00 us | 819.00 us | -1.84 ms | 635.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 82.19% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 3.53 ms | ccl_bound | 257.00 us | 2.86 ms | 410.00 us | -527.00 us | 843.00 us | -1.51 ms | 590.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 72.19% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 3.58 ms | ccl_bound | 257.00 us | 3.03 ms | 298.00 us | -585.00 us | 843.00 us | -1.68 ms | 702.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 50.33% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 4.66 ms | ccl_bound | 255.00 us | 4.01 ms | 395.00 us | -1.66 ms | 845.00 us | -2.66 ms | 605.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.43% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 5.86 ms | ccl_bound | 258.00 us | 5.10 ms | 501.00 us | -2.86 ms | 842.00 us | -3.75 ms | 499.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.23% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 5.06 ms | ccl_bound | 258.00 us | 4.63 ms | 176.00 us | -2.06 ms | 842.00 us | -3.28 ms | 824.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.63% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 5.37 ms | ccl_bound | 248.00 us | 4.70 ms | 422.00 us | -2.37 ms | 852.00 us | -3.35 ms | 578.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 77.96% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 5.06 ms | ccl_bound | 340.00 us | 4.51 ms | 209.00 us | -2.06 ms | 760.00 us | -3.16 ms | 791.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.51% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 5.08 ms | ccl_bound | 259.00 us | 4.56 ms | 265.00 us | -2.08 ms | 841.00 us | -3.21 ms | 735.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 73.96% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 4.99 ms | ccl_bound | 293.00 us | 4.46 ms | 242.00 us | -1.99 ms | 807.00 us | -3.11 ms | 758.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.85% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 4.66 ms | ccl_bound | 255.00 us | 4.01 ms | 395.00 us | -1.66 ms | 845.00 us | -2.66 ms | 605.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.43% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 4.95 ms | ccl_bound | 270.00 us | 4.38 ms | 300.00 us | -1.95 ms | 830.00 us | -3.03 ms | 700.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.33% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 4.86 ms | ccl_bound | 321.00 us | 4.28 ms | 263.00 us | -1.86 ms | 779.00 us | -2.93 ms | 737.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 60.45% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 4.84 ms | ccl_bound | 266.00 us | 4.17 ms | 403.00 us | -1.84 ms | 834.00 us | -2.82 ms | 597.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.61% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 4.58 ms | ccl_bound | 255.00 us | 3.98 ms | 347.00 us | -1.58 ms | 845.00 us | -2.63 ms | 653.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 63.11% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 4.74 ms | ccl_bound | 262.00 us | 4.34 ms | 141.00 us | -1.74 ms | 838.00 us | -2.99 ms | 859.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 83.68% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 4.63 ms | ccl_bound | 266.00 us | 4.11 ms | 248.00 us | -1.63 ms | 834.00 us | -2.76 ms | 752.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.04% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 4.53 ms | ccl_bound | 256.00 us | 3.97 ms | 298.00 us | -1.53 ms | 844.00 us | -2.62 ms | 702.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 48.32% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 5.00 ms | ccl_bound | 293.00 us | 4.27 ms | 435.00 us | -2.00 ms | 807.00 us | -2.92 ms | 565.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 76.09% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 4.92 ms | ccl_bound | 262.00 us | 4.33 ms | 333.00 us | -1.92 ms | 838.00 us | -2.98 ms | 667.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.37% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 4.71 ms | ccl_bound | 312.00 us | 3.98 ms | 414.00 us | -1.71 ms | 788.00 us | -2.63 ms | 586.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 62.07% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 4.56 ms | ccl_bound | 263.00 us | 4.05 ms | 250.00 us | -1.56 ms | 837.00 us | -2.70 ms | 750.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 81.60% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 5.11 ms | ccl_bound | 257.00 us | 4.55 ms | 300.00 us | -2.11 ms | 843.00 us | -3.20 ms | 700.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 70.66% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 4.88 ms | ccl_bound | 282.00 us | 4.33 ms | 268.00 us | -1.88 ms | 818.00 us | -2.98 ms | 732.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 59.32% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 5.86 ms | ccl_bound | 258.00 us | 5.10 ms | 501.00 us | -2.86 ms | 842.00 us | -3.75 ms | 499.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 81.23% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 5.06 ms | ccl_bound | 258.00 us | 4.63 ms | 176.00 us | -2.06 ms | 842.00 us | -3.28 ms | 824.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 63.63% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 5.37 ms | ccl_bound | 248.00 us | 4.70 ms | 422.00 us | -2.37 ms | 852.00 us | -3.35 ms | 578.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 77.96% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 5.08 ms | ccl_bound | 259.00 us | 4.56 ms | 265.00 us | -2.08 ms | 841.00 us | -3.21 ms | 735.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 73.96% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 5.06 ms | ccl_bound | 340.00 us | 4.51 ms | 209.00 us | -2.06 ms | 760.00 us | -3.16 ms | 791.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 77.51% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 4.99 ms | ccl_bound | 293.00 us | 4.46 ms | 242.00 us | -1.99 ms | 807.00 us | -3.11 ms | 758.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 76.85% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 4.95 ms | ccl_bound | 270.00 us | 4.38 ms | 300.00 us | -1.95 ms | 830.00 us | -3.03 ms | 700.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 84.33% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 5.00 ms | ccl_bound | 293.00 us | 4.27 ms | 435.00 us | -2.00 ms | 807.00 us | -2.92 ms | 565.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 76.09% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 5.11 ms | ccl_bound | 257.00 us | 4.55 ms | 300.00 us | -2.11 ms | 843.00 us | -3.20 ms | 700.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 70.66% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 4.74 ms | ccl_bound | 262.00 us | 4.34 ms | 141.00 us | -1.74 ms | 838.00 us | -2.99 ms | 859.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 83.68% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 4.92 ms | ccl_bound | 262.00 us | 4.33 ms | 333.00 us | -1.92 ms | 838.00 us | -2.98 ms | 667.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 78.37% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 4.95 ms | ccl_bound | 296.00 us | 4.29 ms | 365.00 us | -1.95 ms | 804.00 us | -2.94 ms | 635.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 60.00% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 4.88 ms | ccl_bound | 282.00 us | 4.33 ms | 268.00 us | -1.88 ms | 818.00 us | -2.98 ms | 732.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 59.32% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 4.86 ms | ccl_bound | 321.00 us | 4.28 ms | 263.00 us | -1.86 ms | 779.00 us | -2.93 ms | 737.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 60.45% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 4.84 ms | ccl_bound | 266.00 us | 4.17 ms | 403.00 us | -1.84 ms | 834.00 us | -2.82 ms | 597.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 18.61% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 4.66 ms | ccl_bound | 255.00 us | 4.01 ms | 395.00 us | -1.66 ms | 845.00 us | -2.66 ms | 605.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 54.43% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 4.63 ms | ccl_bound | 266.00 us | 4.11 ms | 248.00 us | -1.63 ms | 834.00 us | -2.76 ms | 752.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 56.04% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 4.45 ms | ccl_bound | 259.00 us | 3.98 ms | 211.00 us | -1.45 ms | 841.00 us | -2.63 ms | 789.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 71.56% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 4.56 ms | ccl_bound | 263.00 us | 4.05 ms | 250.00 us | -1.56 ms | 837.00 us | -2.70 ms | 750.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 81.60% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 4.47 ms | ccl_bound | 260.00 us | 3.97 ms | 248.00 us | -1.48 ms | 840.00 us | -2.62 ms | 752.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 68.14% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

