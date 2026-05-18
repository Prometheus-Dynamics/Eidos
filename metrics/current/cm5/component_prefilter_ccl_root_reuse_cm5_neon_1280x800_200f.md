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
| estimated_total | 2.71 ms | 2.69 ms | 3.22 ms | 3.74 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 987.22 us | 967.76 us | 1.06 ms | 1.48 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.18 ms | 1.17 ms | 1.44 ms | 1.72 ms |
| run_length_ccl_scan | 1.16 ms | 1.14 ms | 1.40 ms | 1.68 ms |
| run_length_ccl_finalize | 27.25 us | 26.87 us | 36.33 us | 43.95 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 27.25 us | 26.87 us | 36.33 us | 43.95 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 542.21 us | 527.78 us | 926.68 us | 1.43 ms |
| roi_decode | 10.53 us | 9.81 us | 19.80 us | 32.22 us |
| roi_prefilter_candidate_decode_total | 553.23 us | 540.00 us | 944.98 us | 1.44 ms |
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
| > 2.50 ms | 155 |
| > 3.00 ms | 28 |
| > 3.50 ms | 3 |
| > 4.00 ms | 0 |
| real max | 3.74 ms |
| diagnostic max without single slowest frame | 3.68 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 5 |
| ccl_bound | 8 |
| roi_bound | 4 |
| mixed | 2 |
| aggregate_under_stage_targets | 9 |
| total | 28 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 5 |
| ccl | 8 |
| roi | 4 |
| mask+ccl | 1 |
| mask+roi | 0 |
| ccl+roi | 1 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 9 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.74 ms | mixed | 966.00 us | 1.72 ms | 1.05 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 28 | 3.68 ms | mixed | 1.43 ms | 1.57 ms | 681.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 3 | 3.54 ms | roi_bound | 981.00 us | 1.13 ms | 1.43 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 27 | 3.46 ms | ccl_bound | 1.03 ms | 1.47 ms | 955.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 49 | 3.25 ms | aggregate_under_stage_targets | 971.00 us | 1.34 ms | 939.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 121 | 3.24 ms | aggregate_under_stage_targets | 965.00 us | 1.34 ms | 935.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 20 | 3.23 ms | roi_bound | 966.00 us | 1.27 ms | 1.00 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 161 | 3.22 ms | roi_bound | 971.00 us | 1.18 ms | 1.07 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 169 | 3.22 ms | ccl_bound | 1.01 ms | 1.39 ms | 818.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 46 | 3.22 ms | mask_bound | 1.32 ms | 1.34 ms | 559.00 us | 4640 | 7 | 7 | 16349 | 2 | 0 | 19906 |
| 0 | 3.17 ms | mask_bound | 1.23 ms | 1.24 ms | 699.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 117 | 3.14 ms | aggregate_under_stage_targets | 971.00 us | 1.25 ms | 916.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 129 | 3.12 ms | mask_bound | 1.41 ms | 1.14 ms | 571.00 us | 3975 | 8 | 8 | 19659 | 3 | 2 | 16175 |
| 124 | 3.12 ms | ccl_bound | 961.00 us | 1.39 ms | 767.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 45 | 3.08 ms | aggregate_under_stage_targets | 988.00 us | 1.30 ms | 792.00 us | 4728 | 11 | 11 | 24303 | 3 | 1 | 19890 |
| 34 | 3.08 ms | ccl_bound | 967.00 us | 1.41 ms | 703.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 199 | 3.08 ms | roi_bound | 969.00 us | 1.06 ms | 1.04 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 30 | 3.08 ms | ccl_bound | 982.00 us | 1.46 ms | 639.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 168 | 3.07 ms | ccl_bound | 988.00 us | 1.36 ms | 718.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 36 | 3.06 ms | ccl_bound | 958.00 us | 1.44 ms | 657.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 88 | 3.01 ms | mask_bound | 1.48 ms | 1.00 ms | 525.00 us | 3313 | 7 | 7 | 18019 | 2 | 1 | 14476 |
| 28 | 3.68 ms | mixed | 1.43 ms | 1.57 ms | 681.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 129 | 3.12 ms | mask_bound | 1.41 ms | 1.14 ms | 571.00 us | 3975 | 8 | 8 | 19659 | 3 | 2 | 16175 |
| 46 | 3.22 ms | mask_bound | 1.32 ms | 1.34 ms | 559.00 us | 4640 | 7 | 7 | 16349 | 2 | 0 | 19906 |
| 66 | 2.91 ms | on_target | 1.27 ms | 1.29 ms | 344.00 us | 5093 | 6 | 6 | 11299 | 2 | 0 | 18283 |
| 0 | 3.17 ms | mask_bound | 1.23 ms | 1.24 ms | 699.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 26 | 2.88 ms | on_target | 1.16 ms | 1.31 ms | 407.00 us | 4563 | 5 | 5 | 11035 | 1 | 0 | 19289 |
| 170 | 3.03 ms | mask_bound | 1.16 ms | 1.34 ms | 535.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 108 | 2.72 ms | on_target | 1.08 ms | 1.14 ms | 495.00 us | 3930 | 7 | 7 | 18933 | 3 | 2 | 16881 |
| 6 | 2.57 ms | on_target | 1.06 ms | 1.10 ms | 411.00 us | 2692 | 5 | 5 | 16160 | 1 | 0 | 16975 |
| 86 | 2.62 ms | on_target | 1.05 ms | 960.00 us | 609.00 us | 3141 | 10 | 10 | 21648 | 3 | 1 | 13689 |
| 149 | 2.62 ms | on_target | 1.04 ms | 1.04 ms | 540.00 us | 3189 | 7 | 7 | 22281 | 3 | 1 | 14648 |
| 27 | 3.46 ms | ccl_bound | 1.03 ms | 1.47 ms | 955.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 190 | 2.55 ms | on_target | 1.03 ms | 1.07 ms | 447.00 us | 3520 | 5 | 5 | 16176 | 2 | 2 | 15737 |
| 127 | 2.51 ms | on_target | 1.03 ms | 1.15 ms | 331.00 us | 4076 | 5 | 5 | 13080 | 2 | 1 | 16233 |
| 67 | 2.60 ms | on_target | 1.03 ms | 1.26 ms | 303.00 us | 5309 | 6 | 6 | 11115 | 3 | 1 | 18534 |
| 64 | 2.43 ms | on_target | 1.02 ms | 1.17 ms | 239.00 us | 4211 | 4 | 4 | 7817 | 1 | 1 | 16941 |
| 68 | 2.85 ms | on_target | 1.01 ms | 1.25 ms | 587.00 us | 5284 | 9 | 9 | 19327 | 2 | 1 | 18358 |
| 191 | 2.77 ms | on_target | 1.01 ms | 1.05 ms | 701.00 us | 3270 | 7 | 7 | 26530 | 2 | 2 | 15570 |
| 182 | 2.72 ms | on_target | 1.01 ms | 1.21 ms | 495.00 us | 4589 | 8 | 8 | 19496 | 3 | 2 | 18425 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.74 ms | mixed | 966.00 us | 1.72 ms | 1.05 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 28 | 3.68 ms | mixed | 1.43 ms | 1.57 ms | 681.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 39 | 2.87 ms | on_target | 958.00 us | 1.54 ms | 367.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 37 | 3.02 ms | ccl_bound | 957.00 us | 1.51 ms | 546.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 2.92 ms | on_target | 982.00 us | 1.50 ms | 433.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 2.92 ms | on_target | 973.00 us | 1.48 ms | 462.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 27 | 3.46 ms | ccl_bound | 1.03 ms | 1.47 ms | 955.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 30 | 3.08 ms | ccl_bound | 982.00 us | 1.46 ms | 639.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 32 | 2.69 ms | on_target | 966.00 us | 1.44 ms | 285.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 35 | 2.94 ms | on_target | 953.00 us | 1.44 ms | 541.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 36 | 3.06 ms | ccl_bound | 958.00 us | 1.44 ms | 657.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 40 | 2.89 ms | on_target | 961.00 us | 1.43 ms | 498.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 33 | 2.86 ms | on_target | 982.00 us | 1.41 ms | 466.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 34 | 3.08 ms | ccl_bound | 967.00 us | 1.41 ms | 703.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 169 | 3.22 ms | ccl_bound | 1.01 ms | 1.39 ms | 818.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 124 | 3.12 ms | ccl_bound | 961.00 us | 1.39 ms | 767.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 120 | 2.85 ms | on_target | 956.00 us | 1.38 ms | 517.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 123 | 2.83 ms | on_target | 962.00 us | 1.38 ms | 488.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 168 | 3.07 ms | ccl_bound | 988.00 us | 1.36 ms | 718.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 53 | 2.85 ms | on_target | 962.00 us | 1.36 ms | 527.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.54 ms | roi_bound | 981.00 us | 1.13 ms | 1.43 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 161 | 3.22 ms | roi_bound | 971.00 us | 1.18 ms | 1.07 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 38 | 3.74 ms | mixed | 966.00 us | 1.72 ms | 1.05 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 199 | 3.08 ms | roi_bound | 969.00 us | 1.06 ms | 1.04 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 20 | 3.23 ms | roi_bound | 966.00 us | 1.27 ms | 1.00 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 13 | 3.04 ms | aggregate_under_stage_targets | 952.00 us | 1.10 ms | 989.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 27 | 3.46 ms | ccl_bound | 1.03 ms | 1.47 ms | 955.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 49 | 3.25 ms | aggregate_under_stage_targets | 971.00 us | 1.34 ms | 939.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 121 | 3.24 ms | aggregate_under_stage_targets | 965.00 us | 1.34 ms | 935.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 150 | 3.00 ms | on_target | 999.00 us | 1.07 ms | 926.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 117 | 3.14 ms | aggregate_under_stage_targets | 971.00 us | 1.25 ms | 916.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 160 | 3.05 ms | aggregate_under_stage_targets | 955.00 us | 1.20 ms | 889.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 153 | 3.05 ms | aggregate_under_stage_targets | 968.00 us | 1.26 ms | 821.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 169 | 3.22 ms | ccl_bound | 1.01 ms | 1.39 ms | 818.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 163 | 2.91 ms | on_target | 954.00 us | 1.14 ms | 816.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 |
| 116 | 3.05 ms | aggregate_under_stage_targets | 968.00 us | 1.27 ms | 813.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 7 | 2.88 ms | on_target | 987.00 us | 1.08 ms | 806.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 |
| 77 | 2.80 ms | on_target | 966.00 us | 1.02 ms | 803.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 |
| 70 | 2.94 ms | on_target | 970.00 us | 1.17 ms | 802.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 |
| 9 | 2.89 ms | on_target | 976.00 us | 1.12 ms | 796.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.24 ms | aggregate_under_stage_targets | 965.00 us | 1.34 ms | 935.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 3 | 3.54 ms | roi_bound | 981.00 us | 1.13 ms | 1.43 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 117 | 3.14 ms | aggregate_under_stage_targets | 971.00 us | 1.25 ms | 916.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 3.12 ms | ccl_bound | 961.00 us | 1.39 ms | 767.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 130 | 2.87 ms | on_target | 987.00 us | 1.11 ms | 766.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 126 | 2.83 ms | on_target | 945.00 us | 1.19 ms | 687.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 |
| 116 | 3.05 ms | aggregate_under_stage_targets | 968.00 us | 1.27 ms | 813.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 161 | 3.22 ms | roi_bound | 971.00 us | 1.18 ms | 1.07 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 131 | 2.69 ms | on_target | 983.00 us | 1.06 ms | 646.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 |
| 199 | 3.08 ms | roi_bound | 969.00 us | 1.06 ms | 1.04 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 160 | 3.05 ms | aggregate_under_stage_targets | 955.00 us | 1.20 ms | 889.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 13 | 3.04 ms | aggregate_under_stage_targets | 952.00 us | 1.10 ms | 989.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 157 | 2.91 ms | on_target | 958.00 us | 1.16 ms | 794.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 20 | 3.23 ms | roi_bound | 966.00 us | 1.27 ms | 1.00 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 3.25 ms | aggregate_under_stage_targets | 971.00 us | 1.34 ms | 939.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 38 | 3.74 ms | mixed | 966.00 us | 1.72 ms | 1.05 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 7 | 2.88 ms | on_target | 987.00 us | 1.08 ms | 806.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 |
| 150 | 3.00 ms | on_target | 999.00 us | 1.07 ms | 926.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 176 | 2.64 ms | on_target | 958.00 us | 1.07 ms | 616.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 |
| 169 | 3.22 ms | ccl_bound | 1.01 ms | 1.39 ms | 818.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.74 ms | mixed | 966.00 us | 1.72 ms | 1.05 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 2.87 ms | on_target | 958.00 us | 1.54 ms | 367.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 3.68 ms | mixed | 1.43 ms | 1.57 ms | 681.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 29 | 2.92 ms | on_target | 982.00 us | 1.50 ms | 433.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 37 | 3.02 ms | ccl_bound | 957.00 us | 1.51 ms | 546.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 31 | 2.92 ms | on_target | 973.00 us | 1.48 ms | 462.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 169 | 3.22 ms | ccl_bound | 1.01 ms | 1.39 ms | 818.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 30 | 3.08 ms | ccl_bound | 982.00 us | 1.46 ms | 639.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 40 | 2.89 ms | on_target | 961.00 us | 1.43 ms | 498.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 3.12 ms | ccl_bound | 961.00 us | 1.39 ms | 767.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 168 | 3.07 ms | ccl_bound | 988.00 us | 1.36 ms | 718.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 32 | 2.69 ms | on_target | 966.00 us | 1.44 ms | 285.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 123 | 2.83 ms | on_target | 962.00 us | 1.38 ms | 488.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 170 | 3.03 ms | mask_bound | 1.16 ms | 1.34 ms | 535.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 27 | 3.46 ms | ccl_bound | 1.03 ms | 1.47 ms | 955.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 36 | 3.06 ms | ccl_bound | 958.00 us | 1.44 ms | 657.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 171 | 3.04 ms | aggregate_under_stage_targets | 999.00 us | 1.31 ms | 724.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 120 | 2.85 ms | on_target | 956.00 us | 1.38 ms | 517.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 35 | 2.94 ms | on_target | 953.00 us | 1.44 ms | 541.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 33 | 2.86 ms | on_target | 982.00 us | 1.41 ms | 466.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.74 ms | mixed | 966.00 us | 1.72 ms | 1.05 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 2.87 ms | on_target | 958.00 us | 1.54 ms | 367.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 3.68 ms | mixed | 1.43 ms | 1.57 ms | 681.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 3.02 ms | ccl_bound | 957.00 us | 1.51 ms | 546.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 2.92 ms | on_target | 982.00 us | 1.50 ms | 433.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 2.92 ms | on_target | 973.00 us | 1.48 ms | 462.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 3.08 ms | ccl_bound | 982.00 us | 1.46 ms | 639.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 3.46 ms | ccl_bound | 1.03 ms | 1.47 ms | 955.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 35 | 2.94 ms | on_target | 953.00 us | 1.44 ms | 541.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 32 | 2.69 ms | on_target | 966.00 us | 1.44 ms | 285.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 36 | 3.06 ms | ccl_bound | 958.00 us | 1.44 ms | 657.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 34 | 3.08 ms | ccl_bound | 967.00 us | 1.41 ms | 703.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 33 | 2.86 ms | on_target | 982.00 us | 1.41 ms | 466.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 40 | 2.89 ms | on_target | 961.00 us | 1.43 ms | 498.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 3.12 ms | ccl_bound | 961.00 us | 1.39 ms | 767.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 169 | 3.22 ms | ccl_bound | 1.01 ms | 1.39 ms | 818.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 2.83 ms | on_target | 962.00 us | 1.38 ms | 488.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 50 | 2.77 ms | on_target | 973.00 us | 1.35 ms | 436.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 120 | 2.85 ms | on_target | 956.00 us | 1.38 ms | 517.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 111 | 2.87 ms | on_target | 990.00 us | 1.35 ms | 527.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
