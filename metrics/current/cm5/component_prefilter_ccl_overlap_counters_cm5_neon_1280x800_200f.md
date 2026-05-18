# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw`
- size: 1280x800
- frames: 200
- prefilter: roi_ccl=run_length, mask_mode=box_local_high_pass, roi_contour_algorithm=suzuki_external, roi_report_mode=fast_no_report, min_width=20, min_height=20, min_area=300, max_area=4294967295, min_extent_percent=15, max_extent_percent=90, min_aspect_x100=0, max_aspect_x100=300, roi_pad=2, roi_pad_max=2, roi_pad_divisor=8, merge_gap=0, max_rois=18446744073709551615, mask_row_bands=1, ccl_bands=4

| Diagnostic Feature | Active |
| --- | ---: |
| ccl-substage-timing | false |
| threshold-substage-timing | false |

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| estimated_total | 2.73 ms | 2.70 ms | 3.23 ms | 3.81 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 977.48 us | 962.54 us | 1.03 ms | 1.42 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.20 ms | 1.18 ms | 1.47 ms | 1.75 ms |
| run_length_ccl_scan | 1.17 ms | 1.15 ms | 1.43 ms | 1.70 ms |
| run_length_ccl_finalize | 26.71 us | 26.17 us | 35.96 us | 46.15 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.71 us | 26.17 us | 35.96 us | 46.15 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 548.24 us | 533.91 us | 925.22 us | 1.45 ms |
| roi_decode | 10.68 us | 9.98 us | 19.17 us | 40.30 us |
| roi_prefilter_candidate_decode_total | 559.36 us | 542.76 us | 938.76 us | 1.46 ms |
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
| run_length_root_finds | 10768 | 13837.82 | 18404 |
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
| > 2.50 ms | 157 |
| > 3.00 ms | 29 |
| > 3.50 ms | 2 |
| > 4.00 ms | 0 |
| real max | 3.81 ms |
| diagnostic max without single slowest frame | 3.60 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 3 |
| ccl_bound | 12 |
| roi_bound | 5 |
| mixed | 1 |
| aggregate_under_stage_targets | 8 |
| total | 29 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.81 ms | mixed | 993.00 us | 1.75 ms | 1.07 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 3 | 3.60 ms | roi_bound | 999.00 us | 1.15 ms | 1.45 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 27 | 3.36 ms | ccl_bound | 947.00 us | 1.49 ms | 925.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 121 | 3.33 ms | ccl_bound | 1.01 ms | 1.35 ms | 957.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 20 | 3.30 ms | roi_bound | 978.00 us | 1.30 ms | 1.02 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 161 | 3.29 ms | roi_bound | 979.00 us | 1.22 ms | 1.08 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 49 | 3.28 ms | ccl_bound | 960.00 us | 1.35 ms | 961.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 117 | 3.27 ms | aggregate_under_stage_targets | 1.05 ms | 1.27 ms | 946.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 18 | 3.27 ms | mask_bound | 1.24 ms | 1.30 ms | 731.00 us | 3879 | 9 | 9 | 25843 | 2 | 0 | 18475 |
| 0 | 3.23 ms | mask_bound | 1.24 ms | 1.26 ms | 733.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 199 | 3.21 ms | roi_bound | 986.00 us | 1.11 ms | 1.11 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 169 | 3.19 ms | ccl_bound | 960.00 us | 1.41 ms | 814.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 28 | 3.18 ms | ccl_bound | 948.00 us | 1.55 ms | 681.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 124 | 3.15 ms | ccl_bound | 956.00 us | 1.42 ms | 777.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 36 | 3.15 ms | ccl_bound | 979.00 us | 1.47 ms | 701.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 160 | 3.13 ms | aggregate_under_stage_targets | 973.00 us | 1.25 ms | 912.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 56 | 3.10 ms | aggregate_under_stage_targets | 1.08 ms | 1.34 ms | 677.00 us | 5157 | 10 | 10 | 20519 | 1 | 0 | 19243 |
| 34 | 3.10 ms | ccl_bound | 961.00 us | 1.42 ms | 714.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 37 | 3.10 ms | ccl_bound | 1.01 ms | 1.53 ms | 559.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 13 | 3.09 ms | roi_bound | 964.00 us | 1.10 ms | 1.02 ms | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 98 | 2.77 ms | on_target | 1.42 ms | 996.00 us | 348.00 us | 3295 | 6 | 6 | 14131 | 2 | 2 | 13814 |
| 139 | 3.02 ms | mask_bound | 1.41 ms | 1.30 ms | 311.00 us | 5458 | 5 | 5 | 13406 | 3 | 1 | 18738 |
| 0 | 3.23 ms | mask_bound | 1.24 ms | 1.26 ms | 733.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 18 | 3.27 ms | mask_bound | 1.24 ms | 1.30 ms | 731.00 us | 3879 | 9 | 9 | 25843 | 2 | 0 | 18475 |
| 56 | 3.10 ms | aggregate_under_stage_targets | 1.08 ms | 1.34 ms | 677.00 us | 5157 | 10 | 10 | 20519 | 1 | 0 | 19243 |
| 10 | 2.97 ms | on_target | 1.06 ms | 1.17 ms | 728.00 us | 3236 | 9 | 9 | 24033 | 2 | 0 | 17833 |
| 117 | 3.27 ms | aggregate_under_stage_targets | 1.05 ms | 1.27 ms | 946.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 97 | 2.68 ms | on_target | 1.05 ms | 1.03 ms | 607.00 us | 3542 | 9 | 9 | 21375 | 2 | 1 | 14285 |
| 96 | 2.47 ms | on_target | 1.04 ms | 1.08 ms | 349.00 us | 3979 | 6 | 6 | 13733 | 2 | 2 | 15176 |
| 177 | 2.68 ms | on_target | 1.02 ms | 1.14 ms | 516.00 us | 3692 | 8 | 8 | 20333 | 4 | 1 | 16612 |
| 141 | 2.45 ms | on_target | 1.02 ms | 1.21 ms | 221.00 us | 4923 | 3 | 3 | 10019 | 2 | 2 | 17183 |
| 75 | 2.49 ms | on_target | 1.01 ms | 1.06 ms | 417.00 us | 3722 | 6 | 6 | 13668 | 1 | 1 | 15065 |
| 121 | 3.33 ms | ccl_bound | 1.01 ms | 1.35 ms | 957.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 137 | 2.56 ms | on_target | 1.01 ms | 1.11 ms | 433.00 us | 3830 | 6 | 6 | 18881 | 2 | 2 | 15809 |
| 76 | 2.63 ms | on_target | 1.01 ms | 1.13 ms | 493.00 us | 3682 | 8 | 8 | 17426 | 2 | 2 | 14557 |
| 37 | 3.10 ms | ccl_bound | 1.01 ms | 1.53 ms | 559.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 198 | 2.78 ms | on_target | 1.01 ms | 1.13 ms | 643.00 us | 3541 | 7 | 7 | 24811 | 2 | 2 | 16095 |
| 119 | 2.87 ms | on_target | 1.01 ms | 1.34 ms | 517.00 us | 5449 | 7 | 7 | 18711 | 2 | 0 | 19623 |
| 54 | 2.94 ms | on_target | 1.00 ms | 1.37 ms | 561.00 us | 5330 | 7 | 7 | 17320 | 0 | 0 | 19816 |
| 118 | 2.77 ms | on_target | 1.00 ms | 1.45 ms | 314.00 us | 5604 | 4 | 4 | 10818 | 1 | 1 | 20165 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.81 ms | mixed | 993.00 us | 1.75 ms | 1.07 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 2.91 ms | on_target | 978.00 us | 1.56 ms | 365.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 3.18 ms | ccl_bound | 948.00 us | 1.55 ms | 681.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 3.10 ms | ccl_bound | 1.01 ms | 1.53 ms | 559.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 2.89 ms | on_target | 954.00 us | 1.51 ms | 426.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 2.92 ms | on_target | 956.00 us | 1.50 ms | 461.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 27 | 3.36 ms | ccl_bound | 947.00 us | 1.49 ms | 925.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 35 | 3.02 ms | ccl_bound | 987.00 us | 1.48 ms | 555.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 30 | 3.07 ms | ccl_bound | 961.00 us | 1.47 ms | 636.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 32 | 2.72 ms | on_target | 957.00 us | 1.47 ms | 290.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 36 | 3.15 ms | ccl_bound | 979.00 us | 1.47 ms | 701.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 40 | 2.94 ms | on_target | 978.00 us | 1.45 ms | 510.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 118 | 2.77 ms | on_target | 1.00 ms | 1.45 ms | 314.00 us | 5604 | 4 | 4 | 10818 | 1 | 1 | 20165 |
| 25 | 2.94 ms | on_target | 971.00 us | 1.44 ms | 530.00 us | 4115 | 7 | 7 | 16315 | 2 | 0 | 18833 |
| 33 | 2.88 ms | on_target | 980.00 us | 1.43 ms | 471.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 34 | 3.10 ms | ccl_bound | 961.00 us | 1.42 ms | 714.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 124 | 3.15 ms | ccl_bound | 956.00 us | 1.42 ms | 777.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 169 | 3.19 ms | ccl_bound | 960.00 us | 1.41 ms | 814.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 2.87 ms | on_target | 969.00 us | 1.40 ms | 496.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 120 | 2.91 ms | on_target | 995.00 us | 1.39 ms | 530.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.60 ms | roi_bound | 999.00 us | 1.15 ms | 1.45 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 199 | 3.21 ms | roi_bound | 986.00 us | 1.11 ms | 1.11 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 161 | 3.29 ms | roi_bound | 979.00 us | 1.22 ms | 1.08 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 38 | 3.81 ms | mixed | 993.00 us | 1.75 ms | 1.07 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 13 | 3.09 ms | roi_bound | 964.00 us | 1.10 ms | 1.02 ms | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 20 | 3.30 ms | roi_bound | 978.00 us | 1.30 ms | 1.02 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 3.28 ms | ccl_bound | 960.00 us | 1.35 ms | 961.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 121 | 3.33 ms | ccl_bound | 1.01 ms | 1.35 ms | 957.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 117 | 3.27 ms | aggregate_under_stage_targets | 1.05 ms | 1.27 ms | 946.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 27 | 3.36 ms | ccl_bound | 947.00 us | 1.49 ms | 925.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 160 | 3.13 ms | aggregate_under_stage_targets | 973.00 us | 1.25 ms | 912.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 150 | 2.88 ms | on_target | 968.00 us | 1.05 ms | 860.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 153 | 3.07 ms | aggregate_under_stage_targets | 956.00 us | 1.27 ms | 839.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 163 | 2.95 ms | on_target | 963.00 us | 1.15 ms | 839.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 |
| 77 | 2.87 ms | on_target | 977.00 us | 1.06 ms | 831.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 |
| 116 | 3.06 ms | aggregate_under_stage_targets | 959.00 us | 1.29 ms | 818.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 157 | 2.95 ms | on_target | 951.00 us | 1.18 ms | 818.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 169 | 3.19 ms | ccl_bound | 960.00 us | 1.41 ms | 814.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 70 | 2.97 ms | on_target | 990.00 us | 1.18 ms | 800.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 |
| 9 | 2.88 ms | on_target | 958.00 us | 1.13 ms | 796.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.33 ms | ccl_bound | 1.01 ms | 1.35 ms | 957.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 3 | 3.60 ms | roi_bound | 999.00 us | 1.15 ms | 1.45 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 117 | 3.27 ms | aggregate_under_stage_targets | 1.05 ms | 1.27 ms | 946.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 3.15 ms | ccl_bound | 956.00 us | 1.42 ms | 777.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 130 | 2.85 ms | on_target | 958.00 us | 1.12 ms | 766.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 126 | 2.85 ms | on_target | 960.00 us | 1.20 ms | 690.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 |
| 116 | 3.06 ms | aggregate_under_stage_targets | 959.00 us | 1.29 ms | 818.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 161 | 3.29 ms | roi_bound | 979.00 us | 1.22 ms | 1.08 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 131 | 2.67 ms | on_target | 958.00 us | 1.07 ms | 647.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 |
| 199 | 3.21 ms | roi_bound | 986.00 us | 1.11 ms | 1.11 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 160 | 3.13 ms | aggregate_under_stage_targets | 973.00 us | 1.25 ms | 912.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 13 | 3.09 ms | roi_bound | 964.00 us | 1.10 ms | 1.02 ms | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 157 | 2.95 ms | on_target | 951.00 us | 1.18 ms | 818.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 20 | 3.30 ms | roi_bound | 978.00 us | 1.30 ms | 1.02 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 3.28 ms | ccl_bound | 960.00 us | 1.35 ms | 961.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 38 | 3.81 ms | mixed | 993.00 us | 1.75 ms | 1.07 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 7 | 2.83 ms | on_target | 957.00 us | 1.10 ms | 772.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 |
| 150 | 2.88 ms | on_target | 968.00 us | 1.05 ms | 860.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 176 | 2.66 ms | on_target | 948.00 us | 1.08 ms | 624.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 |
| 169 | 3.19 ms | ccl_bound | 960.00 us | 1.41 ms | 814.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.81 ms | mixed | 993.00 us | 1.75 ms | 1.07 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 2.91 ms | on_target | 978.00 us | 1.56 ms | 365.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 3.18 ms | ccl_bound | 948.00 us | 1.55 ms | 681.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 29 | 2.89 ms | on_target | 954.00 us | 1.51 ms | 426.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 37 | 3.10 ms | ccl_bound | 1.01 ms | 1.53 ms | 559.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 31 | 2.92 ms | on_target | 956.00 us | 1.50 ms | 461.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 169 | 3.19 ms | ccl_bound | 960.00 us | 1.41 ms | 814.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 30 | 3.07 ms | ccl_bound | 961.00 us | 1.47 ms | 636.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 40 | 2.94 ms | on_target | 978.00 us | 1.45 ms | 510.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 3.15 ms | ccl_bound | 956.00 us | 1.42 ms | 777.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 168 | 3.05 ms | ccl_bound | 955.00 us | 1.38 ms | 717.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 32 | 2.72 ms | on_target | 957.00 us | 1.47 ms | 290.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 123 | 2.87 ms | on_target | 969.00 us | 1.40 ms | 496.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 170 | 2.84 ms | on_target | 952.00 us | 1.34 ms | 543.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 27 | 3.36 ms | ccl_bound | 947.00 us | 1.49 ms | 925.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 36 | 3.15 ms | ccl_bound | 979.00 us | 1.47 ms | 701.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 171 | 2.99 ms | on_target | 955.00 us | 1.32 ms | 714.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 120 | 2.91 ms | on_target | 995.00 us | 1.39 ms | 530.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 35 | 3.02 ms | ccl_bound | 987.00 us | 1.48 ms | 555.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 33 | 2.88 ms | on_target | 980.00 us | 1.43 ms | 471.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.81 ms | mixed | 993.00 us | 1.75 ms | 1.07 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 2.91 ms | on_target | 978.00 us | 1.56 ms | 365.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 3.18 ms | ccl_bound | 948.00 us | 1.55 ms | 681.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 3.10 ms | ccl_bound | 1.01 ms | 1.53 ms | 559.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 2.89 ms | on_target | 954.00 us | 1.51 ms | 426.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 2.92 ms | on_target | 956.00 us | 1.50 ms | 461.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 3.07 ms | ccl_bound | 961.00 us | 1.47 ms | 636.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 3.36 ms | ccl_bound | 947.00 us | 1.49 ms | 925.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 35 | 3.02 ms | ccl_bound | 987.00 us | 1.48 ms | 555.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 32 | 2.72 ms | on_target | 957.00 us | 1.47 ms | 290.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 36 | 3.15 ms | ccl_bound | 979.00 us | 1.47 ms | 701.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 34 | 3.10 ms | ccl_bound | 961.00 us | 1.42 ms | 714.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 33 | 2.88 ms | on_target | 980.00 us | 1.43 ms | 471.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 40 | 2.94 ms | on_target | 978.00 us | 1.45 ms | 510.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 3.15 ms | ccl_bound | 956.00 us | 1.42 ms | 777.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 169 | 3.19 ms | ccl_bound | 960.00 us | 1.41 ms | 814.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 2.87 ms | on_target | 969.00 us | 1.40 ms | 496.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 50 | 2.77 ms | on_target | 958.00 us | 1.37 ms | 440.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 120 | 2.91 ms | on_target | 995.00 us | 1.39 ms | 530.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 111 | 2.85 ms | on_target | 967.00 us | 1.36 ms | 526.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
