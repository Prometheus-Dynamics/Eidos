# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- size: 1280x800
- frames: 200
- prefilter: roi_ccl=run_length, mask_mode=box_local_high_pass, roi_contour_algorithm=foreground_external, roi_report_mode=fast_no_report, roi_timing_diagnostics=true, min_width=20, min_height=20, min_area=300, max_area=4294967295, min_extent_percent=15, max_extent_percent=90, min_aspect_x100=0, max_aspect_x100=300, roi_pad=2, roi_pad_max=2, roi_pad_divisor=8, merge_gap=0, max_rois=18446744073709551615, mask_row_bands=1, ccl_bands=4

| Diagnostic Feature | Active |
| --- | ---: |
| ccl-substage-timing | false |
| ccl-root-hit-diagnostics | false |
| threshold-substage-timing | false |

| roi-timing-diagnostics | true |

> Diagnostic features are active; use these timings for attribution, not production gate comparison.

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| estimated_total | 836.62 us | 832.04 us | 1.03 ms | 1.29 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 257.88 us | 254.13 us | 265.55 us | 622.95 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 390.31 us | 385.28 us | 479.90 us | 577.12 us |
| run_length_ccl_scan | 374.94 us | 370.56 us | 457.32 us | 552.56 us |
| run_length_ccl_finalize | 15.04 us | 14.91 us | 20.36 us | 24.29 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 15.04 us | 14.91 us | 20.36 us | 24.29 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_foreground_external_quad_candidates | 188.43 us | 173.90 us | 331.31 us | 475.24 us |
| roi_decode | 4.93 us | 4.49 us | 10.11 us | 13.71 us |
| roi_prefilter_candidate_decode_total | 193.47 us | 180.08 us | 339.81 us | 489.01 us |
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
| roi_candidate_quads | 0 | 3.18 | 10 |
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
| > 2.50 ms | 0 |
| > 3.00 ms | 0 |
| > 3.50 ms | 0 |
| > 4.00 ms | 0 |
| real max | 1.29 ms |
| diagnostic max without single slowest frame | 1.17 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 0 |
| ccl_bound | 0 |
| roi_bound | 0 |
| mixed | 0 |
| aggregate_under_stage_targets | 0 |
| total | 0 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 0 |
| ccl | 0 |
| roi | 0 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 0 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 0 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 0 | 1.29 ms | 622.00 us | 444.00 us | 225.00 us | 19124 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 3389 |
| ccl | 38 | 1.13 ms | 248.00 us | 577.00 us | 301.00 us | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| roi | 121 | 1.17 ms | 248.00 us | 442.00 us | 475.00 us | 19949 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 5549 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.29 ms | 444.00 us | 225.00 us | 19124 | 3957 | 14627 | 540 | 20.69% | 76.48% | 2.82% | 9 | 21944 | 9 | 21944 | 3280 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.13 ms | 577.00 us | 301.00 us | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 3 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.17 ms | 442.00 us | 475.00 us | 19949 | 6142 | 13239 | 568 | 30.78% | 66.36% | 2.84% | 12 | 62970 | 8 | 57681 | 38640 | 10 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.17 ms | 248.00 us | 442.00 us | 475.00 us | 12 | 62970 | 8 | 57681 | 38640 | 10 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 3 | 1.08 ms | 259.00 us | 375.00 us | 448.00 us | 13 | 51782 | 13 | 51782 | 16368 | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 130 | 1.04 ms | 260.00 us | 377.00 us | 399.00 us | 9 | 43921 | 9 | 43921 | 26565 | 7 | 3807 | 15991 | 27.62% | 68.76% | 3.61% |


## Worst ROI Frame Area Breakdown

- frame: 121
- roi_time: 475.00 us
- merged_rois: 8
- merged_roi_area: 57681
- largest_roi_area: 38640

| Rank | ROI Area | Share |
| ---: | ---: | ---: |
| 1 | 38640 | 66.98% |
| 2 | 3720 | 6.44% |
| 3 | 3402 | 5.89% |
| 4 | 3078 | 5.33% |
| 5 | 2541 | 4.40% |
| 6 | 2376 | 4.11% |
| 7 | 2142 | 3.71% |
| 8 | 1782 | 3.08% |


## Worst ROI Frame Timing Breakdown

- frame: 121
- roi_time: 475.00 us
- merged_rois: 8
- merged_roi_area: 57681

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 244.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 8 | 51.36% | 66.98% |
| 2 | 24.00 us | 3402 | 764 | 22.45% | 152 | 887 | 0 | 42 | 0 | 5.05% | 5.89% |
| 3 | 22.00 us | 3720 | 1248 | 33.54% | 199 | 757 | 0 | 62 | 1 | 4.63% | 6.44% |
| 4 | 20.00 us | 2376 | 880 | 37.03% | 158 | 752 | 0 | 44 | 0 | 4.21% | 4.11% |
| 5 | 19.00 us | 3078 | 1066 | 34.63% | 165 | 682 | 4 | 53 | 1 | 4.00% | 5.33% |
| 6 | 15.00 us | 2541 | 594 | 23.37% | 97 | 540 | 0 | 33 | 0 | 3.15% | 4.40% |
| 7 | 15.00 us | 1782 | 522 | 29.29% | 124 | 560 | 0 | 33 | 0 | 3.15% | 3.08% |
| 8 | 13.00 us | 2142 | 505 | 23.57% | 133 | 468 | 0 | 51 | 0 | 2.73% | 3.71% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 975 | 71.84% | 15.51 ms | 70.55% | 382 | 6.47 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 494 | 21.98 ms | 16.00 us | 7 | 0.36 |
| medium | 4097-16384 | 134 | 49 | 36.56% | 1.84 ms | 36.07% | 85 | 3.26 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 111 | 5.09 ms | 38.00 us | 6 | 0.82 |
| large | 16385+ | 8 | 0 | 0.00% | 0 ns | 0.00% | 8 | 1.42 ms | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 31 | 1.42 ms | 177.00 us | 6 | 3.87 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 106.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.61% | 0.61% |
| 2 | 94.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.54% | 1.15% |
| 3 | 73.00 us | 11520 | 2893 | 25.11% | 625 | 2689 | 2 | 94 | 0.42% | 1.57% |
| 4 | 68.00 us | 9672 | 2696 | 27.87% | 600 | 2596 | 2 | 76 | 0.39% | 1.96% |
| 5 | 60.00 us | 8610 | 2480 | 28.80% | 519 | 2325 | 2 | 68 | 0.34% | 2.31% |
| 6 | 60.00 us | 7820 | 2150 | 27.49% | 549 | 2152 | 2 | 83 | 0.34% | 2.65% |
| 7 | 52.00 us | 6890 | 2069 | 30.02% | 422 | 1831 | 1 | 64 | 0.29% | 2.95% |
| 8 | 49.00 us | 7790 | 1659 | 21.29% | 437 | 1758 | 0 | 82 | 0.28% | 3.23% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.08 ms | 448.00 us | 328.00 us | 73.21% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 1.13 ms | 301.00 us | 212.00 us | 70.43% | 28242 | 93.05% | 11 | 13 | 30351 | 3 |
| 3 | 199 | 975.00 us | 352.00 us | 201.00 us | 57.10% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 163 | 891.00 us | 270.00 us | 187.00 us | 69.25% | 26413 | 92.00% | 9 | 10 | 28709 | 2 |
| 5 | 164 | 935.00 us | 297.00 us | 183.00 us | 61.61% | 23401 | 81.06% | 9 | 11 | 28866 | 3 |
| 6 | 70 | 954.00 us | 251.00 us | 174.00 us | 69.32% | 23129 | 91.28% | 9 | 10 | 25338 | 2 |
| 7 | 150 | 873.00 us | 277.00 us | 168.00 us | 60.64% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |
| 8 | 49 | 940.00 us | 251.00 us | 168.00 us | 66.93% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 9 | 157 | 980.00 us | 331.00 us | 163.00 us | 49.24% | 22716 | 65.89% | 7 | 12 | 34474 | 6 |
| 10 | 27 | 997.00 us | 278.00 us | 158.00 us | 56.83% | 22873 | 79.95% | 11 | 14 | 28606 | 5 |
| 11 | 20 | 958.00 us | 307.00 us | 154.00 us | 50.16% | 22710 | 66.79% | 9 | 13 | 34001 | 5 |
| 12 | 153 | 950.00 us | 288.00 us | 154.00 us | 53.47% | 18958 | 66.13% | 8 | 11 | 28666 | 4 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 328.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 212.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 201.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 163 | 187.00 us | 9 | 26413 | 8 | 1 | 0 | small |
| 5 | 164 | 183.00 us | 9 | 23401 | 7 | 2 | 0 | small |
| 6 | 70 | 174.00 us | 9 | 23129 | 9 | 0 | 0 | small |
| 7 | 150 | 168.00 us | 10 | 23251 | 10 | 0 | 0 | small |
| 8 | 49 | 168.00 us | 9 | 27985 | 6 | 3 | 0 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 53 | 136 | 319032 | 2.34 ms | 44.00 us | 17.00 us | 115.00 us |
| 4-7 | 121 | 652 | 1535813 | 10.95 ms | 90.00 us | 16.00 us | 163.00 us |
| 8-11 | 26 | 236 | 573847 | 4.05 ms | 155.00 us | 17.00 us | 328.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| background_clear | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| background_scan | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.88 us | 13.00 us | 23.00 us | 90.00 us | 14.21 ms |
| quad_filter | 1.75 us | 2.00 us | 3.00 us | 14.00 us | 1.79 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.4121 |
| Foreground runs | 0.4243 |
| Boundary edges | 0.3975 |
| ROI time | 0.4057 |


## Count Equality Against Baseline CSV

- baseline: `metrics/current/component_prefilter_ccl_direct_index_overlap_x86_1280x800_200f.csv`
- baseline_frames: 200
- compared_frames: 200
- mismatches: 128

- first_mismatch: frame=5 field=roi_quads baseline=2 current=3

| Frame | Field | Baseline | Current |
| ---: | --- | ---: | ---: |
| 5 | roi_quads | 2 | 3 |
| 6 | roi_quads | 1 | 3 |
| 7 | roi_quads | 0 | 2 |
| 8 | roi_quads | 1 | 3 |
| 11 | roi_quads | 2 | 3 |
| 12 | roi_quads | 2 | 3 |
| 13 | roi_quads | 2 | 5 |
| 14 | roi_quads | 1 | 2 |
| 16 | roi_quads | 0 | 1 |
| 17 | roi_quads | 2 | 3 |
| 18 | roi_quads | 2 | 3 |
| 19 | roi_quads | 2 | 3 |
| 20 | roi_quads | 3 | 5 |
| 26 | roi_quads | 1 | 2 |
| 27 | roi_quads | 2 | 5 |
| 33 | roi_quads | 3 | 4 |
| 35 | roi_quads | 2 | 3 |
| 37 | roi_quads | 2 | 3 |
| 38 | roi_quads | 2 | 3 |
| 39 | roi_quads | 2 | 4 |
| 40 | roi_quads | 3 | 4 |
| 45 | roi_quads | 3 | 5 |
| 47 | roi_quads | 2 | 3 |
| 48 | roi_quads | 2 | 3 |
| 50 | roi_quads | 2 | 3 |
| 51 | roi_quads | 2 | 4 |
| 52 | roi_quads | 3 | 4 |
| 54 | roi_quads | 0 | 1 |
| 58 | roi_quads | 2 | 3 |
| 59 | roi_quads | 2 | 4 |
| 63 | roi_quads | 2 | 4 |
| 65 | roi_quads | 3 | 4 |
| 66 | roi_quads | 2 | 3 |
| 68 | roi_quads | 2 | 3 |
| 70 | roi_quads | 1 | 2 |
| 71 | roi_quads | 1 | 2 |
| 74 | roi_quads | 2 | 3 |
| 76 | roi_quads | 2 | 3 |
| 77 | roi_quads | 2 | 3 |
| 78 | roi_quads | 2 | 3 |
| ... | ... | ... | 88 more mismatches |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.29 ms | on_target | 622.00 us | 444.00 us | 225.00 us | 1.71 ms | 478.00 us | 906.00 us | 775.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 121 | 1.17 ms | on_target | 248.00 us | 442.00 us | 475.00 us | 1.83 ms | 852.00 us | 908.00 us | 525.00 us | 5549 | 12 | 8 | 57681 | 10 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 124 | 1.14 ms | on_target | 256.00 us | 468.00 us | 417.00 us | 1.86 ms | 844.00 us | 882.00 us | 583.00 us | 6118 | 8 | 8 | 44015 | 8 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 38 | 1.13 ms | on_target | 248.00 us | 577.00 us | 301.00 us | 1.87 ms | 852.00 us | 773.00 us | 699.00 us | 7905 | 13 | 13 | 30351 | 3 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 18 | 1.12 ms | on_target | 320.00 us | 527.00 us | 276.00 us | 1.88 ms | 780.00 us | 823.00 us | 724.00 us | 3879 | 9 | 9 | 25843 | 3 | 0 | 18475 | 4370 | 13650 | 455 | 17651 | 14647 | 14647 | 0 | 0 | 542 | 491 |
| 3 | 1.08 ms | on_target | 259.00 us | 375.00 us | 448.00 us | 1.92 ms | 841.00 us | 975.00 us | 552.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 126 | 1.05 ms | on_target | 260.00 us | 400.00 us | 393.00 us | 1.95 ms | 840.00 us | 950.00 us | 607.00 us | 4549 | 7 | 7 | 42000 | 9 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 169 | 1.04 ms | on_target | 261.00 us | 474.00 us | 306.00 us | 1.96 ms | 839.00 us | 876.00 us | 694.00 us | 6277 | 12 | 12 | 29067 | 6 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 130 | 1.04 ms | on_target | 260.00 us | 377.00 us | 399.00 us | 1.96 ms | 840.00 us | 973.00 us | 601.00 us | 3807 | 9 | 9 | 43921 | 7 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 117 | 1.03 ms | on_target | 251.00 us | 407.00 us | 373.00 us | 1.97 ms | 849.00 us | 943.00 us | 627.00 us | 4876 | 9 | 8 | 45267 | 8 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 161 | 1.03 ms | on_target | 264.00 us | 399.00 us | 364.00 us | 1.97 ms | 836.00 us | 951.00 us | 636.00 us | 4787 | 10 | 10 | 39430 | 6 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 116 | 1.01 ms | on_target | 250.00 us | 411.00 us | 350.00 us | 1.99 ms | 850.00 us | 939.00 us | 650.00 us | 5045 | 6 | 6 | 40701 | 4 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 168 | 999.00 us | on_target | 260.00 us | 460.00 us | 278.00 us | 2.00 ms | 840.00 us | 890.00 us | 722.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 27 | 997.00 us | on_target | 247.00 us | 471.00 us | 278.00 us | 2.00 ms | 853.00 us | 879.00 us | 722.00 us | 5958 | 14 | 14 | 28606 | 5 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 157 | 980.00 us | on_target | 259.00 us | 389.00 us | 331.00 us | 2.02 ms | 841.00 us | 961.00 us | 669.00 us | 4482 | 12 | 12 | 34474 | 6 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 199 | 975.00 us | on_target | 262.00 us | 360.00 us | 352.00 us | 2.02 ms | 838.00 us | 990.00 us | 648.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 974.00 us | on_target | 252.00 us | 399.00 us | 322.00 us | 2.03 ms | 848.00 us | 951.00 us | 678.00 us | 4995 | 9 | 8 | 35434 | 7 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 171 | 963.00 us | on_target | 260.00 us | 441.00 us | 262.00 us | 2.04 ms | 840.00 us | 909.00 us | 738.00 us | 5761 | 9 | 9 | 23900 | 3 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 20 | 958.00 us | on_target | 248.00 us | 403.00 us | 307.00 us | 2.04 ms | 852.00 us | 947.00 us | 693.00 us | 4377 | 13 | 13 | 34001 | 5 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 167 | 957.00 us | on_target | 260.00 us | 427.00 us | 268.00 us | 2.04 ms | 840.00 us | 923.00 us | 732.00 us | 5054 | 11 | 11 | 23963 | 2 | 1 | 18612 | 5603 | 12495 | 514 | 17806 | 13637 | 13637 | 0 | 0 | 628 | 549 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.29 ms | on_target | 622.00 us | 444.00 us | 225.00 us | 1.71 ms | 478.00 us | 906.00 us | 775.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 6 | 863.00 us | on_target | 328.00 us | 385.00 us | 150.00 us | 2.14 ms | 772.00 us | 965.00 us | 850.00 us | 2692 | 5 | 5 | 16160 | 3 | 0 | 16975 | 3163 | 13370 | 442 | 16154 | 14339 | 14339 | 0 | 0 | 527 | 471 |
| 18 | 1.12 ms | on_target | 320.00 us | 527.00 us | 276.00 us | 1.88 ms | 780.00 us | 823.00 us | 724.00 us | 3879 | 9 | 9 | 25843 | 3 | 0 | 18475 | 4370 | 13650 | 455 | 17651 | 14647 | 14647 | 0 | 0 | 542 | 491 |
| 59 | 910.00 us | on_target | 293.00 us | 502.00 us | 113.00 us | 2.09 ms | 807.00 us | 848.00 us | 887.00 us | 4254 | 5 | 5 | 9566 | 4 | 0 | 17434 | 4738 | 12237 | 459 | 16621 | 13230 | 13230 | 0 | 0 | 534 | 484 |
| 69 | 901.00 us | on_target | 291.00 us | 406.00 us | 203.00 us | 2.10 ms | 809.00 us | 944.00 us | 797.00 us | 4947 | 8 | 8 | 18015 | 2 | 0 | 17774 | 5382 | 11951 | 441 | 16963 | 12884 | 12884 | 0 | 0 | 492 | 435 |
| 70 | 954.00 us | on_target | 284.00 us | 418.00 us | 251.00 us | 2.05 ms | 816.00 us | 932.00 us | 749.00 us | 4667 | 10 | 10 | 25338 | 2 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 58 | 806.00 us | on_target | 274.00 us | 410.00 us | 121.00 us | 2.19 ms | 826.00 us | 940.00 us | 879.00 us | 4394 | 6 | 6 | 11564 | 3 | 1 | 17710 | 4902 | 12327 | 481 | 16913 | 13370 | 13370 | 0 | 0 | 562 | 508 |
| 62 | 885.00 us | on_target | 267.00 us | 408.00 us | 209.00 us | 2.12 ms | 833.00 us | 942.00 us | 791.00 us | 4471 | 10 | 10 | 21487 | 2 | 2 | 17764 | 4928 | 12400 | 436 | 16959 | 13341 | 13341 | 0 | 0 | 505 | 457 |
| 197 | 894.00 us | on_target | 266.00 us | 368.00 us | 259.00 us | 2.11 ms | 834.00 us | 982.00 us | 741.00 us | 3736 | 9 | 9 | 27510 | 4 | 1 | 16301 | 4261 | 11526 | 514 | 15470 | 12653 | 12653 | 0 | 0 | 613 | 525 |
| 72 | 754.00 us | on_target | 265.00 us | 357.00 us | 131.00 us | 2.25 ms | 835.00 us | 993.00 us | 869.00 us | 3794 | 7 | 7 | 13922 | 2 | 1 | 15065 | 4215 | 10437 | 413 | 14234 | 11316 | 11316 | 0 | 0 | 466 | 421 |
| 125 | 836.00 us | on_target | 265.00 us | 415.00 us | 156.00 us | 2.16 ms | 835.00 us | 935.00 us | 844.00 us | 4891 | 7 | 7 | 16518 | 5 | 0 | 18036 | 5437 | 12060 | 539 | 17196 | 13207 | 13207 | 0 | 0 | 608 | 546 |
| 170 | 916.00 us | on_target | 265.00 us | 451.00 us | 199.00 us | 2.08 ms | 835.00 us | 899.00 us | 801.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 173 | 955.00 us | on_target | 265.00 us | 402.00 us | 287.00 us | 2.04 ms | 835.00 us | 948.00 us | 713.00 us | 4671 | 12 | 12 | 27959 | 7 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |
| 182 | 854.00 us | on_target | 265.00 us | 401.00 us | 186.00 us | 2.15 ms | 835.00 us | 949.00 us | 814.00 us | 4589 | 8 | 8 | 19496 | 3 | 2 | 18425 | 5137 | 12743 | 545 | 17611 | 13924 | 13924 | 0 | 0 | 636 | 548 |
| 186 | 870.00 us | on_target | 265.00 us | 366.00 us | 238.00 us | 2.13 ms | 835.00 us | 984.00 us | 762.00 us | 3836 | 7 | 7 | 25638 | 6 | 1 | 16435 | 4382 | 11520 | 533 | 15635 | 12677 | 12677 | 0 | 0 | 624 | 546 |
| 54 | 864.00 us | on_target | 264.00 us | 449.00 us | 150.00 us | 2.14 ms | 836.00 us | 901.00 us | 850.00 us | 5330 | 7 | 7 | 17320 | 1 | 0 | 19816 | 5862 | 13480 | 474 | 19009 | 14525 | 14525 | 0 | 0 | 571 | 532 |
| 128 | 781.00 us | on_target | 264.00 us | 380.00 us | 135.00 us | 2.22 ms | 836.00 us | 970.00 us | 865.00 us | 4123 | 5 | 5 | 14079 | 1 | 1 | 16119 | 4606 | 11055 | 458 | 15301 | 12055 | 12055 | 0 | 0 | 542 | 483 |
| 161 | 1.03 ms | on_target | 264.00 us | 399.00 us | 364.00 us | 1.97 ms | 836.00 us | 951.00 us | 636.00 us | 4787 | 10 | 10 | 39430 | 6 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 164 | 935.00 us | on_target | 264.00 us | 373.00 us | 297.00 us | 2.06 ms | 836.00 us | 977.00 us | 703.00 us | 4197 | 11 | 11 | 28866 | 3 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |
| 181 | 782.00 us | on_target | 264.00 us | 391.00 us | 127.00 us | 2.22 ms | 836.00 us | 959.00 us | 873.00 us | 4253 | 5 | 5 | 13534 | 3 | 1 | 17880 | 4799 | 12527 | 554 | 17047 | 13712 | 13712 | 0 | 0 | 631 | 546 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.13 ms | on_target | 248.00 us | 577.00 us | 301.00 us | 1.87 ms | 852.00 us | 773.00 us | 699.00 us | 7905 | 13 | 13 | 30351 | 3 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 18 | 1.12 ms | on_target | 320.00 us | 527.00 us | 276.00 us | 1.88 ms | 780.00 us | 823.00 us | 724.00 us | 3879 | 9 | 9 | 25843 | 3 | 0 | 18475 | 4370 | 13650 | 455 | 17651 | 14647 | 14647 | 0 | 0 | 542 | 491 |
| 39 | 874.00 us | on_target | 249.00 us | 507.00 us | 117.00 us | 2.13 ms | 851.00 us | 843.00 us | 883.00 us | 7041 | 6 | 6 | 11430 | 4 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 59 | 910.00 us | on_target | 293.00 us | 502.00 us | 113.00 us | 2.09 ms | 807.00 us | 848.00 us | 887.00 us | 4254 | 5 | 5 | 9566 | 4 | 0 | 17434 | 4738 | 12237 | 459 | 16621 | 13230 | 13230 | 0 | 0 | 534 | 484 |
| 28 | 937.00 us | on_target | 248.00 us | 498.00 us | 191.00 us | 2.06 ms | 852.00 us | 852.00 us | 809.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 907.00 us | on_target | 254.00 us | 485.00 us | 168.00 us | 2.09 ms | 846.00 us | 865.00 us | 832.00 us | 6489 | 9 | 9 | 17349 | 3 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 32 | 825.00 us | on_target | 256.00 us | 483.00 us | 85.00 us | 2.17 ms | 844.00 us | 867.00 us | 915.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 29 | 856.00 us | on_target | 253.00 us | 480.00 us | 122.00 us | 2.14 ms | 847.00 us | 870.00 us | 878.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 883.00 us | on_target | 248.00 us | 480.00 us | 154.00 us | 2.12 ms | 852.00 us | 870.00 us | 846.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 127 | 890.00 us | on_target | 260.00 us | 479.00 us | 150.00 us | 2.11 ms | 840.00 us | 871.00 us | 850.00 us | 4076 | 5 | 5 | 13080 | 3 | 1 | 16233 | 4591 | 11156 | 486 | 15398 | 12215 | 12215 | 0 | 0 | 573 | 515 |
| 169 | 1.04 ms | on_target | 261.00 us | 474.00 us | 306.00 us | 1.96 ms | 839.00 us | 876.00 us | 694.00 us | 6277 | 12 | 12 | 29067 | 6 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 27 | 997.00 us | on_target | 247.00 us | 471.00 us | 278.00 us | 2.00 ms | 853.00 us | 879.00 us | 722.00 us | 5958 | 14 | 14 | 28606 | 5 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 30 | 890.00 us | on_target | 246.00 us | 470.00 us | 173.00 us | 2.11 ms | 854.00 us | 880.00 us | 827.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 881.00 us | on_target | 254.00 us | 469.00 us | 157.00 us | 2.12 ms | 846.00 us | 881.00 us | 843.00 us | 6196 | 8 | 8 | 16728 | 4 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.14 ms | on_target | 256.00 us | 468.00 us | 417.00 us | 1.86 ms | 844.00 us | 882.00 us | 583.00 us | 6118 | 8 | 8 | 44015 | 8 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 53 | 885.00 us | on_target | 259.00 us | 465.00 us | 160.00 us | 2.12 ms | 841.00 us | 885.00 us | 840.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 35 | 900.00 us | on_target | 250.00 us | 461.00 us | 189.00 us | 2.10 ms | 850.00 us | 889.00 us | 811.00 us | 5691 | 10 | 10 | 16879 | 3 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 123 | 906.00 us | on_target | 255.00 us | 461.00 us | 189.00 us | 2.09 ms | 845.00 us | 889.00 us | 811.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 168 | 999.00 us | on_target | 260.00 us | 460.00 us | 278.00 us | 2.00 ms | 840.00 us | 890.00 us | 722.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 36 | 917.00 us | on_target | 248.00 us | 459.00 us | 209.00 us | 2.08 ms | 852.00 us | 891.00 us | 791.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.17 ms | on_target | 248.00 us | 442.00 us | 475.00 us | 1.83 ms | 852.00 us | 908.00 us | 525.00 us | 5549 | 12 | 8 | 57681 | 10 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.08 ms | on_target | 259.00 us | 375.00 us | 448.00 us | 1.92 ms | 841.00 us | 975.00 us | 552.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 124 | 1.14 ms | on_target | 256.00 us | 468.00 us | 417.00 us | 1.86 ms | 844.00 us | 882.00 us | 583.00 us | 6118 | 8 | 8 | 44015 | 8 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 1.04 ms | on_target | 260.00 us | 377.00 us | 399.00 us | 1.96 ms | 840.00 us | 973.00 us | 601.00 us | 3807 | 9 | 9 | 43921 | 7 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 1.05 ms | on_target | 260.00 us | 400.00 us | 393.00 us | 1.95 ms | 840.00 us | 950.00 us | 607.00 us | 4549 | 7 | 7 | 42000 | 9 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 117 | 1.03 ms | on_target | 251.00 us | 407.00 us | 373.00 us | 1.97 ms | 849.00 us | 943.00 us | 627.00 us | 4876 | 9 | 8 | 45267 | 8 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 161 | 1.03 ms | on_target | 264.00 us | 399.00 us | 364.00 us | 1.97 ms | 836.00 us | 951.00 us | 636.00 us | 4787 | 10 | 10 | 39430 | 6 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 975.00 us | on_target | 262.00 us | 360.00 us | 352.00 us | 2.02 ms | 838.00 us | 990.00 us | 648.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 116 | 1.01 ms | on_target | 250.00 us | 411.00 us | 350.00 us | 1.99 ms | 850.00 us | 939.00 us | 650.00 us | 5045 | 6 | 6 | 40701 | 4 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 157 | 980.00 us | on_target | 259.00 us | 389.00 us | 331.00 us | 2.02 ms | 841.00 us | 961.00 us | 669.00 us | 4482 | 12 | 12 | 34474 | 6 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 131 | 924.00 us | on_target | 254.00 us | 341.00 us | 328.00 us | 2.08 ms | 846.00 us | 1.01 ms | 672.00 us | 3487 | 7 | 6 | 38832 | 4 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 160 | 974.00 us | on_target | 252.00 us | 399.00 us | 322.00 us | 2.03 ms | 848.00 us | 951.00 us | 678.00 us | 4995 | 9 | 8 | 35434 | 7 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 20 | 958.00 us | on_target | 248.00 us | 403.00 us | 307.00 us | 2.04 ms | 852.00 us | 947.00 us | 693.00 us | 4377 | 13 | 13 | 34001 | 5 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 169 | 1.04 ms | on_target | 261.00 us | 474.00 us | 306.00 us | 1.96 ms | 839.00 us | 876.00 us | 694.00 us | 6277 | 12 | 12 | 29067 | 6 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 13 | 903.00 us | on_target | 249.00 us | 347.00 us | 305.00 us | 2.10 ms | 851.00 us | 1.00 ms | 695.00 us | 2970 | 9 | 9 | 35425 | 5 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 38 | 1.13 ms | on_target | 248.00 us | 577.00 us | 301.00 us | 1.87 ms | 852.00 us | 773.00 us | 699.00 us | 7905 | 13 | 13 | 30351 | 3 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 164 | 935.00 us | on_target | 264.00 us | 373.00 us | 297.00 us | 2.06 ms | 836.00 us | 977.00 us | 703.00 us | 4197 | 11 | 11 | 28866 | 3 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |
| 159 | 940.00 us | on_target | 257.00 us | 393.00 us | 289.00 us | 2.06 ms | 843.00 us | 957.00 us | 711.00 us | 4643 | 12 | 12 | 26828 | 6 | 0 | 17262 | 5303 | 11355 | 604 | 16456 | 12680 | 12680 | 0 | 0 | 721 | 660 |
| 153 | 950.00 us | on_target | 251.00 us | 411.00 us | 288.00 us | 2.05 ms | 849.00 us | 939.00 us | 712.00 us | 5102 | 11 | 11 | 28666 | 4 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 173 | 955.00 us | on_target | 265.00 us | 402.00 us | 287.00 us | 2.04 ms | 835.00 us | 948.00 us | 713.00 us | 4671 | 12 | 12 | 27959 | 7 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.17 ms | on_target | 248.00 us | 442.00 us | 475.00 us | 1.83 ms | 852.00 us | 908.00 us | 525.00 us | 5549 | 12 | 8 | 57681 | 10 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.08 ms | on_target | 259.00 us | 375.00 us | 448.00 us | 1.92 ms | 841.00 us | 975.00 us | 552.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.03 ms | on_target | 251.00 us | 407.00 us | 373.00 us | 1.97 ms | 849.00 us | 943.00 us | 627.00 us | 4876 | 9 | 8 | 45267 | 8 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.14 ms | on_target | 256.00 us | 468.00 us | 417.00 us | 1.86 ms | 844.00 us | 882.00 us | 583.00 us | 6118 | 8 | 8 | 44015 | 8 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 1.04 ms | on_target | 260.00 us | 377.00 us | 399.00 us | 1.96 ms | 840.00 us | 973.00 us | 601.00 us | 3807 | 9 | 9 | 43921 | 7 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 1.05 ms | on_target | 260.00 us | 400.00 us | 393.00 us | 1.95 ms | 840.00 us | 950.00 us | 607.00 us | 4549 | 7 | 7 | 42000 | 9 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.01 ms | on_target | 250.00 us | 411.00 us | 350.00 us | 1.99 ms | 850.00 us | 939.00 us | 650.00 us | 5045 | 6 | 6 | 40701 | 4 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.03 ms | on_target | 264.00 us | 399.00 us | 364.00 us | 1.97 ms | 836.00 us | 951.00 us | 636.00 us | 4787 | 10 | 10 | 39430 | 6 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 924.00 us | on_target | 254.00 us | 341.00 us | 328.00 us | 2.08 ms | 846.00 us | 1.01 ms | 672.00 us | 3487 | 7 | 6 | 38832 | 4 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 975.00 us | on_target | 262.00 us | 360.00 us | 352.00 us | 2.02 ms | 838.00 us | 990.00 us | 648.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 974.00 us | on_target | 252.00 us | 399.00 us | 322.00 us | 2.03 ms | 848.00 us | 951.00 us | 678.00 us | 4995 | 9 | 8 | 35434 | 7 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 903.00 us | on_target | 249.00 us | 347.00 us | 305.00 us | 2.10 ms | 851.00 us | 1.00 ms | 695.00 us | 2970 | 9 | 9 | 35425 | 5 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 980.00 us | on_target | 259.00 us | 389.00 us | 331.00 us | 2.02 ms | 841.00 us | 961.00 us | 669.00 us | 4482 | 12 | 12 | 34474 | 6 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 958.00 us | on_target | 248.00 us | 403.00 us | 307.00 us | 2.04 ms | 852.00 us | 947.00 us | 693.00 us | 4377 | 13 | 13 | 34001 | 5 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 940.00 us | on_target | 249.00 us | 439.00 us | 251.00 us | 2.06 ms | 851.00 us | 911.00 us | 749.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.13 ms | on_target | 248.00 us | 577.00 us | 301.00 us | 1.87 ms | 852.00 us | 773.00 us | 699.00 us | 7905 | 13 | 13 | 30351 | 3 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 898.00 us | on_target | 260.00 us | 358.00 us | 280.00 us | 2.10 ms | 840.00 us | 992.00 us | 720.00 us | 2854 | 10 | 10 | 30125 | 2 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 873.00 us | on_target | 252.00 us | 342.00 us | 277.00 us | 2.13 ms | 848.00 us | 1.01 ms | 723.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 894.00 us | on_target | 258.00 us | 362.00 us | 273.00 us | 2.11 ms | 842.00 us | 988.00 us | 727.00 us | 3424 | 9 | 9 | 29119 | 7 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.04 ms | on_target | 261.00 us | 474.00 us | 306.00 us | 1.96 ms | 839.00 us | 876.00 us | 694.00 us | 6277 | 12 | 12 | 29067 | 6 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.13 ms | on_target | 248.00 us | 577.00 us | 301.00 us | 1.87 ms | 852.00 us | 773.00 us | 699.00 us | 7905 | 13 | 13 | 30351 | 3 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 874.00 us | on_target | 249.00 us | 507.00 us | 117.00 us | 2.13 ms | 851.00 us | 843.00 us | 883.00 us | 7041 | 6 | 6 | 11430 | 4 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 937.00 us | on_target | 248.00 us | 498.00 us | 191.00 us | 2.06 ms | 852.00 us | 852.00 us | 809.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 856.00 us | on_target | 253.00 us | 480.00 us | 122.00 us | 2.14 ms | 847.00 us | 870.00 us | 878.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 907.00 us | on_target | 254.00 us | 485.00 us | 168.00 us | 2.09 ms | 846.00 us | 865.00 us | 832.00 us | 6489 | 9 | 9 | 17349 | 3 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 883.00 us | on_target | 248.00 us | 480.00 us | 154.00 us | 2.12 ms | 852.00 us | 870.00 us | 846.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.04 ms | on_target | 261.00 us | 474.00 us | 306.00 us | 1.96 ms | 839.00 us | 876.00 us | 694.00 us | 6277 | 12 | 12 | 29067 | 6 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 890.00 us | on_target | 246.00 us | 470.00 us | 173.00 us | 2.11 ms | 854.00 us | 880.00 us | 827.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 881.00 us | on_target | 254.00 us | 469.00 us | 157.00 us | 2.12 ms | 846.00 us | 881.00 us | 843.00 us | 6196 | 8 | 8 | 16728 | 4 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.14 ms | on_target | 256.00 us | 468.00 us | 417.00 us | 1.86 ms | 844.00 us | 882.00 us | 583.00 us | 6118 | 8 | 8 | 44015 | 8 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 999.00 us | on_target | 260.00 us | 460.00 us | 278.00 us | 2.00 ms | 840.00 us | 890.00 us | 722.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 825.00 us | on_target | 256.00 us | 483.00 us | 85.00 us | 2.17 ms | 844.00 us | 867.00 us | 915.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 906.00 us | on_target | 255.00 us | 461.00 us | 189.00 us | 2.09 ms | 845.00 us | 889.00 us | 811.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 916.00 us | on_target | 265.00 us | 451.00 us | 199.00 us | 2.08 ms | 835.00 us | 899.00 us | 801.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 997.00 us | on_target | 247.00 us | 471.00 us | 278.00 us | 2.00 ms | 853.00 us | 879.00 us | 722.00 us | 5958 | 14 | 14 | 28606 | 5 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 917.00 us | on_target | 248.00 us | 459.00 us | 209.00 us | 2.08 ms | 852.00 us | 891.00 us | 791.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 963.00 us | on_target | 260.00 us | 441.00 us | 262.00 us | 2.04 ms | 840.00 us | 909.00 us | 738.00 us | 5761 | 9 | 9 | 23900 | 3 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 866.00 us | on_target | 250.00 us | 444.00 us | 171.00 us | 2.13 ms | 850.00 us | 906.00 us | 829.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 900.00 us | on_target | 250.00 us | 461.00 us | 189.00 us | 2.10 ms | 850.00 us | 889.00 us | 811.00 us | 5691 | 10 | 10 | 16879 | 3 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 863.00 us | on_target | 248.00 us | 456.00 us | 158.00 us | 2.14 ms | 852.00 us | 894.00 us | 842.00 us | 5677 | 8 | 8 | 15495 | 4 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.13 ms | on_target | 248.00 us | 577.00 us | 301.00 us | 1.87 ms | 852.00 us | 773.00 us | 699.00 us | 7905 | 13 | 13 | 30351 | 3 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 874.00 us | on_target | 249.00 us | 507.00 us | 117.00 us | 2.13 ms | 851.00 us | 843.00 us | 883.00 us | 7041 | 6 | 6 | 11430 | 4 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 937.00 us | on_target | 248.00 us | 498.00 us | 191.00 us | 2.06 ms | 852.00 us | 852.00 us | 809.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 907.00 us | on_target | 254.00 us | 485.00 us | 168.00 us | 2.09 ms | 846.00 us | 865.00 us | 832.00 us | 6489 | 9 | 9 | 17349 | 3 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 856.00 us | on_target | 253.00 us | 480.00 us | 122.00 us | 2.14 ms | 847.00 us | 870.00 us | 878.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 883.00 us | on_target | 248.00 us | 480.00 us | 154.00 us | 2.12 ms | 852.00 us | 870.00 us | 846.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 890.00 us | on_target | 246.00 us | 470.00 us | 173.00 us | 2.11 ms | 854.00 us | 880.00 us | 827.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 997.00 us | on_target | 247.00 us | 471.00 us | 278.00 us | 2.00 ms | 853.00 us | 879.00 us | 722.00 us | 5958 | 14 | 14 | 28606 | 5 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 900.00 us | on_target | 250.00 us | 461.00 us | 189.00 us | 2.10 ms | 850.00 us | 889.00 us | 811.00 us | 5691 | 10 | 10 | 16879 | 3 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 825.00 us | on_target | 256.00 us | 483.00 us | 85.00 us | 2.17 ms | 844.00 us | 867.00 us | 915.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 917.00 us | on_target | 248.00 us | 459.00 us | 209.00 us | 2.08 ms | 852.00 us | 891.00 us | 791.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 906.00 us | on_target | 254.00 us | 453.00 us | 198.00 us | 2.09 ms | 846.00 us | 897.00 us | 802.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 863.00 us | on_target | 248.00 us | 456.00 us | 158.00 us | 2.14 ms | 852.00 us | 894.00 us | 842.00 us | 5677 | 8 | 8 | 15495 | 4 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 881.00 us | on_target | 254.00 us | 469.00 us | 157.00 us | 2.12 ms | 846.00 us | 881.00 us | 843.00 us | 6196 | 8 | 8 | 16728 | 4 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.14 ms | on_target | 256.00 us | 468.00 us | 417.00 us | 1.86 ms | 844.00 us | 882.00 us | 583.00 us | 6118 | 8 | 8 | 44015 | 8 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.04 ms | on_target | 261.00 us | 474.00 us | 306.00 us | 1.96 ms | 839.00 us | 876.00 us | 694.00 us | 6277 | 12 | 12 | 29067 | 6 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 906.00 us | on_target | 255.00 us | 461.00 us | 189.00 us | 2.09 ms | 845.00 us | 889.00 us | 811.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 836.00 us | on_target | 255.00 us | 444.00 us | 135.00 us | 2.16 ms | 845.00 us | 906.00 us | 865.00 us | 5312 | 7 | 7 | 13156 | 3 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 866.00 us | on_target | 250.00 us | 444.00 us | 171.00 us | 2.13 ms | 850.00 us | 906.00 us | 829.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 851.00 us | on_target | 253.00 us | 430.00 us | 167.00 us | 2.15 ms | 847.00 us | 920.00 us | 833.00 us | 5562 | 5 | 5 | 19863 | 3 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

