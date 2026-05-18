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
| estimated_total | 3.45 ms | 3.46 ms | 4.17 ms | 4.91 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.26 ms | 1.24 ms | 1.36 ms | 1.79 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.24 ms | 1.22 ms | 1.51 ms | 1.79 ms |
| run_length_ccl_scan | 1.21 ms | 1.19 ms | 1.47 ms | 1.75 ms |
| run_length_ccl_finalize | 28.51 us | 27.78 us | 38.11 us | 63.85 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 28.51 us | 27.78 us | 38.11 us | 63.85 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 954.29 us | 925.93 us | 1.62 ms | 2.48 ms |
| roi_decode | 12.81 us | 12.11 us | 23.96 us | 36.92 us |
| roi_prefilter_candidate_decode_total | 967.50 us | 933.04 us | 1.63 ms | 2.49 ms |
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
| > 3.00 ms | 173 |
| > 3.50 ms | 88 |
| > 4.00 ms | 17 |
| real max | 4.91 ms |
| diagnostic max without single slowest frame | 4.83 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 64 |
| ccl_bound | 0 |
| roi_bound | 0 |
| mixed | 109 |
| aggregate_under_stage_targets | 0 |
| total | 173 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 64 |
| ccl | 0 |
| roi | 0 |
| mask+ccl | 30 |
| mask+roi | 61 |
| ccl+roi | 0 |
| mask+ccl+roi | 18 |
| aggregate_under_stage_targets | 0 |

| Over-3ms Zero-Quad ROI Summary | Value |
| --- | ---: |
| frames | 173 |
| avg_zero_quad_area_share | 69.92% |
| avg_zero_quad_time_share | 71.28% |
| frames_zero_quad_area_ge_75pct | 70 |
| frames_zero_quad_time_ge_75pct | 74 |
| avg_zero_quad_rois | 5.69 |

- ROI tail class thresholds: `high_zero_quad` means zero-quad ROI time >= 75.00%; `large_area` means merged ROI area >= 40000 px.

| ROI Tail Class | Over-3ms Frames |
| --- | ---: |
| high_zero_quad | 70 |
| large_area | 3 |
| mixed_high_zero_quad_large_area | 4 |
| mixed_or_moderate | 96 |

| ROI Tail Class | mask_bound | ccl_bound | roi_bound | mixed | aggregate_under_stage_targets |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 19 | 0 | 0 | 51 | 0 |
| large_area | 0 | 0 | 0 | 3 | 0 |
| mixed_high_zero_quad_large_area | 0 | 0 | 0 | 4 | 0 |
| mixed_or_moderate | 45 | 0 | 0 | 51 | 0 |

| ROI Tail Class | Frames | Avg Total | Avg Mask | Avg CCL | Avg ROI |
| --- | ---: | ---: | ---: | ---: | ---: |
| high_zero_quad | 70 | 3.61 ms | 1.26 ms | 1.29 ms | 1.06 ms |
| large_area | 3 | 3.88 ms | 1.27 ms | 1.28 ms | 1.33 ms |
| mixed_high_zero_quad_large_area | 4 | 4.33 ms | 1.23 ms | 1.30 ms | 1.80 ms |
| mixed_or_moderate | 96 | 3.45 ms | 1.26 ms | 1.23 ms | 950.00 us |

| ROI Tail Class | Frames | P95 Total | P95 Mask | P95 CCL | P95 ROI | Dominant P95 Stage |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| high_zero_quad | 70 | 4.32 ms | 1.34 ms | 1.55 ms | 1.66 ms | roi |
| large_area | 3 | 4.17 ms | 1.31 ms | 1.47 ms | 1.39 ms | ccl |
| mixed_high_zero_quad_large_area | 4 | 4.91 ms | 1.27 ms | 1.41 ms | 2.48 ms | roi |
| mixed_or_moderate | 96 | 4.07 ms | 1.37 ms | 1.46 ms | 1.42 ms | ccl |

| ROI Tail Class | Frames | Max Total | Total Frame | Max Mask | Mask Frame | Max CCL | CCL Frame | Max ROI | ROI Frame | Dominant Max Stage |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| high_zero_quad | 70 | 4.83 ms | 38 | 1.57 ms | 100 | 1.79 ms | 38 | 1.87 ms | 199 | roi |
| large_area | 3 | 4.17 ms | 124 | 1.31 ms | 124 | 1.47 ms | 124 | 1.39 ms | 124 | ccl |
| mixed_high_zero_quad_large_area | 4 | 4.91 ms | 3 | 1.27 ms | 3 | 1.41 ms | 121 | 2.48 ms | 3 | roi |
| mixed_or_moderate | 96 | 4.41 ms | 161 | 1.79 ms | 187 | 1.63 ms | 39 | 1.89 ms | 161 | roi |

| Stable Dominant Stage | Matching ROI Tail Classes |
| --- | --- |
| mask | none |
| ccl | large_area |
| roi | high_zero_quad, mixed_high_zero_quad_large_area |

| ROI Tail Class | Dominant P95 Stage | Dominant Max Stage | Mismatch |
| --- | --- | --- | --- |
| high_zero_quad | roi | roi | no |
| large_area | ccl | ccl | no |
| mixed_high_zero_quad_large_area | roi | roi | no |
| mixed_or_moderate | ccl | roi | yes |

| ROI Tail Class | Diagnostic Implementation Implication |
| --- | --- |
| high_zero_quad | Prioritize no-candidate ROI scan/setup reduction; preserve all ROIs and contour outputs. |
| large_area | Prioritize broad ROI row-scan cost and area-proportional work; do not cap or shrink valid ROI coverage. |
| mixed_high_zero_quad_large_area | Prioritize reusable ROI scratch/setup plus row-scan reduction before run-list input experiments. |
| mixed_or_moderate | Treat as distributed pressure; look for common overhead and mask/CCL/ROI shaving rather than class-specific shortcuts. |

| Cause | Frames | Avg ROIs | Avg Merged Area | Max Merged Area | Max Area Frame | Avg Zero-Quad ROIs | Avg Zero-Quad Area | Avg Zero-Quad Time | Max Zero-Quad Time | Max Time Frame | Frames Time >= 75% |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound | 64 | 6.67 | 16686.88 | 25638 | 186 | 4.48 | 64.03% | 67.74% | 92.22% | 42 | 19 |
| ccl_bound | 0 | 0.00 | 0.00 | 0 | - | 0.00 | 0.00% | 0.00% | 0.00% | - | 0 |
| roi_bound | 0 | 0.00 | 0.00 | 0 | - | 0.00 | 0.00% | 0.00% | 0.00% | - | 0 |
| mixed | 109 | 8.68 | 24115.35 | 57681 | 121 | 6.40 | 73.38% | 73.36% | 92.47% | 44 | 55 |
| aggregate_under_stage_targets | 0 | 0.00 | 0.00 | 0 | - | 0.00 | 0.00% | 0.00% | 0.00% | - | 0 |

## Per-Cause Max Frame Attribution

| Kind | ROI Tail Class | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Components |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| mask_bound max_area | mixed_or_moderate | 186 | 3.38 ms | 1.24 ms | 1.15 ms | 988.00 us | 16435 | 26.66% | 70.09% | 3.24% | 7 | 25638 | 7 | 25638 | 5247 | 3 | 42.10% | 48.78% | 3836 |
| mask_bound max_zero_quad_time | high_zero_quad | 42 | 3.42 ms | 1.23 ms | 1.31 ms | 875.00 us | 19010 | 27.68% | 69.85% | 2.46% | 7 | 14681 | 7 | 14681 | 3248 | 7 | 100.00% | 92.22% | 4747 |
| mixed max_area | mixed_high_zero_quad_large_area | 121 | 4.29 ms | 1.22 ms | 1.41 ms | 1.67 ms | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 6 | 88.21% | 77.47% | 5549 |
| mixed max_zero_quad_time | high_zero_quad | 44 | 3.62 ms | 1.27 ms | 1.30 ms | 1.05 ms | 18720 | 25.73% | 71.81% | 2.45% | 7 | 18036 | 7 | 18036 | 4794 | 7 | 100.00% | 92.47% | 4328 |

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
| total | 3 | 4.91 ms | 1.27 ms | 1.16 ms | 2.48 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 89.17% | 2748 |
| ccl | 38 | 4.83 ms | 1.25 ms | 1.79 ms | 1.78 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 11 | 93.05% | 87.72% | 7905 |
| roi | 3 | 4.91 ms | 1.27 ms | 1.16 ms | 2.48 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 11 | 96.59% | 89.17% | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 4.91 ms | 1.16 ms | 2.48 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 4.83 ms | 1.79 ms | 1.78 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 4.91 ms | 1.16 ms | 2.48 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 4.91 ms | 1.27 ms | 1.16 ms | 2.48 ms | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 89.17% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 4.41 ms | 1.28 ms | 1.23 ms | 1.89 ms | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 42.87% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 4.21 ms | 1.23 ms | 1.10 ms | 1.87 ms | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 79.60% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 20 | 4.32 ms | 1.27 ms | 1.31 ms | 1.74 ms | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 77.20% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 13 | 4.30 ms | 1.44 ms | 1.15 ms | 1.71 ms | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 69.67% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 121 | 4.29 ms | 1.22 ms | 1.41 ms | 1.67 ms | 12 | 62970 | 8 | 57681 | 7210 | 38640 | 6 | 88.21% | 77.47% | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 49 | 4.35 ms | 1.29 ms | 1.40 ms | 1.66 ms | 11 | 30573 | 11 | 30573 | 2779 | 5056 | 9 | 91.53% | 86.68% | 2 | 5247 | 20388 | 28.40% | 69.14% | 2.44% |
| 117 | 4.15 ms | 1.22 ms | 1.31 ms | 1.62 ms | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 80.57% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 160 | 4.10 ms | 1.23 ms | 1.25 ms | 1.62 ms | 9 | 36760 | 8 | 35434 | 4429 | 19440 | 3 | 14.62% | 19.64% | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 27 | 4.33 ms | 1.24 ms | 1.52 ms | 1.57 ms | 14 | 28606 | 14 | 28606 | 2043 | 3306 | 12 | 91.03% | 85.09% | 2 | 5958 | 22255 | 29.43% | 68.13% | 2.43% |
| 163 | 3.96 ms | 1.26 ms | 1.19 ms | 1.51 ms | 10 | 28709 | 10 | 28709 | 2870 | 7242 | 9 | 92.00% | 85.79% | 1 | 4382 | 16354 | 30.24% | 66.46% | 3.28% |
| 150 | 3.82 ms | 1.23 ms | 1.09 ms | 1.50 ms | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 80.54% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 153 | 4.03 ms | 1.24 ms | 1.31 ms | 1.48 ms | 11 | 28666 | 11 | 28666 | 2606 | 4200 | 8 | 66.13% | 72.03% | 3 | 5102 | 18634 | 30.62% | 66.36% | 3.01% |
| 116 | 3.98 ms | 1.23 ms | 1.32 ms | 1.43 ms | 6 | 40701 | 6 | 40701 | 6783 | 28270 | 6 | 100.00% | 89.30% | 0 | 5045 | 18987 | 29.55% | 67.74% | 2.70% |
| 157 | 3.88 ms | 1.25 ms | 1.21 ms | 1.42 ms | 12 | 34474 | 12 | 34474 | 2872 | 11520 | 7 | 65.89% | 63.04% | 5 | 4482 | 16723 | 29.73% | 67.46% | 2.79% |
| 77 | 3.70 ms | 1.24 ms | 1.05 ms | 1.41 ms | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 82.17% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |
| 9 | 3.76 ms | 1.23 ms | 1.15 ms | 1.38 ms | 10 | 24264 | 10 | 24264 | 2426 | 3780 | 9 | 95.93% | 89.39% | 1 | 3014 | 17250 | 20.67% | 76.50% | 2.82% |
| 130 | 3.77 ms | 1.26 ms | 1.14 ms | 1.37 ms | 9 | 43921 | 9 | 43921 | 4880 | 26565 | 6 | 81.18% | 69.87% | 3 | 3807 | 15991 | 27.62% | 68.76% | 3.61% |
| 70 | 3.84 ms | 1.25 ms | 1.23 ms | 1.37 ms | 10 | 25338 | 10 | 25338 | 2533 | 3900 | 9 | 91.28% | 86.97% | 1 | 4667 | 17116 | 29.84% | 67.72% | 2.43% |
| 7 | 3.72 ms | 1.25 ms | 1.11 ms | 1.36 ms | 10 | 30125 | 10 | 30125 | 3012 | 13260 | 10 | 100.00% | 90.76% | 0 | 2854 | 16830 | 19.76% | 77.62% | 2.60% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 2.48 ms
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
- roi_time: 2.48 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 638.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 25.77% | 31.60% |
| 2 | 527.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.29% | 25.59% |
| 3 | 185.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.47% | 7.12% |
| 4 | 144.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.81% | 5.47% |
| 5 | 143.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.77% | 5.21% |
| 6 | 109.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 4.40% | 4.01% |
| 7 | 100.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 4.04% | 4.05% |
| 8 | 98.00 us | 1974 | 415 | 21.02% | 92 | 372 | 2 | 40 | 0 | 3.95% | 3.81% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 115.36 ms | 81.75% | 367 | 25.74 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 141.10 ms | 103.00 us | 46 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 16.20 ms | 63.57% | 72 | 9.28 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 25.47 ms | 190.00 us | 33 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 3.68 ms | 69.81% | 2 | 1.59 ms | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 5.28 ms | 659.00 us | 24 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 778.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.57% | 0.57% |
| 2 | 686.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 1.08% |
| 3 | 657.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.48% | 1.56% |
| 4 | 638.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.47% | 2.04% |
| 5 | 569.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 2.46% |
| 6 | 535.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.39% | 2.85% |
| 7 | 527.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.38% | 3.24% |
| 8 | 476.00 us | 12400 | 3413 | 27.52% | 754 | 3318 | 2 | 98 | 0.35% | 3.59% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 4.91 ms | 2.48 ms | 2.21 ms | 89.17% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 4.83 ms | 1.78 ms | 1.56 ms | 87.72% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 4.21 ms | 1.87 ms | 1.49 ms | 79.60% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 49 | 4.35 ms | 1.66 ms | 1.44 ms | 86.68% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 5 | 20 | 4.32 ms | 1.74 ms | 1.34 ms | 77.20% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 6 | 27 | 4.33 ms | 1.57 ms | 1.34 ms | 85.09% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 7 | 117 | 4.15 ms | 1.62 ms | 1.31 ms | 80.57% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 8 | 121 | 4.29 ms | 1.67 ms | 1.29 ms | 77.47% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 9 | 163 | 3.96 ms | 1.51 ms | 1.29 ms | 85.79% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 10 | 116 | 3.98 ms | 1.43 ms | 1.28 ms | 89.30% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 7 | 3.72 ms | 1.36 ms | 1.24 ms | 90.76% | 30125 | 100.00% | 10 | 10 | 30125 | 0 |
| 12 | 9 | 3.76 ms | 1.38 ms | 1.23 ms | 89.39% | 23278 | 95.93% | 9 | 10 | 24264 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 2.21 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 1.56 ms | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 1.49 ms | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 49 | 1.44 ms | 9 | 27985 | 6 | 3 | 0 | small |
| 5 | 20 | 1.34 ms | 10 | 26715 | 9 | 1 | 0 | small |
| 6 | 27 | 1.34 ms | 12 | 26041 | 12 | 0 | 0 | small |
| 7 | 117 | 1.31 ms | 6 | 38988 | 5 | 0 | 1 | small |
| 8 | 121 | 1.29 ms | 6 | 50883 | 5 | 0 | 1 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 15.40 ms | 342.00 us | 133.00 us | 781.00 us |
| 4-7 | 125 | 672 | 1751330 | 86.11 ms | 688.00 us | 128.00 us | 1.31 ms |
| 8-11 | 29 | 259 | 639834 | 32.40 ms | 1.12 ms | 125.00 us | 2.21 ms |
| 12+ | 1 | 12 | 26041 | 1.34 ms | 1.34 ms | 111.00 us | 1.34 ms |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 77.02 us | 69.00 us | 134.00 us | 470.00 us | 81.49 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 76.62 us | 69.00 us | 134.00 us | 469.00 us | 81.07 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 43.10 us | 40.00 us | 71.00 us | 292.00 us | 45.60 ms |
| quad_filter | 3.10 us | 3.00 us | 6.00 us | 27.00 us | 3.28 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2915 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 5 | 542.40 | 1905 |
| mask_excess_over_stage_target_us | 114 | 161.96 | 689 |
| ccl_excess_over_stage_target_us | 0 | 25.82 | 444 |
| roi_excess_over_stage_target_us | 0 | 133.63 | 1475 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 110 |
| ccl | 7 |
| roi | 56 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 4.91 ms | mixed | 1.27 ms | 1.16 ms | 2.48 ms | -1.91 ms | -169.00 us | 190.00 us | -1.48 ms | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 89.17% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 38 | 4.83 ms | mixed | 1.25 ms | 1.79 ms | 1.78 ms | -1.83 ms | -150.00 us | -444.00 us | -784.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 87.72% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 161 | 4.41 ms | mixed | 1.28 ms | 1.23 ms | 1.89 ms | -1.41 ms | -181.00 us | 120.00 us | -894.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 42.87% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 49 | 4.35 ms | mixed | 1.29 ms | 1.40 ms | 1.66 ms | -1.35 ms | -191.00 us | -47.00 us | -660.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 86.68% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 4.33 ms | mixed | 1.24 ms | 1.52 ms | 1.57 ms | -1.33 ms | -135.00 us | -172.00 us | -570.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 85.09% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 20 | 4.32 ms | mixed | 1.27 ms | 1.31 ms | 1.74 ms | -1.32 ms | -172.00 us | 44.00 us | -737.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 77.20% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 4.30 ms | mixed | 1.44 ms | 1.15 ms | 1.71 ms | -1.30 ms | -338.00 us | 197.00 us | -708.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 69.67% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 121 | 4.29 ms | mixed | 1.22 ms | 1.41 ms | 1.67 ms | -1.29 ms | -117.00 us | -57.00 us | -669.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 77.47% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 199 | 4.21 ms | mixed | 1.23 ms | 1.10 ms | 1.87 ms | -1.21 ms | -129.00 us | 247.00 us | -873.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 79.60% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 124 | 4.17 ms | mixed | 1.31 ms | 1.47 ms | 1.39 ms | -1.17 ms | -211.00 us | -121.00 us | -388.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 20.10% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 117 | 4.15 ms | mixed | 1.22 ms | 1.31 ms | 1.62 ms | -1.15 ms | -122.00 us | 43.00 us | -622.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 80.57% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 4.10 ms | mixed | 1.23 ms | 1.25 ms | 1.62 ms | -1.10 ms | -131.00 us | 98.00 us | -619.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.64% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 34 | 4.09 ms | mixed | 1.34 ms | 1.50 ms | 1.24 ms | -1.09 ms | -242.00 us | -151.00 us | -244.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 67.76% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 169 | 4.07 ms | mixed | 1.22 ms | 1.45 ms | 1.41 ms | -1.07 ms | -123.00 us | -95.00 us | -405.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 59.85% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 0 | 4.05 ms | mixed | 1.52 ms | 1.32 ms | 1.20 ms | -1.05 ms | -425.00 us | 25.00 us | -203.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 77.63% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 153 | 4.03 ms | mixed | 1.24 ms | 1.31 ms | 1.48 ms | -1.03 ms | -135.00 us | 36.00 us | -477.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 72.03% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 28 | 4.02 ms | mixed | 1.26 ms | 1.59 ms | 1.17 ms | -1.02 ms | -161.00 us | -238.00 us | -166.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 83.87% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 164 | 3.99 ms | mixed | 1.44 ms | 1.16 ms | 1.39 ms | -988.00 us | -341.00 us | 189.00 us | -385.00 us | 4197 | 11 | 11 | 28866 | 9 | 81.06% | 79.20% | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |
| 116 | 3.98 ms | mixed | 1.23 ms | 1.32 ms | 1.43 ms | -979.00 us | -126.00 us | 28.00 us | -430.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 89.30% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 163 | 3.96 ms | mixed | 1.26 ms | 1.19 ms | 1.51 ms | -960.00 us | -161.00 us | 159.00 us | -506.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 85.79% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 187 | 3.64 ms | mask_bound | 1.79 ms | 1.19 ms | 659.00 us | -637.00 us | -689.00 us | 162.00 us | 341.00 us | 3770 | 5 | 5 | 15872 | 3 | 48.23% | 58.27% | 2 | 2 | 16243 | 4298 | 11435 | 510 | 15422 | 12554 | 12554 | 0 | 0 | 609 | 528 |
| 100 | 3.69 ms | mixed | 1.57 ms | 1.03 ms | 1.10 ms | -692.00 us | -468.00 us | 324.00 us | -96.00 us | 2943 | 9 | 9 | 21929 | 7 | 72.91% | 76.73% | 2 | 2 | 13495 | 3361 | 9750 | 384 | 12675 | 10599 | 10599 | 0 | 0 | 465 | 418 |
| 0 | 4.05 ms | mixed | 1.52 ms | 1.32 ms | 1.20 ms | -1.05 ms | -425.00 us | 25.00 us | -203.00 us | 3389 | 9 | 9 | 21944 | 7 | 81.39% | 77.63% | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 164 | 3.99 ms | mixed | 1.44 ms | 1.16 ms | 1.39 ms | -988.00 us | -341.00 us | 189.00 us | -385.00 us | 4197 | 11 | 11 | 28866 | 9 | 81.06% | 79.20% | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |
| 13 | 4.30 ms | mixed | 1.44 ms | 1.15 ms | 1.71 ms | -1.30 ms | -338.00 us | 197.00 us | -708.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 69.67% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 189 | 3.24 ms | mask_bound | 1.44 ms | 1.14 ms | 670.00 us | -244.00 us | -335.00 us | 212.00 us | 330.00 us | 3553 | 4 | 4 | 17083 | 2 | 51.22% | 61.94% | 2 | 2 | 15741 | 4130 | 11068 | 543 | 14932 | 12272 | 12272 | 0 | 0 | 661 | 577 |
| 139 | 3.42 ms | mixed | 1.41 ms | 1.45 ms | 555.00 us | -417.00 us | -309.00 us | -102.00 us | 445.00 us | 5458 | 5 | 5 | 13406 | 2 | 31.64% | 37.29% | 3 | 1 | 18738 | 5967 | 12264 | 507 | 17936 | 13340 | 13340 | 0 | 0 | 569 | 509 |
| 176 | 3.60 ms | mixed | 1.37 ms | 1.11 ms | 1.12 ms | -603.00 us | -273.00 us | 237.00 us | -116.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 55.73% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 151 | 3.67 ms | mixed | 1.37 ms | 1.06 ms | 1.24 ms | -667.00 us | -267.00 us | 290.00 us | -239.00 us | 3166 | 12 | 12 | 26367 | 8 | 55.85% | 60.29% | 4 | 1 | 14787 | 3689 | 10583 | 515 | 13977 | 11698 | 11698 | 0 | 0 | 600 | 523 |
| 85 | 2.82 ms | on_target | 1.36 ms | 1.01 ms | 455.00 us | 176.00 us | -259.00 us | 341.00 us | 545.00 us | 3379 | 4 | 4 | 9494 | 2 | 47.33% | 59.78% | 2 | 2 | 13842 | 3897 | 9493 | 452 | 13032 | 10497 | 10497 | 0 | 0 | 552 | 518 |
| 112 | 3.74 ms | mixed | 1.36 ms | 1.41 ms | 972.00 us | -739.00 us | -259.00 us | -57.00 us | 28.00 us | 5611 | 5 | 5 | 22176 | 3 | 70.93% | 74.48% | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 10 | 3.82 ms | mixed | 1.34 ms | 1.21 ms | 1.27 ms | -824.00 us | -244.00 us | 145.00 us | -274.00 us | 3236 | 9 | 9 | 24033 | 7 | 67.44% | 70.80% | 2 | 0 | 17833 | 3834 | 13444 | 555 | 17012 | 14665 | 14665 | 0 | 0 | 666 | 598 |
| 34 | 4.09 ms | mixed | 1.34 ms | 1.50 ms | 1.24 ms | -1.09 ms | -242.00 us | -151.00 us | -244.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 67.76% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 22 | 3.50 ms | mask_bound | 1.34 ms | 1.22 ms | 928.00 us | -495.00 us | -241.00 us | 126.00 us | 72.00 us | 3582 | 7 | 7 | 16498 | 7 | 100.00% | 91.59% | 0 | 0 | 17497 | 4163 | 12820 | 514 | 16695 | 13967 | 13967 | 0 | 0 | 633 | 581 |
| 46 | 3.62 ms | mixed | 1.33 ms | 1.38 ms | 910.00 us | -621.00 us | -234.00 us | -26.00 us | 90.00 us | 4640 | 7 | 7 | 16349 | 5 | 85.69% | 82.30% | 2 | 0 | 19906 | 5183 | 14196 | 527 | 19106 | 15316 | 15316 | 0 | 0 | 593 | 543 |
| 110 | 3.49 ms | mixed | 1.33 ms | 1.39 ms | 770.00 us | -492.00 us | -232.00 us | -39.00 us | 230.00 us | 5125 | 6 | 6 | 16649 | 4 | 59.91% | 68.57% | 2 | 1 | 19721 | 5619 | 13645 | 457 | 18884 | 14634 | 14634 | 0 | 0 | 532 | 494 |
| 58 | 3.23 ms | mask_bound | 1.32 ms | 1.25 ms | 654.00 us | -228.00 us | -223.00 us | 100.00 us | 346.00 us | 4394 | 6 | 6 | 11564 | 4 | 71.28% | 72.93% | 2 | 1 | 17710 | 4902 | 12327 | 481 | 16913 | 13370 | 13370 | 0 | 0 | 562 | 508 |
| 56 | 3.84 ms | mixed | 1.32 ms | 1.38 ms | 1.14 ms | -844.00 us | -221.00 us | -28.00 us | -143.00 us | 5157 | 10 | 10 | 20519 | 9 | 92.03% | 87.05% | 1 | 0 | 19243 | 5694 | 13058 | 491 | 18412 | 14135 | 14135 | 0 | 0 | 586 | 537 |
| 35 | 3.81 ms | mixed | 1.32 ms | 1.54 ms | 948.00 us | -809.00 us | -217.00 us | -193.00 us | 52.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 81.54% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 124 | 4.17 ms | mixed | 1.31 ms | 1.47 ms | 1.39 ms | -1.17 ms | -211.00 us | -121.00 us | -388.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 20.10% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 4.83 ms | mixed | 1.25 ms | 1.79 ms | 1.78 ms | -1.83 ms | -150.00 us | -444.00 us | -784.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 87.72% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 3.48 ms | mixed | 1.23 ms | 1.63 ms | 625.00 us | -483.00 us | -129.00 us | -278.00 us | 375.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 69.76% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 4.02 ms | mixed | 1.26 ms | 1.59 ms | 1.17 ms | -1.02 ms | -161.00 us | -238.00 us | -166.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 83.87% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.80 ms | mixed | 1.26 ms | 1.57 ms | 964.00 us | -799.00 us | -165.00 us | -219.00 us | 36.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 80.91% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 3.52 ms | mixed | 1.24 ms | 1.55 ms | 728.00 us | -521.00 us | -144.00 us | -198.00 us | 272.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 84.75% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 3.58 ms | mixed | 1.24 ms | 1.54 ms | 792.00 us | -578.00 us | -142.00 us | -193.00 us | 208.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 84.21% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 35 | 3.81 ms | mixed | 1.32 ms | 1.54 ms | 948.00 us | -809.00 us | -217.00 us | -193.00 us | 52.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 81.54% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 27 | 4.33 ms | mixed | 1.24 ms | 1.52 ms | 1.57 ms | -1.33 ms | -135.00 us | -172.00 us | -570.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 85.09% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 32 | 3.30 ms | mixed | 1.28 ms | 1.52 ms | 495.00 us | -299.00 us | -183.00 us | -169.00 us | 505.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 91.51% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 30 | 3.81 ms | mixed | 1.22 ms | 1.51 ms | 1.08 ms | -814.00 us | -123.00 us | -163.00 us | -78.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 92.02% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 34 | 4.09 ms | mixed | 1.34 ms | 1.50 ms | 1.24 ms | -1.09 ms | -242.00 us | -151.00 us | -244.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 67.76% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 40 | 3.60 ms | mixed | 1.23 ms | 1.50 ms | 877.00 us | -605.00 us | -128.00 us | -150.00 us | 123.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 74.23% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 36 | 3.92 ms | mixed | 1.27 ms | 1.48 ms | 1.17 ms | -924.00 us | -172.00 us | -133.00 us | -168.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 85.61% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 33 | 3.54 ms | mixed | 1.23 ms | 1.48 ms | 832.00 us | -544.00 us | -133.00 us | -128.00 us | 168.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 73.55% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 124 | 4.17 ms | mixed | 1.31 ms | 1.47 ms | 1.39 ms | -1.17 ms | -211.00 us | -121.00 us | -388.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 20.10% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 123 | 3.57 ms | mixed | 1.24 ms | 1.46 ms | 870.00 us | -573.00 us | -140.00 us | -113.00 us | 130.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 62.29% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 139 | 3.42 ms | mixed | 1.41 ms | 1.45 ms | 555.00 us | -417.00 us | -309.00 us | -102.00 us | 445.00 us | 5458 | 5 | 5 | 13406 | 2 | 31.64% | 37.29% | 3 | 1 | 18738 | 5967 | 12264 | 507 | 17936 | 13340 | 13340 | 0 | 0 | 569 | 509 |
| 169 | 4.07 ms | mixed | 1.22 ms | 1.45 ms | 1.41 ms | -1.07 ms | -123.00 us | -95.00 us | -405.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 59.85% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 120 | 3.56 ms | mixed | 1.22 ms | 1.43 ms | 910.00 us | -560.00 us | -119.00 us | -81.00 us | 90.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 90.65% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 122 | 3.35 ms | mixed | 1.31 ms | 1.42 ms | 619.00 us | -349.00 us | -206.00 us | -73.00 us | 381.00 us | 5562 | 6 | 6 | 15110 | 2 | 29.66% | 36.99% | 4 | 1 | 19895 | 6059 | 13343 | 493 | 19077 | 14381 | 14381 | 0 | 0 | 545 | 497 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 4.91 ms | mixed | 1.27 ms | 1.16 ms | 2.48 ms | -1.91 ms | -169.00 us | 190.00 us | -1.48 ms | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 89.17% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 4.41 ms | mixed | 1.28 ms | 1.23 ms | 1.89 ms | -1.41 ms | -181.00 us | 120.00 us | -894.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 42.87% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 4.21 ms | mixed | 1.23 ms | 1.10 ms | 1.87 ms | -1.21 ms | -129.00 us | 247.00 us | -873.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 79.60% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 4.83 ms | mixed | 1.25 ms | 1.79 ms | 1.78 ms | -1.83 ms | -150.00 us | -444.00 us | -784.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 87.72% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 4.32 ms | mixed | 1.27 ms | 1.31 ms | 1.74 ms | -1.32 ms | -172.00 us | 44.00 us | -737.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 77.20% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 4.30 ms | mixed | 1.44 ms | 1.15 ms | 1.71 ms | -1.30 ms | -338.00 us | 197.00 us | -708.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 69.67% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 121 | 4.29 ms | mixed | 1.22 ms | 1.41 ms | 1.67 ms | -1.29 ms | -117.00 us | -57.00 us | -669.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 77.47% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 4.35 ms | mixed | 1.29 ms | 1.40 ms | 1.66 ms | -1.35 ms | -191.00 us | -47.00 us | -660.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 86.68% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 117 | 4.15 ms | mixed | 1.22 ms | 1.31 ms | 1.62 ms | -1.15 ms | -122.00 us | 43.00 us | -622.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 80.57% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 4.10 ms | mixed | 1.23 ms | 1.25 ms | 1.62 ms | -1.10 ms | -131.00 us | 98.00 us | -619.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.64% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 4.33 ms | mixed | 1.24 ms | 1.52 ms | 1.57 ms | -1.33 ms | -135.00 us | -172.00 us | -570.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 85.09% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 163 | 3.96 ms | mixed | 1.26 ms | 1.19 ms | 1.51 ms | -960.00 us | -161.00 us | 159.00 us | -506.00 us | 4382 | 10 | 10 | 28709 | 9 | 92.00% | 85.79% | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 150 | 3.82 ms | mixed | 1.23 ms | 1.09 ms | 1.50 ms | -818.00 us | -129.00 us | 264.00 us | -501.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 80.54% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 4.03 ms | mixed | 1.24 ms | 1.31 ms | 1.48 ms | -1.03 ms | -135.00 us | 36.00 us | -477.00 us | 5102 | 11 | 11 | 28666 | 8 | 66.13% | 72.03% | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 116 | 3.98 ms | mixed | 1.23 ms | 1.32 ms | 1.43 ms | -979.00 us | -126.00 us | 28.00 us | -430.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 89.30% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 157 | 3.88 ms | mixed | 1.25 ms | 1.21 ms | 1.42 ms | -875.00 us | -147.00 us | 141.00 us | -418.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 63.04% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 77 | 3.70 ms | mixed | 1.24 ms | 1.05 ms | 1.41 ms | -702.00 us | -137.00 us | 295.00 us | -408.00 us | 3676 | 12 | 12 | 27260 | 10 | 82.73% | 82.17% | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 169 | 4.07 ms | mixed | 1.22 ms | 1.45 ms | 1.41 ms | -1.07 ms | -123.00 us | -95.00 us | -405.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 59.85% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 124 | 4.17 ms | mixed | 1.31 ms | 1.47 ms | 1.39 ms | -1.17 ms | -211.00 us | -121.00 us | -388.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 20.10% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 164 | 3.99 ms | mixed | 1.44 ms | 1.16 ms | 1.39 ms | -988.00 us | -341.00 us | 189.00 us | -385.00 us | 4197 | 11 | 11 | 28866 | 9 | 81.06% | 79.20% | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 4.29 ms | mixed | 1.22 ms | 1.41 ms | 1.67 ms | -1.29 ms | -117.00 us | -57.00 us | -669.00 us | 5549 | 12 | 8 | 57681 | 6 | 88.21% | 77.47% | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 4.91 ms | mixed | 1.27 ms | 1.16 ms | 2.48 ms | -1.91 ms | -169.00 us | 190.00 us | -1.48 ms | 2748 | 13 | 13 | 51782 | 11 | 96.59% | 89.17% | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 4.15 ms | mixed | 1.22 ms | 1.31 ms | 1.62 ms | -1.15 ms | -122.00 us | 43.00 us | -622.00 us | 4876 | 9 | 8 | 45267 | 6 | 86.12% | 80.57% | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 4.17 ms | mixed | 1.31 ms | 1.47 ms | 1.39 ms | -1.17 ms | -211.00 us | -121.00 us | -388.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 20.10% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 3.77 ms | mixed | 1.26 ms | 1.14 ms | 1.37 ms | -772.00 us | -158.00 us | 208.00 us | -371.00 us | 3807 | 9 | 9 | 43921 | 6 | 81.18% | 69.87% | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 3.71 ms | mixed | 1.24 ms | 1.24 ms | 1.23 ms | -710.00 us | -138.00 us | 113.00 us | -234.00 us | 4549 | 7 | 7 | 42000 | 3 | 74.29% | 61.10% | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.98 ms | mixed | 1.23 ms | 1.32 ms | 1.43 ms | -979.00 us | -126.00 us | 28.00 us | -430.00 us | 5045 | 6 | 6 | 40701 | 6 | 100.00% | 89.30% | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 4.41 ms | mixed | 1.28 ms | 1.23 ms | 1.89 ms | -1.41 ms | -181.00 us | 120.00 us | -894.00 us | 4787 | 10 | 10 | 39430 | 7 | 35.78% | 42.87% | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 3.47 ms | mixed | 1.22 ms | 1.09 ms | 1.16 ms | -468.00 us | -117.00 us | 264.00 us | -164.00 us | 3487 | 7 | 6 | 38832 | 3 | 78.84% | 67.09% | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 4.21 ms | mixed | 1.23 ms | 1.10 ms | 1.87 ms | -1.21 ms | -129.00 us | 247.00 us | -873.00 us | 3426 | 12 | 12 | 38466 | 10 | 73.60% | 79.60% | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 4.10 ms | mixed | 1.23 ms | 1.25 ms | 1.62 ms | -1.10 ms | -131.00 us | 98.00 us | -619.00 us | 4995 | 9 | 8 | 35434 | 3 | 14.62% | 19.64% | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 4.30 ms | mixed | 1.44 ms | 1.15 ms | 1.71 ms | -1.30 ms | -338.00 us | 197.00 us | -708.00 us | 2970 | 9 | 9 | 35425 | 7 | 77.38% | 69.67% | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.88 ms | mixed | 1.25 ms | 1.21 ms | 1.42 ms | -875.00 us | -147.00 us | 141.00 us | -418.00 us | 4482 | 12 | 12 | 34474 | 7 | 65.89% | 63.04% | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 4.32 ms | mixed | 1.27 ms | 1.31 ms | 1.74 ms | -1.32 ms | -172.00 us | 44.00 us | -737.00 us | 4377 | 13 | 13 | 34001 | 10 | 78.57% | 77.20% | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 4.35 ms | mixed | 1.29 ms | 1.40 ms | 1.66 ms | -1.35 ms | -191.00 us | -47.00 us | -660.00 us | 5247 | 11 | 11 | 30573 | 9 | 91.53% | 86.68% | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 4.83 ms | mixed | 1.25 ms | 1.79 ms | 1.78 ms | -1.83 ms | -150.00 us | -444.00 us | -784.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 87.72% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 3.72 ms | mixed | 1.25 ms | 1.11 ms | 1.36 ms | -723.00 us | -147.00 us | 240.00 us | -364.00 us | 2854 | 10 | 10 | 30125 | 10 | 100.00% | 90.76% | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 3.82 ms | mixed | 1.23 ms | 1.09 ms | 1.50 ms | -818.00 us | -129.00 us | 264.00 us | -501.00 us | 3281 | 12 | 12 | 29676 | 10 | 78.34% | 80.54% | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 3.60 ms | mixed | 1.37 ms | 1.11 ms | 1.12 ms | -603.00 us | -273.00 us | 237.00 us | -116.00 us | 3424 | 9 | 9 | 29119 | 4 | 56.65% | 55.73% | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 4.07 ms | mixed | 1.22 ms | 1.45 ms | 1.41 ms | -1.07 ms | -123.00 us | -95.00 us | -405.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 59.85% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 4.83 ms | mixed | 1.25 ms | 1.79 ms | 1.78 ms | -1.83 ms | -150.00 us | -444.00 us | -784.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 87.72% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 3.48 ms | mixed | 1.23 ms | 1.63 ms | 625.00 us | -483.00 us | -129.00 us | -278.00 us | 375.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 69.76% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 4.02 ms | mixed | 1.26 ms | 1.59 ms | 1.17 ms | -1.02 ms | -161.00 us | -238.00 us | -166.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 83.87% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 3.52 ms | mixed | 1.24 ms | 1.55 ms | 728.00 us | -521.00 us | -144.00 us | -198.00 us | 272.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 84.75% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.80 ms | mixed | 1.26 ms | 1.57 ms | 964.00 us | -799.00 us | -165.00 us | -219.00 us | 36.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 80.91% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 3.58 ms | mixed | 1.24 ms | 1.54 ms | 792.00 us | -578.00 us | -142.00 us | -193.00 us | 208.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 84.21% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 4.07 ms | mixed | 1.22 ms | 1.45 ms | 1.41 ms | -1.07 ms | -123.00 us | -95.00 us | -405.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 59.85% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.81 ms | mixed | 1.22 ms | 1.51 ms | 1.08 ms | -814.00 us | -123.00 us | -163.00 us | -78.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 92.02% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 3.60 ms | mixed | 1.23 ms | 1.50 ms | 877.00 us | -605.00 us | -128.00 us | -150.00 us | 123.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 74.23% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 4.17 ms | mixed | 1.31 ms | 1.47 ms | 1.39 ms | -1.17 ms | -211.00 us | -121.00 us | -388.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 20.10% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.89 ms | mixed | 1.23 ms | 1.41 ms | 1.25 ms | -889.00 us | -125.00 us | -58.00 us | -255.00 us | 6113 | 10 | 10 | 25278 | 7 | 65.13% | 69.88% | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 3.30 ms | mixed | 1.28 ms | 1.52 ms | 495.00 us | -299.00 us | -183.00 us | -169.00 us | 505.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 91.51% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 3.57 ms | mixed | 1.24 ms | 1.46 ms | 870.00 us | -573.00 us | -140.00 us | -113.00 us | 130.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 62.29% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 3.55 ms | mixed | 1.22 ms | 1.39 ms | 940.00 us | -548.00 us | -116.00 us | -40.00 us | 60.00 us | 6023 | 7 | 7 | 18873 | 4 | 49.68% | 58.61% | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 4.33 ms | mixed | 1.24 ms | 1.52 ms | 1.57 ms | -1.33 ms | -135.00 us | -172.00 us | -570.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 85.09% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.92 ms | mixed | 1.27 ms | 1.48 ms | 1.17 ms | -924.00 us | -172.00 us | -133.00 us | -168.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 85.61% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.83 ms | mixed | 1.21 ms | 1.36 ms | 1.25 ms | -831.00 us | -114.00 us | -13.00 us | -254.00 us | 5761 | 9 | 9 | 23900 | 7 | 65.75% | 73.28% | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 3.56 ms | mixed | 1.22 ms | 1.43 ms | 910.00 us | -560.00 us | -119.00 us | -81.00 us | 90.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 90.65% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.81 ms | mixed | 1.32 ms | 1.54 ms | 948.00 us | -809.00 us | -217.00 us | -193.00 us | 52.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 81.54% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 3.54 ms | mixed | 1.23 ms | 1.48 ms | 832.00 us | -544.00 us | -133.00 us | -128.00 us | 168.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 73.55% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 4.83 ms | mixed | 1.25 ms | 1.79 ms | 1.78 ms | -1.83 ms | -150.00 us | -444.00 us | -784.00 us | 7905 | 13 | 13 | 30351 | 11 | 93.05% | 87.72% | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 3.48 ms | mixed | 1.23 ms | 1.63 ms | 625.00 us | -483.00 us | -129.00 us | -278.00 us | 375.00 us | 7041 | 6 | 6 | 11430 | 4 | 66.14% | 69.76% | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 4.02 ms | mixed | 1.26 ms | 1.59 ms | 1.17 ms | -1.02 ms | -161.00 us | -238.00 us | -166.00 us | 6691 | 11 | 11 | 20305 | 9 | 88.97% | 83.87% | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.80 ms | mixed | 1.26 ms | 1.57 ms | 964.00 us | -799.00 us | -165.00 us | -219.00 us | 36.00 us | 6489 | 9 | 9 | 17349 | 7 | 85.31% | 80.91% | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 3.52 ms | mixed | 1.24 ms | 1.55 ms | 728.00 us | -521.00 us | -144.00 us | -198.00 us | 272.00 us | 6541 | 6 | 6 | 12074 | 5 | 89.58% | 84.75% | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 3.58 ms | mixed | 1.24 ms | 1.54 ms | 792.00 us | -578.00 us | -142.00 us | -193.00 us | 208.00 us | 6480 | 7 | 7 | 13027 | 6 | 88.71% | 84.21% | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.81 ms | mixed | 1.22 ms | 1.51 ms | 1.08 ms | -814.00 us | -123.00 us | -163.00 us | -78.00 us | 6244 | 8 | 8 | 17452 | 8 | 100.00% | 92.02% | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 4.33 ms | mixed | 1.24 ms | 1.52 ms | 1.57 ms | -1.33 ms | -135.00 us | -172.00 us | -570.00 us | 5958 | 14 | 14 | 28606 | 12 | 91.03% | 85.09% | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.81 ms | mixed | 1.32 ms | 1.54 ms | 948.00 us | -809.00 us | -217.00 us | -193.00 us | 52.00 us | 5691 | 10 | 10 | 16879 | 8 | 87.52% | 81.54% | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 3.30 ms | mixed | 1.28 ms | 1.52 ms | 495.00 us | -299.00 us | -183.00 us | -169.00 us | 505.00 us | 6072 | 3 | 3 | 8390 | 3 | 100.00% | 91.51% | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.92 ms | mixed | 1.27 ms | 1.48 ms | 1.17 ms | -924.00 us | -172.00 us | -133.00 us | -168.00 us | 5786 | 11 | 11 | 21632 | 10 | 93.55% | 85.61% | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 4.09 ms | mixed | 1.34 ms | 1.50 ms | 1.24 ms | -1.09 ms | -242.00 us | -151.00 us | -244.00 us | 5598 | 8 | 8 | 22403 | 6 | 73.21% | 67.76% | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 3.54 ms | mixed | 1.23 ms | 1.48 ms | 832.00 us | -544.00 us | -133.00 us | -128.00 us | 168.00 us | 5677 | 8 | 8 | 15495 | 5 | 73.74% | 73.55% | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 3.60 ms | mixed | 1.23 ms | 1.50 ms | 877.00 us | -605.00 us | -128.00 us | -150.00 us | 123.00 us | 6196 | 8 | 8 | 16728 | 5 | 77.45% | 74.23% | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 4.17 ms | mixed | 1.31 ms | 1.47 ms | 1.39 ms | -1.17 ms | -211.00 us | -121.00 us | -388.00 us | 6118 | 8 | 8 | 44015 | 2 | 11.90% | 20.10% | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 4.07 ms | mixed | 1.22 ms | 1.45 ms | 1.41 ms | -1.07 ms | -123.00 us | -95.00 us | -405.00 us | 6277 | 12 | 12 | 29067 | 7 | 51.43% | 59.85% | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 3.57 ms | mixed | 1.24 ms | 1.46 ms | 870.00 us | -573.00 us | -140.00 us | -113.00 us | 130.00 us | 6036 | 8 | 8 | 19225 | 5 | 55.64% | 62.29% | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 3.40 ms | mixed | 1.23 ms | 1.41 ms | 752.00 us | -396.00 us | -134.00 us | -60.00 us | 248.00 us | 5312 | 7 | 7 | 13156 | 5 | 78.62% | 77.65% | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 3.56 ms | mixed | 1.22 ms | 1.43 ms | 910.00 us | -560.00 us | -119.00 us | -81.00 us | 90.00 us | 5726 | 8 | 8 | 18190 | 8 | 100.00% | 90.65% | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 3.57 ms | mixed | 1.25 ms | 1.41 ms | 910.00 us | -573.00 us | -155.00 us | -57.00 us | 90.00 us | 5562 | 5 | 5 | 19863 | 3 | 67.26% | 74.28% | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

