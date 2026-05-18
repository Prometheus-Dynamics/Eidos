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
| estimated_total | 2.70 ms | 2.66 ms | 3.19 ms | 7.37 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 969.40 us | 955.91 us | 1.04 ms | 1.35 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.18 ms | 1.15 ms | 1.43 ms | 5.76 ms |
| run_length_ccl_scan | 1.16 ms | 1.12 ms | 1.39 ms | 5.70 ms |
| run_length_ccl_finalize | 27.00 us | 26.30 us | 38.09 us | 53.69 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 27.00 us | 26.30 us | 38.09 us | 53.69 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 546.55 us | 535.78 us | 922.22 us | 1.45 ms |
| roi_decode | 10.64 us | 9.52 us | 20.76 us | 54.57 us |
| roi_prefilter_candidate_decode_total | 557.52 us | 545.52 us | 931.15 us | 1.46 ms |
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
| block2x2_runs | 0 | 0.00 | 0 |
| block_decision_tree_runs | 0 | 0.00 | 0 |
| run_length_scratch_bytes | 58496 | 204317.44 | 231296 |
| block2x2_scratch_bytes | 0 | 0.00 | 0 |
| block_decision_tree_scratch_bytes | 0 | 0.00 | 0 |

## Estimated Total Gate

| Gate | Frames Over |
| --- | ---: |
| > 2.50 ms | 145 |
| > 3.00 ms | 24 |
| > 3.50 ms | 3 |
| > 4.00 ms | 1 |
| real max | 7.37 ms |
| diagnostic max without single slowest frame | 3.74 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 4 |
| ccl_bound | 8 |
| roi_bound | 4 |
| mixed | 1 |
| aggregate_under_stage_targets | 7 |
| total | 24 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 33 | 7.37 ms | ccl_bound | 1.01 ms | 5.76 ms | 602.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 38 | 3.74 ms | mixed | 964.00 us | 1.70 ms | 1.08 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 3 | 3.52 ms | roi_bound | 958.00 us | 1.11 ms | 1.45 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 117 | 3.43 ms | mask_bound | 1.23 ms | 1.26 ms | 935.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 27 | 3.29 ms | ccl_bound | 942.00 us | 1.42 ms | 922.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 49 | 3.24 ms | aggregate_under_stage_targets | 961.00 us | 1.32 ms | 954.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 121 | 3.23 ms | aggregate_under_stage_targets | 966.00 us | 1.32 ms | 943.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 161 | 3.22 ms | roi_bound | 981.00 us | 1.17 ms | 1.07 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 20 | 3.21 ms | aggregate_under_stage_targets | 958.00 us | 1.25 ms | 1.00 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 199 | 3.19 ms | roi_bound | 982.00 us | 1.06 ms | 1.14 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 0 | 3.18 ms | mask_bound | 1.23 ms | 1.24 ms | 702.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 13 | 3.17 ms | roi_bound | 946.00 us | 1.08 ms | 1.14 ms | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 178 | 3.15 ms | mask_bound | 1.35 ms | 1.16 ms | 635.00 us | 3958 | 10 | 10 | 22828 | 4 | 1 | 17335 |
| 169 | 3.12 ms | ccl_bound | 945.00 us | 1.37 ms | 803.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 34 | 3.12 ms | ccl_bound | 977.00 us | 1.42 ms | 715.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 28 | 3.11 ms | ccl_bound | 942.00 us | 1.49 ms | 670.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 124 | 3.08 ms | ccl_bound | 956.00 us | 1.36 ms | 765.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 160 | 3.06 ms | aggregate_under_stage_targets | 967.00 us | 1.19 ms | 900.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 53 | 3.06 ms | mask_bound | 1.19 ms | 1.33 ms | 538.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 |
| 30 | 3.05 ms | ccl_bound | 971.00 us | 1.43 ms | 653.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 178 | 3.15 ms | mask_bound | 1.35 ms | 1.16 ms | 635.00 us | 3958 | 10 | 10 | 22828 | 4 | 1 | 17335 |
| 0 | 3.18 ms | mask_bound | 1.23 ms | 1.24 ms | 702.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 117 | 3.43 ms | mask_bound | 1.23 ms | 1.26 ms | 935.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 53 | 3.06 ms | mask_bound | 1.19 ms | 1.33 ms | 538.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 |
| 136 | 2.58 ms | on_target | 1.19 ms | 958.00 us | 440.00 us | 2593 | 6 | 6 | 15262 | 3 | 2 | 13254 |
| 74 | 2.85 ms | on_target | 1.14 ms | 1.02 ms | 687.00 us | 3538 | 10 | 9 | 22669 | 2 | 0 | 14928 |
| 94 | 2.77 ms | on_target | 1.06 ms | 1.19 ms | 522.00 us | 5112 | 7 | 7 | 17698 | 2 | 2 | 17680 |
| 157 | 3.00 ms | on_target | 1.06 ms | 1.14 ms | 803.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 198 | 2.77 ms | on_target | 1.04 ms | 1.09 ms | 642.00 us | 3541 | 7 | 7 | 24811 | 2 | 2 | 16095 |
| 72 | 2.49 ms | on_target | 1.04 ms | 1.03 ms | 416.00 us | 3794 | 7 | 7 | 13922 | 2 | 1 | 15065 |
| 18 | 2.95 ms | on_target | 1.02 ms | 1.21 ms | 719.00 us | 3879 | 9 | 9 | 25843 | 2 | 0 | 18475 |
| 31 | 2.93 ms | on_target | 1.01 ms | 1.45 ms | 463.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 33 | 7.37 ms | ccl_bound | 1.01 ms | 5.76 ms | 602.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 137 | 2.50 ms | on_target | 1.01 ms | 1.08 ms | 415.00 us | 3830 | 6 | 6 | 18881 | 2 | 2 | 15809 |
| 51 | 2.90 ms | on_target | 1.00 ms | 1.31 ms | 587.00 us | 5086 | 8 | 8 | 18143 | 2 | 0 | 20016 |
| 54 | 2.85 ms | on_target | 996.00 us | 1.30 ms | 550.00 us | 5330 | 7 | 7 | 17320 | 0 | 0 | 19816 |
| 17 | 2.88 ms | on_target | 995.00 us | 1.12 ms | 770.00 us | 3378 | 8 | 8 | 24167 | 2 | 0 | 17587 |
| 75 | 2.44 ms | on_target | 992.00 us | 1.03 ms | 414.00 us | 3722 | 6 | 6 | 13668 | 1 | 1 | 15065 |
| 95 | 2.70 ms | on_target | 992.00 us | 1.13 ms | 579.00 us | 4777 | 9 | 9 | 20419 | 3 | 2 | 16662 |
| 76 | 2.46 ms | on_target | 989.00 us | 999.00 us | 465.00 us | 3682 | 8 | 8 | 17426 | 2 | 2 | 14557 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 33 | 7.37 ms | ccl_bound | 1.01 ms | 5.76 ms | 602.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 38 | 3.74 ms | mixed | 964.00 us | 1.70 ms | 1.08 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 2.85 ms | on_target | 950.00 us | 1.51 ms | 391.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 3.11 ms | ccl_bound | 942.00 us | 1.49 ms | 670.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 2.99 ms | on_target | 955.00 us | 1.47 ms | 563.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 2.82 ms | on_target | 942.00 us | 1.46 ms | 424.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 2.93 ms | on_target | 1.01 ms | 1.45 ms | 463.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 32 | 2.69 ms | on_target | 953.00 us | 1.45 ms | 289.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 35 | 2.95 ms | on_target | 958.00 us | 1.44 ms | 550.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 30 | 3.05 ms | ccl_bound | 971.00 us | 1.43 ms | 653.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 3.29 ms | ccl_bound | 942.00 us | 1.42 ms | 922.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 34 | 3.12 ms | ccl_bound | 977.00 us | 1.42 ms | 715.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 36 | 3.03 ms | ccl_bound | 964.00 us | 1.40 ms | 660.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 40 | 2.86 ms | on_target | 951.00 us | 1.40 ms | 504.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 169 | 3.12 ms | ccl_bound | 945.00 us | 1.37 ms | 803.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 124 | 3.08 ms | ccl_bound | 956.00 us | 1.36 ms | 765.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 123 | 2.82 ms | on_target | 960.00 us | 1.35 ms | 509.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 120 | 2.82 ms | on_target | 962.00 us | 1.34 ms | 519.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 50 | 2.74 ms | on_target | 953.00 us | 1.33 ms | 457.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 53 | 3.06 ms | mask_bound | 1.19 ms | 1.33 ms | 538.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.52 ms | roi_bound | 958.00 us | 1.11 ms | 1.45 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 199 | 3.19 ms | roi_bound | 982.00 us | 1.06 ms | 1.14 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 13 | 3.17 ms | roi_bound | 946.00 us | 1.08 ms | 1.14 ms | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 38 | 3.74 ms | mixed | 964.00 us | 1.70 ms | 1.08 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 161 | 3.22 ms | roi_bound | 981.00 us | 1.17 ms | 1.07 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 20 | 3.21 ms | aggregate_under_stage_targets | 958.00 us | 1.25 ms | 1.00 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 3.24 ms | aggregate_under_stage_targets | 961.00 us | 1.32 ms | 954.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 121 | 3.23 ms | aggregate_under_stage_targets | 966.00 us | 1.32 ms | 943.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 117 | 3.43 ms | mask_bound | 1.23 ms | 1.26 ms | 935.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 27 | 3.29 ms | ccl_bound | 942.00 us | 1.42 ms | 922.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 160 | 3.06 ms | aggregate_under_stage_targets | 967.00 us | 1.19 ms | 900.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 150 | 2.83 ms | on_target | 942.00 us | 1.02 ms | 865.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 153 | 3.03 ms | aggregate_under_stage_targets | 968.00 us | 1.23 ms | 825.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 163 | 2.89 ms | on_target | 945.00 us | 1.12 ms | 819.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 |
| 116 | 3.05 ms | aggregate_under_stage_targets | 981.00 us | 1.25 ms | 818.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 77 | 2.79 ms | on_target | 963.00 us | 1.01 ms | 813.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 |
| 157 | 3.00 ms | on_target | 1.06 ms | 1.14 ms | 803.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 169 | 3.12 ms | ccl_bound | 945.00 us | 1.37 ms | 803.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 70 | 2.90 ms | on_target | 954.00 us | 1.15 ms | 793.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 |
| 9 | 2.82 ms | on_target | 940.00 us | 1.09 ms | 789.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.23 ms | aggregate_under_stage_targets | 966.00 us | 1.32 ms | 943.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 3 | 3.52 ms | roi_bound | 958.00 us | 1.11 ms | 1.45 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 117 | 3.43 ms | mask_bound | 1.23 ms | 1.26 ms | 935.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 3.08 ms | ccl_bound | 956.00 us | 1.36 ms | 765.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 130 | 2.81 ms | on_target | 963.00 us | 1.09 ms | 759.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 126 | 2.81 ms | on_target | 973.00 us | 1.16 ms | 684.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 |
| 116 | 3.05 ms | aggregate_under_stage_targets | 981.00 us | 1.25 ms | 818.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 161 | 3.22 ms | roi_bound | 981.00 us | 1.17 ms | 1.07 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 131 | 2.64 ms | on_target | 948.00 us | 1.05 ms | 643.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 |
| 199 | 3.19 ms | roi_bound | 982.00 us | 1.06 ms | 1.14 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 160 | 3.06 ms | aggregate_under_stage_targets | 967.00 us | 1.19 ms | 900.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 13 | 3.17 ms | roi_bound | 946.00 us | 1.08 ms | 1.14 ms | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 157 | 3.00 ms | on_target | 1.06 ms | 1.14 ms | 803.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 20 | 3.21 ms | aggregate_under_stage_targets | 958.00 us | 1.25 ms | 1.00 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 3.24 ms | aggregate_under_stage_targets | 961.00 us | 1.32 ms | 954.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 38 | 3.74 ms | mixed | 964.00 us | 1.70 ms | 1.08 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 7 | 2.76 ms | on_target | 946.00 us | 1.06 ms | 754.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 |
| 150 | 2.83 ms | on_target | 942.00 us | 1.02 ms | 865.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 176 | 2.70 ms | on_target | 985.00 us | 1.07 ms | 643.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 |
| 169 | 3.12 ms | ccl_bound | 945.00 us | 1.37 ms | 803.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.74 ms | mixed | 964.00 us | 1.70 ms | 1.08 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 2.85 ms | on_target | 950.00 us | 1.51 ms | 391.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 3.11 ms | ccl_bound | 942.00 us | 1.49 ms | 670.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 29 | 2.82 ms | on_target | 942.00 us | 1.46 ms | 424.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 37 | 2.99 ms | on_target | 955.00 us | 1.47 ms | 563.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 31 | 2.93 ms | on_target | 1.01 ms | 1.45 ms | 463.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 169 | 3.12 ms | ccl_bound | 945.00 us | 1.37 ms | 803.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 30 | 3.05 ms | ccl_bound | 971.00 us | 1.43 ms | 653.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 40 | 2.86 ms | on_target | 951.00 us | 1.40 ms | 504.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 3.08 ms | ccl_bound | 956.00 us | 1.36 ms | 765.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 168 | 3.00 ms | aggregate_under_stage_targets | 964.00 us | 1.33 ms | 711.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 32 | 2.69 ms | on_target | 953.00 us | 1.45 ms | 289.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 123 | 2.82 ms | on_target | 960.00 us | 1.35 ms | 509.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 170 | 2.80 ms | on_target | 948.00 us | 1.32 ms | 531.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 27 | 3.29 ms | ccl_bound | 942.00 us | 1.42 ms | 922.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 36 | 3.03 ms | ccl_bound | 964.00 us | 1.40 ms | 660.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 171 | 2.95 ms | on_target | 949.00 us | 1.29 ms | 712.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 120 | 2.82 ms | on_target | 962.00 us | 1.34 ms | 519.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 35 | 2.95 ms | on_target | 958.00 us | 1.44 ms | 550.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 33 | 7.37 ms | ccl_bound | 1.01 ms | 5.76 ms | 602.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.74 ms | mixed | 964.00 us | 1.70 ms | 1.08 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 2.85 ms | on_target | 950.00 us | 1.51 ms | 391.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 3.11 ms | ccl_bound | 942.00 us | 1.49 ms | 670.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 2.99 ms | on_target | 955.00 us | 1.47 ms | 563.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 2.82 ms | on_target | 942.00 us | 1.46 ms | 424.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 2.93 ms | on_target | 1.01 ms | 1.45 ms | 463.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 3.05 ms | ccl_bound | 971.00 us | 1.43 ms | 653.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 3.29 ms | ccl_bound | 942.00 us | 1.42 ms | 922.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 35 | 2.95 ms | on_target | 958.00 us | 1.44 ms | 550.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 32 | 2.69 ms | on_target | 953.00 us | 1.45 ms | 289.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 36 | 3.03 ms | ccl_bound | 964.00 us | 1.40 ms | 660.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 34 | 3.12 ms | ccl_bound | 977.00 us | 1.42 ms | 715.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 33 | 7.37 ms | ccl_bound | 1.01 ms | 5.76 ms | 602.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 40 | 2.86 ms | on_target | 951.00 us | 1.40 ms | 504.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 3.08 ms | ccl_bound | 956.00 us | 1.36 ms | 765.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 169 | 3.12 ms | ccl_bound | 945.00 us | 1.37 ms | 803.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 2.82 ms | on_target | 960.00 us | 1.35 ms | 509.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 50 | 2.74 ms | on_target | 953.00 us | 1.33 ms | 457.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 120 | 2.82 ms | on_target | 962.00 us | 1.34 ms | 519.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 111 | 2.79 ms | on_target | 957.00 us | 1.31 ms | 523.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
