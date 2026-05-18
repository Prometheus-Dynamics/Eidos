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
| estimated_total | 2.77 ms | 2.75 ms | 3.31 ms | 4.38 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.00 ms | 986.68 us | 1.07 ms | 1.43 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.14 ms | 1.13 ms | 1.40 ms | 1.67 ms |
| run_length_ccl_scan | 1.12 ms | 1.10 ms | 1.36 ms | 1.62 ms |
| run_length_ccl_finalize | 26.11 us | 25.41 us | 34.50 us | 42.72 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.11 us | 25.41 us | 34.50 us | 42.72 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 628.41 us | 609.04 us | 1.09 ms | 2.06 ms |
| roi_decode | 11.04 us | 9.67 us | 21.57 us | 78.41 us |
| roi_prefilter_candidate_decode_total | 639.88 us | 614.87 us | 1.11 ms | 2.09 ms |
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
| > 3.00 ms | 38 |
| > 3.50 ms | 3 |
| > 4.00 ms | 1 |
| real max | 4.38 ms |
| diagnostic max without single slowest frame | 3.82 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 3 |
| ccl_bound | 7 |
| roi_bound | 12 |
| mixed | 2 |
| aggregate_under_stage_targets | 14 |
| total | 38 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 3 |
| ccl | 7 |
| roi | 12 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 14 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 124 | 4.38 ms | 973.00 us | 1.34 ms | 2.06 ms | 20882 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 6118 |
| ccl | 38 | 3.82 ms | 982.00 us | 1.67 ms | 1.17 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| roi | 124 | 4.38 ms | 973.00 us | 1.34 ms | 2.06 ms | 20882 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 6118 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 4.38 ms | 1.34 ms | 2.06 ms | 20882 | 6651 | 13671 | 560 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 6 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | 1.67 ms | 1.17 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 4.38 ms | 1.34 ms | 2.06 ms | 20882 | 6651 | 13671 | 560 | 31.85% | 65.46% | 2.68% | 8 | 44015 | 8 | 44015 | 13837 | 6 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 4.38 ms | 973.00 us | 1.34 ms | 2.06 ms | 8 | 44015 | 8 | 44015 | 13837 | 6 | 6118 | 20882 | 31.85% | 65.46% | 2.68% |
| 3 | 3.69 ms | 1.00 ms | 1.08 ms | 1.60 ms | 13 | 51782 | 13 | 51782 | 16368 | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.34 ms | 988.00 us | 1.14 ms | 1.21 ms | 10 | 39430 | 10 | 39430 | 19153 | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.23 ms | 1.00 ms | 1.03 ms | 1.19 ms | 12 | 38466 | 12 | 38466 | 7176 | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.13 ms | 972.00 us | 1.04 ms | 1.11 ms | 9 | 35425 | 9 | 35425 | 11934 | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 124
- roi_time: 2.06 ms
- merged_rois: 8
- merged_roi_area: 44015
- largest_roi_area: 13837

| Rank | ROI Area | Share |
| ---: | ---: | ---: |
| 1 | 13837 | 31.43% |
| 2 | 8774 | 19.93% |
| 3 | 6510 | 14.79% |
| 4 | 3843 | 8.73% |
| 5 | 3186 | 7.23% |
| 6 | 2890 | 6.56% |
| 7 | 2625 | 5.96% |
| 8 | 2350 | 5.33% |


## Worst ROI Frame Timing Breakdown

- frame: 124
- roi_time: 2.06 ms
- merged_rois: 8
- merged_roi_area: 44015

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 939.00 us | 2890 | 719 | 24.87% | 174 | 843 | 0 | 34 | 0 | 45.58% | 6.56% |
| 2 | 354.00 us | 8774 | 2366 | 26.96% | 587 | 2482 | 2 | 105 | 1 | 17.18% | 19.93% |
| 3 | 166.00 us | 13837 | 4156 | 30.03% | 913 | 3979 | 2 | 99 | 1 | 8.05% | 31.43% |
| 4 | 126.00 us | 6510 | 1772 | 27.21% | 445 | 1823 | 4 | 89 | 1 | 6.11% | 14.79% |
| 5 | 82.00 us | 2350 | 906 | 38.55% | 153 | 788 | 0 | 47 | 0 | 3.98% | 5.33% |
| 6 | 70.00 us | 3843 | 1341 | 34.89% | 207 | 787 | 0 | 63 | 1 | 3.39% | 8.73% |
| 7 | 55.00 us | 2625 | 584 | 22.24% | 102 | 545 | 0 | 35 | 1 | 2.66% | 5.96% |
| 8 | 51.00 us | 3186 | 1082 | 33.96% | 180 | 703 | 0 | 59 | 1 | 2.47% | 7.23% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 72.31 ms | 81.60% | 367 | 16.30 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 88.61 ms | 65.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 9.98 ms | 62.30% | 72 | 6.04 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 16.02 ms | 119.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.45 ms | 72.01% | 2 | 952.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.40 ms | 425.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 939.00 us | 2890 | 719 | 24.87% | 174 | 843 | 0 | 34 | 1.10% | 1.10% |
| 2 | 523.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.61% | 1.72% |
| 3 | 505.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.59% | 2.32% |
| 4 | 418.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 2.81% |
| 5 | 394.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 3.27% |
| 6 | 373.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.44% | 3.71% |
| 7 | 343.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 4.12% |
| 8 | 340.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.40% | 4.52% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 3.69 ms | 1.60 ms | 1.37 ms | 85.38% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 124 | 4.38 ms | 2.06 ms | 1.02 ms | 49.56% | 5240 | 11.90% | 2 | 8 | 44015 | 6 |
| 3 | 38 | 3.82 ms | 1.17 ms | 990.00 us | 84.54% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 4 | 199 | 3.23 ms | 1.19 ms | 912.00 us | 76.63% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 5 | 116 | 3.31 ms | 1.06 ms | 884.00 us | 83.00% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 6 | 49 | 3.31 ms | 1.04 ms | 873.00 us | 83.70% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 7 | 117 | 3.32 ms | 1.11 ms | 854.00 us | 76.72% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 8 | 27 | 3.41 ms | 1.02 ms | 832.00 us | 81.64% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 9 | 20 | 3.34 ms | 1.13 ms | 831.00 us | 73.73% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 10 | 121 | 3.40 ms | 1.12 ms | 821.00 us | 73.10% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 11 | 163 | 3.01 ms | 926.00 us | 760.00 us | 82.07% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |
| 12 | 13 | 3.13 ms | 1.11 ms | 746.00 us | 67.26% | 27412 | 77.38% | 7 | 9 | 35425 | 2 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 1.37 ms | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 124 | 1.02 ms | 2 | 5240 | 2 | 0 | 0 | small |
| 3 | 38 | 990.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 4 | 199 | 912.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 5 | 116 | 884.00 us | 6 | 40701 | 5 | 0 | 1 | small |
| 6 | 49 | 873.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 7 | 117 | 854.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 8 | 27 | 832.00 us | 12 | 26041 | 12 | 0 | 0 | small |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2419 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 169 | 3.25 ms | 245.00 us | 984.00 us | 1.34 ms | 924.00 us | 116.00 us | 14.00 us | 76.00 us | 20835 | 12 | 29067 |
| 153 | 3.14 ms | 140.00 us | 972.00 us | 1.21 ms | 954.00 us | 128.00 us | 137.00 us | 46.00 us | 18634 | 11 | 28666 |
| 173 | 3.11 ms | 106.00 us | 1.07 ms | 1.17 ms | 867.00 us | 29.00 us | 183.00 us | 133.00 us | 17435 | 12 | 27959 |
| 168 | 3.10 ms | 95.00 us | 976.00 us | 1.30 ms | 817.00 us | 124.00 us | 50.00 us | 183.00 us | 20310 | 10 | 25278 |
| 155 | 3.09 ms | 87.00 us | 1.01 ms | 1.23 ms | 850.00 us | 92.00 us | 122.00 us | 150.00 us | 18632 | 10 | 27279 |
| 171 | 3.08 ms | 85.00 us | 1.01 ms | 1.26 ms | 813.00 us | 90.00 us | 89.00 us | 187.00 us | 19474 | 9 | 23900 |
| 45 | 3.07 ms | 73.00 us | 973.00 us | 1.25 ms | 844.00 us | 127.00 us | 95.00 us | 156.00 us | 19890 | 11 | 24303 |
| 157 | 3.04 ms | 39.00 us | 993.00 us | 1.12 ms | 930.00 us | 107.00 us | 234.00 us | 70.00 us | 16723 | 12 | 34474 |
| 113 | 3.03 ms | 26.00 us | 993.00 us | 1.30 ms | 730.00 us | 107.00 us | 49.00 us | 270.00 us | 19526 | 8 | 23637 |
| 56 | 3.02 ms | 23.00 us | 1.01 ms | 1.25 ms | 762.00 us | 92.00 us | 97.00 us | 238.00 us | 19243 | 10 | 20519 |
| 126 | 3.02 ms | 15.00 us | 990.00 us | 1.15 ms | 869.00 us | 110.00 us | 196.00 us | 131.00 us | 17284 | 7 | 42000 |
| 163 | 3.01 ms | 12.00 us | 993.00 us | 1.09 ms | 926.00 us | 107.00 us | 258.00 us | 74.00 us | 16354 | 10 | 28709 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 8 | 226.42 | 1378 |
| mask_excess_over_stage_target_us | 0 | 8.63 | 124 |
| ccl_excess_over_stage_target_us | 0 | 23.42 | 317 |
| roi_excess_over_stage_target_us | 0 | 77.63 | 1060 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 9 |
| ccl | 14 |
| roi | 15 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 4.38 ms | roi_bound | 973.00 us | 1.34 ms | 2.06 ms | -1.38 ms | 127.00 us | 6.00 us | -1.06 ms | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 38 | 3.82 ms | mixed | 982.00 us | 1.67 ms | 1.17 ms | -820.00 us | 118.00 us | -317.00 us | -171.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.69 ms | roi_bound | 1.00 ms | 1.08 ms | 1.60 ms | -685.00 us | 100.00 us | 266.00 us | -601.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 27 | 3.41 ms | mixed | 972.00 us | 1.42 ms | 1.02 ms | -407.00 us | 128.00 us | -66.00 us | -19.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 3.40 ms | roi_bound | 991.00 us | 1.28 ms | 1.12 ms | -400.00 us | 109.00 us | 65.00 us | -123.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 161 | 3.34 ms | roi_bound | 988.00 us | 1.14 ms | 1.21 ms | -339.00 us | 112.00 us | 208.00 us | -208.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 3.34 ms | roi_bound | 981.00 us | 1.23 ms | 1.13 ms | -338.00 us | 119.00 us | 121.00 us | -127.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 117 | 3.32 ms | roi_bound | 998.00 us | 1.21 ms | 1.11 ms | -320.00 us | 102.00 us | 142.00 us | -113.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 49 | 3.31 ms | roi_bound | 979.00 us | 1.29 ms | 1.04 ms | -312.00 us | 121.00 us | 61.00 us | -43.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 116 | 3.31 ms | roi_bound | 1.01 ms | 1.24 ms | 1.06 ms | -308.00 us | 93.00 us | 115.00 us | -65.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 156 | 3.26 ms | mask_bound | 1.22 ms | 1.26 ms | 771.00 us | -260.00 us | -124.00 us | 87.00 us | 229.00 us | 4680 | 9 | 9 | 21287 | 1 | 0 | 17489 | 5256 | 11679 | 554 | 16661 | 12874 | 12874 | 0 | 0 | 641 | 576 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 984.00 us | 1.34 ms | 924.00 us | -245.00 us | 116.00 us | 14.00 us | 76.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 199 | 3.23 ms | roi_bound | 1.00 ms | 1.03 ms | 1.19 ms | -225.00 us | 95.00 us | 321.00 us | -190.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 158 | 3.22 ms | roi_bound | 998.00 us | 1.14 ms | 1.09 ms | -223.00 us | 102.00 us | 214.00 us | -88.00 us | 4705 | 11 | 11 | 24990 | 5 | 0 | 17008 | 5305 | 11136 | 567 | 16191 | 12385 | 12385 | 0 | 0 | 682 | 600 |
| 34 | 3.22 ms | ccl_bound | 1.04 ms | 1.38 ms | 795.00 us | -217.00 us | 55.00 us | -26.00 us | 205.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 167 | 3.20 ms | mask_bound | 1.18 ms | 1.20 ms | 816.00 us | -204.00 us | -84.00 us | 147.00 us | 184.00 us | 5054 | 11 | 11 | 23963 | 2 | 1 | 18612 | 5603 | 12495 | 514 | 17806 | 13637 | 13637 | 0 | 0 | 628 | 549 |
| 28 | 3.20 ms | ccl_bound | 975.00 us | 1.48 ms | 748.00 us | -203.00 us | 125.00 us | -129.00 us | 252.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 0 | 3.19 ms | mask_bound | 1.22 ms | 1.19 ms | 776.00 us | -186.00 us | -120.00 us | 161.00 us | 224.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 160 | 3.18 ms | roi_bound | 989.00 us | 1.16 ms | 1.03 ms | -182.00 us | 111.00 us | 191.00 us | -33.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 36 | 3.16 ms | ccl_bound | 1.00 ms | 1.41 ms | 753.00 us | -162.00 us | 99.00 us | -57.00 us | 247.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 75 | 2.94 ms | on_target | 1.43 ms | 1.04 ms | 465.00 us | 64.00 us | -329.00 us | 310.00 us | 535.00 us | 3722 | 6 | 6 | 13668 | 1 | 1 | 15065 | 4224 | 10374 | 467 | 14243 | 11393 | 11393 | 0 | 0 | 552 | 502 |
| 96 | 2.84 ms | on_target | 1.39 ms | 1.03 ms | 421.00 us | 156.00 us | -294.00 us | 322.00 us | 579.00 us | 3979 | 6 | 6 | 13733 | 2 | 2 | 15176 | 4444 | 10295 | 437 | 14361 | 11246 | 11246 | 0 | 0 | 514 | 465 |
| 136 | 2.65 ms | on_target | 1.29 ms | 905.00 us | 455.00 us | 351.00 us | -188.00 us | 445.00 us | 545.00 us | 2593 | 6 | 6 | 15262 | 3 | 2 | 13254 | 3042 | 9760 | 452 | 12443 | 10722 | 10722 | 0 | 0 | 510 | 449 |
| 156 | 3.26 ms | mask_bound | 1.22 ms | 1.26 ms | 771.00 us | -260.00 us | -124.00 us | 87.00 us | 229.00 us | 4680 | 9 | 9 | 21287 | 1 | 0 | 17489 | 5256 | 11679 | 554 | 16661 | 12874 | 12874 | 0 | 0 | 641 | 576 |
| 0 | 3.19 ms | mask_bound | 1.22 ms | 1.19 ms | 776.00 us | -186.00 us | -120.00 us | 161.00 us | 224.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 167 | 3.20 ms | mask_bound | 1.18 ms | 1.20 ms | 816.00 us | -204.00 us | -84.00 us | 147.00 us | 184.00 us | 5054 | 11 | 11 | 23963 | 2 | 1 | 18612 | 5603 | 12495 | 514 | 17806 | 13637 | 13637 | 0 | 0 | 628 | 549 |
| 173 | 3.11 ms | aggregate_under_stage_targets | 1.07 ms | 1.17 ms | 867.00 us | -106.00 us | 29.00 us | 183.00 us | 133.00 us | 4671 | 12 | 12 | 27959 | 5 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |
| 194 | 2.60 ms | on_target | 1.07 ms | 1.09 ms | 433.00 us | 405.00 us | 31.00 us | 258.00 us | 567.00 us | 3853 | 5 | 5 | 15395 | 2 | 2 | 16914 | 4426 | 11932 | 556 | 16090 | 13145 | 13145 | 0 | 0 | 657 | 573 |
| 134 | 2.31 ms | on_target | 1.07 ms | 935.00 us | 308.00 us | 689.00 us | 32.00 us | 415.00 us | 692.00 us | 2775 | 5 | 5 | 11931 | 3 | 2 | 13647 | 3280 | 9872 | 495 | 12845 | 10935 | 10935 | 0 | 0 | 568 | 505 |
| 115 | 3.01 ms | aggregate_under_stage_targets | 1.06 ms | 1.25 ms | 693.00 us | -8.00 us | 35.00 us | 101.00 us | 307.00 us | 5110 | 6 | 6 | 24125 | 2 | 2 | 19216 | 5677 | 13005 | 534 | 18392 | 14145 | 14145 | 0 | 0 | 606 | 567 |
| 35 | 3.14 ms | ccl_bound | 1.05 ms | 1.46 ms | 628.00 us | -143.00 us | 49.00 us | -113.00 us | 372.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 54 | 3.03 ms | ccl_bound | 1.05 ms | 1.37 ms | 614.00 us | -30.00 us | 51.00 us | -17.00 us | 386.00 us | 5330 | 7 | 7 | 17320 | 0 | 0 | 19816 | 5862 | 13480 | 474 | 19009 | 14525 | 14525 | 0 | 0 | 571 | 532 |
| 125 | 2.72 ms | on_target | 1.05 ms | 1.20 ms | 475.00 us | 279.00 us | 51.00 us | 153.00 us | 525.00 us | 4891 | 7 | 7 | 16518 | 4 | 0 | 18036 | 5437 | 12060 | 539 | 17196 | 13207 | 13207 | 0 | 0 | 608 | 546 |
| 17 | 2.98 ms | on_target | 1.05 ms | 1.09 ms | 839.00 us | 20.00 us | 53.00 us | 258.00 us | 161.00 us | 3378 | 8 | 8 | 24167 | 2 | 0 | 17587 | 3849 | 13308 | 430 | 16765 | 14253 | 14253 | 0 | 0 | 515 | 471 |
| 34 | 3.22 ms | ccl_bound | 1.04 ms | 1.38 ms | 795.00 us | -217.00 us | 55.00 us | -26.00 us | 205.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 74 | 2.83 ms | on_target | 1.04 ms | 1.01 ms | 776.00 us | 173.00 us | 58.00 us | 342.00 us | 224.00 us | 3538 | 10 | 9 | 22669 | 2 | 0 | 14928 | 4004 | 10487 | 437 | 14112 | 11432 | 11432 | 0 | 0 | 508 | 466 |
| 135 | 2.48 ms | on_target | 1.04 ms | 941.00 us | 495.00 us | 521.00 us | 58.00 us | 409.00 us | 505.00 us | 2737 | 7 | 7 | 17825 | 2 | 2 | 13723 | 3263 | 9954 | 506 | 12925 | 11056 | 11056 | 0 | 0 | 596 | 526 |
| 16 | 2.77 ms | on_target | 1.03 ms | 1.12 ms | 611.00 us | 234.00 us | 67.00 us | 228.00 us | 389.00 us | 3090 | 8 | 8 | 17698 | 0 | 0 | 16747 | 3600 | 12711 | 436 | 15931 | 13683 | 13683 | 0 | 0 | 536 | 510 |
| 174 | 2.91 ms | on_target | 1.03 ms | 1.14 ms | 737.00 us | 94.00 us | 69.00 us | 213.00 us | 263.00 us | 4031 | 8 | 8 | 21631 | 4 | 2 | 16217 | 4545 | 11170 | 502 | 15401 | 12261 | 12261 | 0 | 0 | 589 | 514 |
| 18 | 3.01 ms | aggregate_under_stage_targets | 1.03 ms | 1.18 ms | 800.00 us | -10.00 us | 71.00 us | 170.00 us | 200.00 us | 3879 | 9 | 9 | 25843 | 2 | 0 | 18475 | 4370 | 13650 | 455 | 17651 | 14647 | 14647 | 0 | 0 | 542 | 491 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 982.00 us | 1.67 ms | 1.17 ms | -820.00 us | 118.00 us | -317.00 us | -171.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.88 ms | on_target | 981.00 us | 1.50 ms | 408.00 us | 115.00 us | 119.00 us | -145.00 us | 592.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.20 ms | ccl_bound | 975.00 us | 1.48 ms | 748.00 us | -203.00 us | 125.00 us | -129.00 us | 252.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.11 ms | ccl_bound | 1.02 ms | 1.47 ms | 622.00 us | -108.00 us | 80.00 us | -115.00 us | 378.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 35 | 3.14 ms | ccl_bound | 1.05 ms | 1.46 ms | 628.00 us | -143.00 us | 49.00 us | -113.00 us | 372.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 29 | 2.88 ms | on_target | 973.00 us | 1.43 ms | 484.00 us | 116.00 us | 127.00 us | -76.00 us | 516.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.92 ms | on_target | 985.00 us | 1.42 ms | 515.00 us | 75.00 us | 115.00 us | -73.00 us | 485.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 27 | 3.41 ms | mixed | 972.00 us | 1.42 ms | 1.02 ms | -407.00 us | 128.00 us | -66.00 us | -19.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.16 ms | ccl_bound | 1.00 ms | 1.41 ms | 753.00 us | -162.00 us | 99.00 us | -57.00 us | 247.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 30 | 3.06 ms | ccl_bound | 973.00 us | 1.40 ms | 690.00 us | -64.00 us | 127.00 us | -50.00 us | 310.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 32 | 2.71 ms | on_target | 1.01 ms | 1.39 ms | 319.00 us | 289.00 us | 93.00 us | -35.00 us | 681.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 40 | 2.93 ms | on_target | 983.00 us | 1.38 ms | 567.00 us | 66.00 us | 117.00 us | -33.00 us | 433.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 34 | 3.22 ms | ccl_bound | 1.04 ms | 1.38 ms | 795.00 us | -217.00 us | 55.00 us | -26.00 us | 205.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 54 | 3.03 ms | ccl_bound | 1.05 ms | 1.37 ms | 614.00 us | -30.00 us | 51.00 us | -17.00 us | 386.00 us | 5330 | 7 | 7 | 17320 | 0 | 0 | 19816 | 5862 | 13480 | 474 | 19009 | 14525 | 14525 | 0 | 0 | 571 | 532 |
| 33 | 2.90 ms | on_target | 995.00 us | 1.36 ms | 545.00 us | 103.00 us | 105.00 us | -7.00 us | 455.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 118 | 2.69 ms | on_target | 994.00 us | 1.35 ms | 341.00 us | 309.00 us | 106.00 us | -5.00 us | 659.00 us | 5604 | 4 | 4 | 10818 | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 124 | 4.38 ms | roi_bound | 973.00 us | 1.34 ms | 2.06 ms | -1.38 ms | 127.00 us | 6.00 us | -1.06 ms | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 123 | 2.88 ms | on_target | 977.00 us | 1.34 ms | 566.00 us | 118.00 us | 123.00 us | 12.00 us | 434.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 984.00 us | 1.34 ms | 924.00 us | -245.00 us | 116.00 us | 14.00 us | 76.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 53 | 2.94 ms | on_target | 1.00 ms | 1.33 ms | 609.00 us | 55.00 us | 100.00 us | 15.00 us | 391.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 4.38 ms | roi_bound | 973.00 us | 1.34 ms | 2.06 ms | -1.38 ms | 127.00 us | 6.00 us | -1.06 ms | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 3 | 3.69 ms | roi_bound | 1.00 ms | 1.08 ms | 1.60 ms | -685.00 us | 100.00 us | 266.00 us | -601.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.34 ms | roi_bound | 988.00 us | 1.14 ms | 1.21 ms | -339.00 us | 112.00 us | 208.00 us | -208.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.23 ms | roi_bound | 1.00 ms | 1.03 ms | 1.19 ms | -225.00 us | 95.00 us | 321.00 us | -190.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.82 ms | mixed | 982.00 us | 1.67 ms | 1.17 ms | -820.00 us | 118.00 us | -317.00 us | -171.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 3.34 ms | roi_bound | 981.00 us | 1.23 ms | 1.13 ms | -338.00 us | 119.00 us | 121.00 us | -127.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 3.40 ms | roi_bound | 991.00 us | 1.28 ms | 1.12 ms | -400.00 us | 109.00 us | 65.00 us | -123.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 117 | 3.32 ms | roi_bound | 998.00 us | 1.21 ms | 1.11 ms | -320.00 us | 102.00 us | 142.00 us | -113.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 13 | 3.13 ms | roi_bound | 972.00 us | 1.04 ms | 1.11 ms | -126.00 us | 128.00 us | 306.00 us | -109.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 158 | 3.22 ms | roi_bound | 998.00 us | 1.14 ms | 1.09 ms | -223.00 us | 102.00 us | 214.00 us | -88.00 us | 4705 | 11 | 11 | 24990 | 5 | 0 | 17008 | 5305 | 11136 | 567 | 16191 | 12385 | 12385 | 0 | 0 | 682 | 600 |
| 116 | 3.31 ms | roi_bound | 1.01 ms | 1.24 ms | 1.06 ms | -308.00 us | 93.00 us | 115.00 us | -65.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 49 | 3.31 ms | roi_bound | 979.00 us | 1.29 ms | 1.04 ms | -312.00 us | 121.00 us | 61.00 us | -43.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 3.18 ms | roi_bound | 989.00 us | 1.16 ms | 1.03 ms | -182.00 us | 111.00 us | 191.00 us | -33.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.41 ms | mixed | 972.00 us | 1.42 ms | 1.02 ms | -407.00 us | 128.00 us | -66.00 us | -19.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 2.96 ms | on_target | 992.00 us | 1.00 ms | 965.00 us | 38.00 us | 108.00 us | 346.00 us | 35.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 3.14 ms | aggregate_under_stage_targets | 972.00 us | 1.21 ms | 954.00 us | -140.00 us | 128.00 us | 137.00 us | 46.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 993.00 us | 1.12 ms | 930.00 us | -39.00 us | 107.00 us | 234.00 us | 70.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 163 | 3.01 ms | aggregate_under_stage_targets | 993.00 us | 1.09 ms | 926.00 us | -12.00 us | 107.00 us | 258.00 us | 74.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 984.00 us | 1.34 ms | 924.00 us | -245.00 us | 116.00 us | 14.00 us | 76.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 77 | 2.92 ms | on_target | 1.00 ms | 999.00 us | 914.00 us | 84.00 us | 98.00 us | 351.00 us | 86.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.40 ms | roi_bound | 991.00 us | 1.28 ms | 1.12 ms | -400.00 us | 109.00 us | 65.00 us | -123.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.69 ms | roi_bound | 1.00 ms | 1.08 ms | 1.60 ms | -685.00 us | 100.00 us | 266.00 us | -601.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.32 ms | roi_bound | 998.00 us | 1.21 ms | 1.11 ms | -320.00 us | 102.00 us | 142.00 us | -113.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 4.38 ms | roi_bound | 973.00 us | 1.34 ms | 2.06 ms | -1.38 ms | 127.00 us | 6.00 us | -1.06 ms | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.96 ms | on_target | 988.00 us | 1.07 ms | 908.00 us | 36.00 us | 112.00 us | 284.00 us | 92.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 3.02 ms | aggregate_under_stage_targets | 990.00 us | 1.15 ms | 869.00 us | -15.00 us | 110.00 us | 196.00 us | 131.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.31 ms | roi_bound | 1.01 ms | 1.24 ms | 1.06 ms | -308.00 us | 93.00 us | 115.00 us | -65.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.34 ms | roi_bound | 988.00 us | 1.14 ms | 1.21 ms | -339.00 us | 112.00 us | 208.00 us | -208.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.81 ms | on_target | 996.00 us | 1.02 ms | 793.00 us | 190.00 us | 104.00 us | 330.00 us | 207.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.23 ms | roi_bound | 1.00 ms | 1.03 ms | 1.19 ms | -225.00 us | 95.00 us | 321.00 us | -190.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.18 ms | roi_bound | 989.00 us | 1.16 ms | 1.03 ms | -182.00 us | 111.00 us | 191.00 us | -33.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.13 ms | roi_bound | 972.00 us | 1.04 ms | 1.11 ms | -126.00 us | 128.00 us | 306.00 us | -109.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 993.00 us | 1.12 ms | 930.00 us | -39.00 us | 107.00 us | 234.00 us | 70.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.34 ms | roi_bound | 981.00 us | 1.23 ms | 1.13 ms | -338.00 us | 119.00 us | 121.00 us | -127.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.31 ms | roi_bound | 979.00 us | 1.29 ms | 1.04 ms | -312.00 us | 121.00 us | 61.00 us | -43.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.82 ms | mixed | 982.00 us | 1.67 ms | 1.17 ms | -820.00 us | 118.00 us | -317.00 us | -171.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.88 ms | on_target | 980.00 us | 1.03 ms | 860.00 us | 125.00 us | 120.00 us | 316.00 us | 140.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.96 ms | on_target | 992.00 us | 1.00 ms | 965.00 us | 38.00 us | 108.00 us | 346.00 us | 35.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.81 ms | on_target | 1.01 ms | 1.04 ms | 756.00 us | 193.00 us | 90.00 us | 310.00 us | 244.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 984.00 us | 1.34 ms | 924.00 us | -245.00 us | 116.00 us | 14.00 us | 76.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 982.00 us | 1.67 ms | 1.17 ms | -820.00 us | 118.00 us | -317.00 us | -171.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.88 ms | on_target | 981.00 us | 1.50 ms | 408.00 us | 115.00 us | 119.00 us | -145.00 us | 592.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.20 ms | ccl_bound | 975.00 us | 1.48 ms | 748.00 us | -203.00 us | 125.00 us | -129.00 us | 252.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.88 ms | on_target | 973.00 us | 1.43 ms | 484.00 us | 116.00 us | 127.00 us | -76.00 us | 516.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.11 ms | ccl_bound | 1.02 ms | 1.47 ms | 622.00 us | -108.00 us | 80.00 us | -115.00 us | 378.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.92 ms | on_target | 985.00 us | 1.42 ms | 515.00 us | 75.00 us | 115.00 us | -73.00 us | 485.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 984.00 us | 1.34 ms | 924.00 us | -245.00 us | 116.00 us | 14.00 us | 76.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.06 ms | ccl_bound | 973.00 us | 1.40 ms | 690.00 us | -64.00 us | 127.00 us | -50.00 us | 310.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.93 ms | on_target | 983.00 us | 1.38 ms | 567.00 us | 66.00 us | 117.00 us | -33.00 us | 433.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 4.38 ms | roi_bound | 973.00 us | 1.34 ms | 2.06 ms | -1.38 ms | 127.00 us | 6.00 us | -1.06 ms | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.10 ms | aggregate_under_stage_targets | 976.00 us | 1.30 ms | 817.00 us | -95.00 us | 124.00 us | 50.00 us | 183.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.71 ms | on_target | 1.01 ms | 1.39 ms | 319.00 us | 289.00 us | 93.00 us | -35.00 us | 681.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.88 ms | on_target | 977.00 us | 1.34 ms | 566.00 us | 118.00 us | 123.00 us | 12.00 us | 434.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.87 ms | on_target | 971.00 us | 1.28 ms | 609.00 us | 135.00 us | 129.00 us | 66.00 us | 391.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.41 ms | mixed | 972.00 us | 1.42 ms | 1.02 ms | -407.00 us | 128.00 us | -66.00 us | -19.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.16 ms | ccl_bound | 1.00 ms | 1.41 ms | 753.00 us | -162.00 us | 99.00 us | -57.00 us | 247.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.08 ms | aggregate_under_stage_targets | 1.01 ms | 1.26 ms | 813.00 us | -85.00 us | 90.00 us | 89.00 us | 187.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.88 ms | on_target | 979.00 us | 1.31 ms | 590.00 us | 117.00 us | 121.00 us | 36.00 us | 410.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.14 ms | ccl_bound | 1.05 ms | 1.46 ms | 628.00 us | -143.00 us | 49.00 us | -113.00 us | 372.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.90 ms | on_target | 995.00 us | 1.36 ms | 545.00 us | 103.00 us | 105.00 us | -7.00 us | 455.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.82 ms | mixed | 982.00 us | 1.67 ms | 1.17 ms | -820.00 us | 118.00 us | -317.00 us | -171.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.88 ms | on_target | 981.00 us | 1.50 ms | 408.00 us | 115.00 us | 119.00 us | -145.00 us | 592.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.20 ms | ccl_bound | 975.00 us | 1.48 ms | 748.00 us | -203.00 us | 125.00 us | -129.00 us | 252.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.11 ms | ccl_bound | 1.02 ms | 1.47 ms | 622.00 us | -108.00 us | 80.00 us | -115.00 us | 378.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.88 ms | on_target | 973.00 us | 1.43 ms | 484.00 us | 116.00 us | 127.00 us | -76.00 us | 516.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.92 ms | on_target | 985.00 us | 1.42 ms | 515.00 us | 75.00 us | 115.00 us | -73.00 us | 485.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.06 ms | ccl_bound | 973.00 us | 1.40 ms | 690.00 us | -64.00 us | 127.00 us | -50.00 us | 310.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.41 ms | mixed | 972.00 us | 1.42 ms | 1.02 ms | -407.00 us | 128.00 us | -66.00 us | -19.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.14 ms | ccl_bound | 1.05 ms | 1.46 ms | 628.00 us | -143.00 us | 49.00 us | -113.00 us | 372.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.71 ms | on_target | 1.01 ms | 1.39 ms | 319.00 us | 289.00 us | 93.00 us | -35.00 us | 681.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.16 ms | ccl_bound | 1.00 ms | 1.41 ms | 753.00 us | -162.00 us | 99.00 us | -57.00 us | 247.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.22 ms | ccl_bound | 1.04 ms | 1.38 ms | 795.00 us | -217.00 us | 55.00 us | -26.00 us | 205.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.90 ms | on_target | 995.00 us | 1.36 ms | 545.00 us | 103.00 us | 105.00 us | -7.00 us | 455.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.93 ms | on_target | 983.00 us | 1.38 ms | 567.00 us | 66.00 us | 117.00 us | -33.00 us | 433.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 4.38 ms | roi_bound | 973.00 us | 1.34 ms | 2.06 ms | -1.38 ms | 127.00 us | 6.00 us | -1.06 ms | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 984.00 us | 1.34 ms | 924.00 us | -245.00 us | 116.00 us | 14.00 us | 76.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.88 ms | on_target | 977.00 us | 1.34 ms | 566.00 us | 118.00 us | 123.00 us | 12.00 us | 434.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.79 ms | on_target | 998.00 us | 1.30 ms | 492.00 us | 209.00 us | 102.00 us | 49.00 us | 508.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.88 ms | on_target | 979.00 us | 1.31 ms | 590.00 us | 117.00 us | 121.00 us | 36.00 us | 410.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.90 ms | on_target | 1.01 ms | 1.29 ms | 594.00 us | 100.00 us | 86.00 us | 59.00 us | 406.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

