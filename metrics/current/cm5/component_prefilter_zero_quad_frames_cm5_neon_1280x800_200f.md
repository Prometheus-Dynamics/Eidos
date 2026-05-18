# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw`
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
| estimated_total | 2.78 ms | 2.75 ms | 3.33 ms | 4.13 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.00 ms | 987.70 us | 1.07 ms | 1.40 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.15 ms | 1.14 ms | 1.42 ms | 1.68 ms |
| run_length_ccl_scan | 1.13 ms | 1.11 ms | 1.38 ms | 1.63 ms |
| run_length_ccl_finalize | 26.87 us | 26.37 us | 35.61 us | 45.87 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.87 us | 26.37 us | 35.61 us | 45.87 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 626.92 us | 605.50 us | 1.06 ms | 1.88 ms |
| roi_decode | 10.28 us | 9.94 us | 18.24 us | 24.82 us |
| roi_prefilter_candidate_decode_total | 637.73 us | 613.11 us | 1.07 ms | 1.90 ms |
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
| > 2.50 ms | 164 |
| > 3.00 ms | 40 |
| > 3.50 ms | 4 |
| > 4.00 ms | 1 |
| real max | 4.13 ms |
| diagnostic max without single slowest frame | 3.83 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 4 |
| ccl_bound | 9 |
| roi_bound | 9 |
| mixed | 4 |
| aggregate_under_stage_targets | 14 |
| total | 40 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 4 |
| ccl | 9 |
| roi | 9 |
| mask+ccl | 1 |
| mask+roi | 0 |
| ccl+roi | 2 |
| mask+ccl+roi | 1 |
| aggregate_under_stage_targets | 14 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 67 | 4.13 ms | 1.01 ms | 1.25 ms | 1.88 ms | 18534 | 31.01% | 66.64% | 2.34% | 6 | 11115 | 6 | 11115 | 2116 | 5309 |
| ccl | 38 | 3.83 ms | 987.00 us | 1.68 ms | 1.17 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| roi | 67 | 4.13 ms | 1.01 ms | 1.25 ms | 1.88 ms | 18534 | 31.01% | 66.64% | 2.34% | 6 | 11115 | 6 | 11115 | 2116 | 5309 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 67 | 4.13 ms | 1.25 ms | 1.88 ms | 18534 | 5748 | 12352 | 434 | 31.01% | 66.64% | 2.34% | 6 | 11115 | 6 | 11115 | 2116 | 3 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | 1.68 ms | 1.17 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 67 | 4.13 ms | 1.25 ms | 1.88 ms | 18534 | 5748 | 12352 | 434 | 31.01% | 66.64% | 2.34% | 6 | 11115 | 6 | 11115 | 2116 | 3 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 67 | 4.13 ms | 1.01 ms | 1.25 ms | 1.88 ms | 6 | 11115 | 6 | 11115 | 2116 | 3 | 5309 | 18534 | 31.01% | 66.64% | 2.34% |
| 3 | 3.68 ms | 986.00 us | 1.09 ms | 1.60 ms | 13 | 51782 | 13 | 51782 | 16368 | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.33 ms | 979.00 us | 1.15 ms | 1.19 ms | 10 | 39430 | 10 | 39430 | 19153 | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.21 ms | 1.00 ms | 1.04 ms | 1.17 ms | 12 | 38466 | 12 | 38466 | 7176 | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.16 ms | 1.00 ms | 1.06 ms | 1.10 ms | 9 | 35425 | 9 | 35425 | 11934 | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 67
- roi_time: 1.88 ms
- merged_rois: 6
- merged_roi_area: 11115
- largest_roi_area: 2116

| Rank | ROI Area | Share |
| ---: | ---: | ---: |
| 1 | 2116 | 19.03% |
| 2 | 1914 | 17.21% |
| 3 | 1860 | 16.73% |
| 4 | 1848 | 16.62% |
| 5 | 1739 | 15.64% |
| 6 | 1638 | 14.73% |


## Worst ROI Frame Timing Breakdown

- frame: 67
- roi_time: 1.88 ms
- merged_rois: 6
- merged_roi_area: 11115

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 85.00 us | 1739 | 442 | 25.41% | 102 | 433 | 3 | 34 | 0 | 4.52% | 15.64% |
| 2 | 53.00 us | 1638 | 366 | 22.34% | 86 | 342 | 1 | 41 | 0 | 2.82% | 14.73% |
| 3 | 46.00 us | 1914 | 422 | 22.04% | 57 | 301 | 0 | 33 | 0 | 2.44% | 17.21% |
| 4 | 43.00 us | 2116 | 771 | 36.43% | 153 | 552 | 0 | 46 | 1 | 2.28% | 19.03% |
| 5 | 41.00 us | 1848 | 656 | 35.49% | 140 | 503 | 0 | 44 | 1 | 2.18% | 16.62% |
| 6 | 40.00 us | 1860 | 365 | 19.62% | 53 | 337 | 2 | 28 | 1 | 2.12% | 16.73% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 71.49 ms | 81.91% | 367 | 15.79 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 87.28 ms | 64.00 us | 28 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 9.93 ms | 63.10% | 72 | 5.80 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 15.73 ms | 117.00 us | 20 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.30 ms | 71.19% | 2 | 932.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.24 ms | 404.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 487.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.58% | 0.58% |
| 2 | 425.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 1.08% |
| 3 | 414.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 1.58% |
| 4 | 390.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.04% |
| 5 | 351.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.41% | 2.46% |
| 6 | 341.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 2.87% |
| 7 | 341.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.28% |
| 8 | 322.00 us | 8610 | 2480 | 28.80% | 519 | 2325 | 2 | 68 | 0.38% | 3.66% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.68 ms | 1.60 ms | 1.37 ms | 85.91% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 3.83 ms | 1.17 ms | 988.00 us | 84.80% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 3.21 ms | 1.17 ms | 899.00 us | 76.57% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 27 | 3.47 ms | 1.06 ms | 872.00 us | 81.95% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 5 | 49 | 3.54 ms | 1.05 ms | 867.00 us | 82.25% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 6 | 121 | 3.40 ms | 1.12 ms | 826.00 us | 73.42% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 7 | 20 | 3.32 ms | 1.11 ms | 823.00 us | 74.14% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 8 | 117 | 3.28 ms | 1.06 ms | 814.00 us | 76.64% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 9 | 116 | 3.16 ms | 933.00 us | 788.00 us | 84.45% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 10 | 163 | 3.00 ms | 910.00 us | 745.00 us | 81.86% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 11 | 150 | 3.01 ms | 971.00 us | 741.00 us | 76.31% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |
| 12 | 90 | 2.99 ms | 917.00 us | 740.00 us | 80.69% | 15717 | 74.22% | 4 | 6 | 21176 | 2 |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2909 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 168 | 3.22 ms | 218.00 us | 1.05 ms | 1.32 ms | 840.00 us | 47.00 us | 26.00 us | 160.00 us | 20310 | 10 | 25278 |
| 116 | 3.16 ms | 164.00 us | 995.00 us | 1.24 ms | 933.00 us | 105.00 us | 115.00 us | 67.00 us | 18987 | 6 | 40701 |
| 153 | 3.16 ms | 163.00 us | 1.00 ms | 1.23 ms | 931.00 us | 95.00 us | 125.00 us | 69.00 us | 18634 | 11 | 28666 |
| 10 | 3.13 ms | 134.00 us | 1.07 ms | 1.23 ms | 835.00 us | 28.00 us | 124.00 us | 165.00 us | 17833 | 9 | 24033 |
| 11 | 3.13 ms | 128.00 us | 1.03 ms | 1.14 ms | 962.00 us | 73.00 us | 212.00 us | 38.00 us | 17709 | 9 | 25207 |
| 171 | 3.10 ms | 102.00 us | 1.00 ms | 1.28 ms | 818.00 us | 95.00 us | 72.00 us | 182.00 us | 19474 | 9 | 23900 |
| 167 | 3.10 ms | 101.00 us | 981.00 us | 1.24 ms | 876.00 us | 119.00 us | 107.00 us | 124.00 us | 18612 | 11 | 23963 |
| 56 | 3.09 ms | 91.00 us | 986.00 us | 1.26 ms | 845.00 us | 114.00 us | 91.00 us | 155.00 us | 19243 | 10 | 20519 |
| 45 | 3.08 ms | 80.00 us | 980.00 us | 1.26 ms | 839.00 us | 120.00 us | 90.00 us | 161.00 us | 19890 | 11 | 24303 |
| 155 | 3.07 ms | 70.00 us | 1.00 ms | 1.23 ms | 833.00 us | 98.00 us | 117.00 us | 167.00 us | 18632 | 10 | 27279 |
| 157 | 3.02 ms | 24.00 us | 973.00 us | 1.13 ms | 919.00 us | 127.00 us | 219.00 us | 81.00 us | 16723 | 12 | 34474 |
| 70 | 3.02 ms | 22.00 us | 996.00 us | 1.14 ms | 882.00 us | 104.00 us | 207.00 us | 118.00 us | 17116 | 10 | 25338 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 7 | 242.45 | 1133 |
| mask_excess_over_stage_target_us | 0 | 18.65 | 299 |
| ccl_excess_over_stage_target_us | 0 | 32.17 | 328 |
| roi_excess_over_stage_target_us | 0 | 63.35 | 879 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 8 |
| ccl | 17 |
| roi | 15 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 67 | 4.13 ms | roi_bound | 1.01 ms | 1.25 ms | 1.88 ms | -1.13 ms | 94.00 us | 103.00 us | -879.00 us | 5309 | 6 | 6 | 11115 | 3 | 1 | 18534 | 5748 | 12352 | 434 | 17720 | 13267 | 13267 | 0 | 0 | 481 | 439 |
| 38 | 3.83 ms | mixed | 987.00 us | 1.68 ms | 1.17 ms | -830.00 us | 113.00 us | -328.00 us | -165.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.68 ms | roi_bound | 986.00 us | 1.09 ms | 1.60 ms | -678.00 us | 114.00 us | 257.00 us | -598.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 49 | 3.54 ms | mixed | 1.12 ms | 1.37 ms | 1.05 ms | -542.00 us | -18.00 us | -19.00 us | -54.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 3.47 ms | mixed | 983.00 us | 1.42 ms | 1.06 ms | -466.00 us | 117.00 us | -67.00 us | -64.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 3.40 ms | roi_bound | 984.00 us | 1.29 ms | 1.12 ms | -405.00 us | 116.00 us | 55.00 us | -125.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 169 | 3.40 ms | ccl_bound | 1.03 ms | 1.42 ms | 953.00 us | -403.00 us | 73.00 us | -72.00 us | 47.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 111 | 3.37 ms | mask_bound | 1.40 ms | 1.33 ms | 638.00 us | -368.00 us | -299.00 us | 20.00 us | 362.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |
| 130 | 3.36 ms | mask_bound | 1.36 ms | 1.08 ms | 913.00 us | -359.00 us | -259.00 us | 265.00 us | 87.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 161 | 3.33 ms | roi_bound | 979.00 us | 1.15 ms | 1.19 ms | -325.00 us | 121.00 us | 197.00 us | -192.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 3.32 ms | roi_bound | 985.00 us | 1.22 ms | 1.11 ms | -318.00 us | 115.00 us | 129.00 us | -110.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 30 | 3.31 ms | ccl_bound | 1.05 ms | 1.47 ms | 796.00 us | -313.00 us | 53.00 us | -118.00 us | 204.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 117 | 3.28 ms | roi_bound | 1.00 ms | 1.21 ms | 1.06 ms | -279.00 us | 96.00 us | 137.00 us | -62.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 0 | 3.27 ms | mask_bound | 1.24 ms | 1.21 ms | 825.00 us | -271.00 us | -138.00 us | 143.00 us | 175.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 124 | 3.26 ms | ccl_bound | 981.00 us | 1.35 ms | 923.00 us | -258.00 us | 119.00 us | -2.00 us | 77.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 28 | 3.24 ms | ccl_bound | 1.01 ms | 1.49 ms | 742.00 us | -239.00 us | 93.00 us | -139.00 us | 258.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 34 | 3.23 ms | ccl_bound | 982.00 us | 1.40 ms | 851.00 us | -229.00 us | 118.00 us | -45.00 us | 149.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 168 | 3.22 ms | aggregate_under_stage_targets | 1.05 ms | 1.32 ms | 840.00 us | -218.00 us | 47.00 us | 26.00 us | 160.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 199 | 3.21 ms | roi_bound | 1.00 ms | 1.04 ms | 1.17 ms | -215.00 us | 96.00 us | 314.00 us | -174.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 116 | 3.16 ms | aggregate_under_stage_targets | 995.00 us | 1.24 ms | 933.00 us | -164.00 us | 105.00 us | 115.00 us | 67.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 111 | 3.37 ms | mask_bound | 1.40 ms | 1.33 ms | 638.00 us | -368.00 us | -299.00 us | 20.00 us | 362.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |
| 130 | 3.36 ms | mask_bound | 1.36 ms | 1.08 ms | 913.00 us | -359.00 us | -259.00 us | 265.00 us | 87.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 0 | 3.27 ms | mask_bound | 1.24 ms | 1.21 ms | 825.00 us | -271.00 us | -138.00 us | 143.00 us | 175.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 151 | 2.92 ms | on_target | 1.14 ms | 992.00 us | 797.00 us | 75.00 us | -35.00 us | 358.00 us | 203.00 us | 3166 | 12 | 12 | 26367 | 4 | 1 | 14787 | 3689 | 10583 | 515 | 13977 | 11698 | 11698 | 0 | 0 | 600 | 523 |
| 48 | 3.05 ms | mask_bound | 1.13 ms | 1.30 ms | 620.00 us | -50.00 us | -28.00 us | 49.00 us | 380.00 us | 5097 | 8 | 8 | 18476 | 2 | 1 | 20139 | 5620 | 14033 | 486 | 19331 | 15093 | 15093 | 0 | 0 | 574 | 523 |
| 91 | 2.60 ms | on_target | 1.12 ms | 1.19 ms | 288.00 us | 395.00 us | -25.00 us | 160.00 us | 712.00 us | 4830 | 4 | 4 | 9908 | 2 | 1 | 17386 | 5258 | 11722 | 406 | 16554 | 12596 | 12596 | 0 | 0 | 468 | 428 |
| 189 | 2.67 ms | on_target | 1.12 ms | 1.12 ms | 436.00 us | 326.00 us | -21.00 us | 234.00 us | 564.00 us | 3553 | 4 | 4 | 17083 | 2 | 2 | 15741 | 4130 | 11068 | 543 | 14932 | 12272 | 12272 | 0 | 0 | 661 | 577 |
| 49 | 3.54 ms | mixed | 1.12 ms | 1.37 ms | 1.05 ms | -542.00 us | -18.00 us | -19.00 us | -54.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 29 | 3.15 ms | mixed | 1.10 ms | 1.55 ms | 487.00 us | -147.00 us | -4.00 us | -205.00 us | 513.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 10 | 3.13 ms | aggregate_under_stage_targets | 1.07 ms | 1.23 ms | 835.00 us | -134.00 us | 28.00 us | 124.00 us | 165.00 us | 3236 | 9 | 9 | 24033 | 2 | 0 | 17833 | 3834 | 13444 | 555 | 17012 | 14665 | 14665 | 0 | 0 | 666 | 598 |
| 149 | 2.72 ms | on_target | 1.07 ms | 1.01 ms | 630.00 us | 282.00 us | 28.00 us | 335.00 us | 370.00 us | 3189 | 7 | 7 | 22281 | 3 | 1 | 14648 | 3812 | 10259 | 577 | 13838 | 11529 | 11529 | 0 | 0 | 693 | 623 |
| 168 | 3.22 ms | aggregate_under_stage_targets | 1.05 ms | 1.32 ms | 840.00 us | -218.00 us | 47.00 us | 26.00 us | 160.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 51 | 2.99 ms | on_target | 1.05 ms | 1.29 ms | 643.00 us | 14.00 us | 48.00 us | 60.00 us | 357.00 us | 5086 | 8 | 8 | 18143 | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 30 | 3.31 ms | ccl_bound | 1.05 ms | 1.47 ms | 796.00 us | -313.00 us | 53.00 us | -118.00 us | 204.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 109 | 2.70 ms | on_target | 1.05 ms | 1.23 ms | 426.00 us | 297.00 us | 54.00 us | 120.00 us | 574.00 us | 4625 | 5 | 5 | 13762 | 1 | 0 | 18573 | 5143 | 12939 | 491 | 17743 | 13981 | 13981 | 0 | 0 | 551 | 518 |
| 128 | 2.60 ms | on_target | 1.05 ms | 1.10 ms | 451.00 us | 399.00 us | 54.00 us | 248.00 us | 549.00 us | 4123 | 5 | 5 | 14079 | 1 | 1 | 16119 | 4606 | 11055 | 458 | 15301 | 12055 | 12055 | 0 | 0 | 542 | 483 |
| 115 | 2.93 ms | on_target | 1.04 ms | 1.25 ms | 652.00 us | 66.00 us | 64.00 us | 105.00 us | 348.00 us | 5110 | 6 | 6 | 24125 | 2 | 2 | 19216 | 5677 | 13005 | 534 | 18392 | 14145 | 14145 | 0 | 0 | 606 | 567 |
| 187 | 2.55 ms | on_target | 1.04 ms | 1.09 ms | 426.00 us | 448.00 us | 64.00 us | 262.00 us | 574.00 us | 3770 | 5 | 5 | 15872 | 2 | 2 | 16243 | 4298 | 11435 | 510 | 15422 | 12554 | 12554 | 0 | 0 | 609 | 528 |
| 190 | 2.54 ms | on_target | 1.03 ms | 1.04 ms | 468.00 us | 461.00 us | 67.00 us | 313.00 us | 532.00 us | 3520 | 5 | 5 | 16176 | 2 | 2 | 15737 | 4050 | 11165 | 522 | 14912 | 12302 | 12302 | 0 | 0 | 615 | 530 |
| 32 | 2.76 ms | on_target | 1.03 ms | 1.41 ms | 323.00 us | 236.00 us | 69.00 us | -60.00 us | 677.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 987.00 us | 1.68 ms | 1.17 ms | -830.00 us | 113.00 us | -328.00 us | -165.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 29 | 3.15 ms | mixed | 1.10 ms | 1.55 ms | 487.00 us | -147.00 us | -4.00 us | -205.00 us | 513.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 39 | 2.89 ms | on_target | 981.00 us | 1.50 ms | 403.00 us | 110.00 us | 119.00 us | -154.00 us | 597.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.24 ms | ccl_bound | 1.01 ms | 1.49 ms | 742.00 us | -239.00 us | 93.00 us | -139.00 us | 258.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 30 | 3.31 ms | ccl_bound | 1.05 ms | 1.47 ms | 796.00 us | -313.00 us | 53.00 us | -118.00 us | 204.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 37 | 3.07 ms | ccl_bound | 980.00 us | 1.46 ms | 628.00 us | -71.00 us | 120.00 us | -112.00 us | 372.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 3.00 ms | on_target | 1.03 ms | 1.45 ms | 520.00 us | 3.00 us | 73.00 us | -99.00 us | 480.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 35 | 3.04 ms | ccl_bound | 987.00 us | 1.43 ms | 615.00 us | -35.00 us | 113.00 us | -82.00 us | 385.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 169 | 3.40 ms | ccl_bound | 1.03 ms | 1.42 ms | 953.00 us | -403.00 us | 73.00 us | -72.00 us | 47.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 27 | 3.47 ms | mixed | 983.00 us | 1.42 ms | 1.06 ms | -466.00 us | 117.00 us | -67.00 us | -64.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 53 | 3.01 ms | ccl_bound | 991.00 us | 1.42 ms | 598.00 us | -7.00 us | 109.00 us | -67.00 us | 402.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 32 | 2.76 ms | on_target | 1.03 ms | 1.41 ms | 323.00 us | 236.00 us | 69.00 us | -60.00 us | 677.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 40 | 2.98 ms | on_target | 1.03 ms | 1.40 ms | 558.00 us | 17.00 us | 72.00 us | -46.00 us | 442.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 34 | 3.23 ms | ccl_bound | 982.00 us | 1.40 ms | 851.00 us | -229.00 us | 118.00 us | -45.00 us | 149.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.91 ms | on_target | 987.00 us | 1.39 ms | 532.00 us | 89.00 us | 113.00 us | -41.00 us | 468.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 36 | 3.11 ms | ccl_bound | 981.00 us | 1.38 ms | 747.00 us | -110.00 us | 119.00 us | -31.00 us | 253.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 49 | 3.54 ms | mixed | 1.12 ms | 1.37 ms | 1.05 ms | -542.00 us | -18.00 us | -19.00 us | -54.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 124 | 3.26 ms | ccl_bound | 981.00 us | 1.35 ms | 923.00 us | -258.00 us | 119.00 us | -2.00 us | 77.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 123 | 2.88 ms | on_target | 979.00 us | 1.34 ms | 560.00 us | 121.00 us | 121.00 us | 10.00 us | 440.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 111 | 3.37 ms | mask_bound | 1.40 ms | 1.33 ms | 638.00 us | -368.00 us | -299.00 us | 20.00 us | 362.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 67 | 4.13 ms | roi_bound | 1.01 ms | 1.25 ms | 1.88 ms | -1.13 ms | 94.00 us | 103.00 us | -879.00 us | 5309 | 6 | 6 | 11115 | 3 | 1 | 18534 | 5748 | 12352 | 434 | 17720 | 13267 | 13267 | 0 | 0 | 481 | 439 |
| 3 | 3.68 ms | roi_bound | 986.00 us | 1.09 ms | 1.60 ms | -678.00 us | 114.00 us | 257.00 us | -598.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.33 ms | roi_bound | 979.00 us | 1.15 ms | 1.19 ms | -325.00 us | 121.00 us | 197.00 us | -192.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.21 ms | roi_bound | 1.00 ms | 1.04 ms | 1.17 ms | -215.00 us | 96.00 us | 314.00 us | -174.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.83 ms | mixed | 987.00 us | 1.68 ms | 1.17 ms | -830.00 us | 113.00 us | -328.00 us | -165.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 3.40 ms | roi_bound | 984.00 us | 1.29 ms | 1.12 ms | -405.00 us | 116.00 us | 55.00 us | -125.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 3.32 ms | roi_bound | 985.00 us | 1.22 ms | 1.11 ms | -318.00 us | 115.00 us | 129.00 us | -110.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 3.16 ms | roi_bound | 1.00 ms | 1.06 ms | 1.10 ms | -160.00 us | 99.00 us | 292.00 us | -100.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 27 | 3.47 ms | mixed | 983.00 us | 1.42 ms | 1.06 ms | -466.00 us | 117.00 us | -67.00 us | -64.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 117 | 3.28 ms | roi_bound | 1.00 ms | 1.21 ms | 1.06 ms | -279.00 us | 96.00 us | 137.00 us | -62.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 3.54 ms | mixed | 1.12 ms | 1.37 ms | 1.05 ms | -542.00 us | -18.00 us | -19.00 us | -54.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 3.16 ms | roi_bound | 980.00 us | 1.17 ms | 1.01 ms | -161.00 us | 120.00 us | 181.00 us | -11.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 150 | 3.01 ms | aggregate_under_stage_targets | 1.02 ms | 1.02 ms | 971.00 us | -12.00 us | 77.00 us | 333.00 us | 29.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 11 | 3.13 ms | aggregate_under_stage_targets | 1.03 ms | 1.14 ms | 962.00 us | -128.00 us | 73.00 us | 212.00 us | 38.00 us | 3123 | 9 | 9 | 25207 | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 169 | 3.40 ms | ccl_bound | 1.03 ms | 1.42 ms | 953.00 us | -403.00 us | 73.00 us | -72.00 us | 47.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 116 | 3.16 ms | aggregate_under_stage_targets | 995.00 us | 1.24 ms | 933.00 us | -164.00 us | 105.00 us | 115.00 us | 67.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 3.16 ms | aggregate_under_stage_targets | 1.00 ms | 1.23 ms | 931.00 us | -163.00 us | 95.00 us | 125.00 us | 69.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 124 | 3.26 ms | ccl_bound | 981.00 us | 1.35 ms | 923.00 us | -258.00 us | 119.00 us | -2.00 us | 77.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 157 | 3.02 ms | aggregate_under_stage_targets | 973.00 us | 1.13 ms | 919.00 us | -24.00 us | 127.00 us | 219.00 us | 81.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 90 | 2.99 ms | on_target | 1.00 ms | 1.07 ms | 917.00 us | 8.00 us | 99.00 us | 277.00 us | 83.00 us | 3868 | 6 | 6 | 21176 | 2 | 1 | 15696 | 4295 | 10975 | 426 | 14894 | 11883 | 11883 | 0 | 0 | 482 | 427 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.40 ms | roi_bound | 984.00 us | 1.29 ms | 1.12 ms | -405.00 us | 116.00 us | 55.00 us | -125.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.68 ms | roi_bound | 986.00 us | 1.09 ms | 1.60 ms | -678.00 us | 114.00 us | 257.00 us | -598.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.28 ms | roi_bound | 1.00 ms | 1.21 ms | 1.06 ms | -279.00 us | 96.00 us | 137.00 us | -62.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.26 ms | ccl_bound | 981.00 us | 1.35 ms | 923.00 us | -258.00 us | 119.00 us | -2.00 us | 77.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 3.36 ms | mask_bound | 1.36 ms | 1.08 ms | 913.00 us | -359.00 us | -259.00 us | 265.00 us | 87.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.96 ms | on_target | 975.00 us | 1.16 ms | 824.00 us | 42.00 us | 125.00 us | 192.00 us | 176.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.16 ms | aggregate_under_stage_targets | 995.00 us | 1.24 ms | 933.00 us | -164.00 us | 105.00 us | 115.00 us | 67.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.33 ms | roi_bound | 979.00 us | 1.15 ms | 1.19 ms | -325.00 us | 121.00 us | 197.00 us | -192.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.79 ms | on_target | 991.00 us | 1.03 ms | 775.00 us | 207.00 us | 109.00 us | 324.00 us | 225.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.21 ms | roi_bound | 1.00 ms | 1.04 ms | 1.17 ms | -215.00 us | 96.00 us | 314.00 us | -174.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.16 ms | roi_bound | 980.00 us | 1.17 ms | 1.01 ms | -161.00 us | 120.00 us | 181.00 us | -11.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.16 ms | roi_bound | 1.00 ms | 1.06 ms | 1.10 ms | -160.00 us | 99.00 us | 292.00 us | -100.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.02 ms | aggregate_under_stage_targets | 973.00 us | 1.13 ms | 919.00 us | -24.00 us | 127.00 us | 219.00 us | 81.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.32 ms | roi_bound | 985.00 us | 1.22 ms | 1.11 ms | -318.00 us | 115.00 us | 129.00 us | -110.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.54 ms | mixed | 1.12 ms | 1.37 ms | 1.05 ms | -542.00 us | -18.00 us | -19.00 us | -54.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.83 ms | mixed | 987.00 us | 1.68 ms | 1.17 ms | -830.00 us | 113.00 us | -328.00 us | -165.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.89 ms | on_target | 983.00 us | 1.05 ms | 851.00 us | 112.00 us | 117.00 us | 297.00 us | 149.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 3.01 ms | aggregate_under_stage_targets | 1.02 ms | 1.02 ms | 971.00 us | -12.00 us | 77.00 us | 333.00 us | 29.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.76 ms | on_target | 985.00 us | 1.05 ms | 725.00 us | 242.00 us | 115.00 us | 303.00 us | 275.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.40 ms | ccl_bound | 1.03 ms | 1.42 ms | 953.00 us | -403.00 us | 73.00 us | -72.00 us | 47.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 987.00 us | 1.68 ms | 1.17 ms | -830.00 us | 113.00 us | -328.00 us | -165.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.89 ms | on_target | 981.00 us | 1.50 ms | 403.00 us | 110.00 us | 119.00 us | -154.00 us | 597.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.24 ms | ccl_bound | 1.01 ms | 1.49 ms | 742.00 us | -239.00 us | 93.00 us | -139.00 us | 258.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 3.15 ms | mixed | 1.10 ms | 1.55 ms | 487.00 us | -147.00 us | -4.00 us | -205.00 us | 513.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.07 ms | ccl_bound | 980.00 us | 1.46 ms | 628.00 us | -71.00 us | 120.00 us | -112.00 us | 372.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 3.00 ms | on_target | 1.03 ms | 1.45 ms | 520.00 us | 3.00 us | 73.00 us | -99.00 us | 480.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.40 ms | ccl_bound | 1.03 ms | 1.42 ms | 953.00 us | -403.00 us | 73.00 us | -72.00 us | 47.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.31 ms | ccl_bound | 1.05 ms | 1.47 ms | 796.00 us | -313.00 us | 53.00 us | -118.00 us | 204.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.98 ms | on_target | 1.03 ms | 1.40 ms | 558.00 us | 17.00 us | 72.00 us | -46.00 us | 442.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.26 ms | ccl_bound | 981.00 us | 1.35 ms | 923.00 us | -258.00 us | 119.00 us | -2.00 us | 77.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.22 ms | aggregate_under_stage_targets | 1.05 ms | 1.32 ms | 840.00 us | -218.00 us | 47.00 us | 26.00 us | 160.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.76 ms | on_target | 1.03 ms | 1.41 ms | 323.00 us | 236.00 us | 69.00 us | -60.00 us | 677.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.88 ms | on_target | 979.00 us | 1.34 ms | 560.00 us | 121.00 us | 121.00 us | 10.00 us | 440.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.95 ms | on_target | 1.00 ms | 1.30 ms | 640.00 us | 51.00 us | 96.00 us | 46.00 us | 360.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.47 ms | mixed | 983.00 us | 1.42 ms | 1.06 ms | -466.00 us | 117.00 us | -67.00 us | -64.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.11 ms | ccl_bound | 981.00 us | 1.38 ms | 747.00 us | -110.00 us | 119.00 us | -31.00 us | 253.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.10 ms | aggregate_under_stage_targets | 1.00 ms | 1.28 ms | 818.00 us | -102.00 us | 95.00 us | 72.00 us | 182.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.92 ms | on_target | 984.00 us | 1.33 ms | 604.00 us | 83.00 us | 116.00 us | 22.00 us | 396.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.04 ms | ccl_bound | 987.00 us | 1.43 ms | 615.00 us | -35.00 us | 113.00 us | -82.00 us | 385.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.91 ms | on_target | 987.00 us | 1.39 ms | 532.00 us | 89.00 us | 113.00 us | -41.00 us | 468.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.83 ms | mixed | 987.00 us | 1.68 ms | 1.17 ms | -830.00 us | 113.00 us | -328.00 us | -165.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.89 ms | on_target | 981.00 us | 1.50 ms | 403.00 us | 110.00 us | 119.00 us | -154.00 us | 597.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.24 ms | ccl_bound | 1.01 ms | 1.49 ms | 742.00 us | -239.00 us | 93.00 us | -139.00 us | 258.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.07 ms | ccl_bound | 980.00 us | 1.46 ms | 628.00 us | -71.00 us | 120.00 us | -112.00 us | 372.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 3.15 ms | mixed | 1.10 ms | 1.55 ms | 487.00 us | -147.00 us | -4.00 us | -205.00 us | 513.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 3.00 ms | on_target | 1.03 ms | 1.45 ms | 520.00 us | 3.00 us | 73.00 us | -99.00 us | 480.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.31 ms | ccl_bound | 1.05 ms | 1.47 ms | 796.00 us | -313.00 us | 53.00 us | -118.00 us | 204.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.47 ms | mixed | 983.00 us | 1.42 ms | 1.06 ms | -466.00 us | 117.00 us | -67.00 us | -64.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.04 ms | ccl_bound | 987.00 us | 1.43 ms | 615.00 us | -35.00 us | 113.00 us | -82.00 us | 385.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.76 ms | on_target | 1.03 ms | 1.41 ms | 323.00 us | 236.00 us | 69.00 us | -60.00 us | 677.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.11 ms | ccl_bound | 981.00 us | 1.38 ms | 747.00 us | -110.00 us | 119.00 us | -31.00 us | 253.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.23 ms | ccl_bound | 982.00 us | 1.40 ms | 851.00 us | -229.00 us | 118.00 us | -45.00 us | 149.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.91 ms | on_target | 987.00 us | 1.39 ms | 532.00 us | 89.00 us | 113.00 us | -41.00 us | 468.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.98 ms | on_target | 1.03 ms | 1.40 ms | 558.00 us | 17.00 us | 72.00 us | -46.00 us | 442.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.26 ms | ccl_bound | 981.00 us | 1.35 ms | 923.00 us | -258.00 us | 119.00 us | -2.00 us | 77.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.40 ms | ccl_bound | 1.03 ms | 1.42 ms | 953.00 us | -403.00 us | 73.00 us | -72.00 us | 47.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.88 ms | on_target | 979.00 us | 1.34 ms | 560.00 us | 121.00 us | 121.00 us | 10.00 us | 440.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.85 ms | on_target | 1.03 ms | 1.32 ms | 499.00 us | 150.00 us | 74.00 us | 25.00 us | 501.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.92 ms | on_target | 984.00 us | 1.33 ms | 604.00 us | 83.00 us | 116.00 us | 22.00 us | 396.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 3.37 ms | mask_bound | 1.40 ms | 1.33 ms | 638.00 us | -368.00 us | -299.00 us | 20.00 us | 362.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

