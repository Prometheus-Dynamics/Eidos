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
| estimated_total | 2.71 ms | 2.68 ms | 3.22 ms | 3.74 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 969.84 us | 956.46 us | 1.02 ms | 1.53 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.19 ms | 1.17 ms | 1.45 ms | 1.73 ms |
| run_length_ccl_scan | 1.16 ms | 1.14 ms | 1.41 ms | 1.68 ms |
| run_length_ccl_finalize | 28.21 us | 27.17 us | 38.24 us | 73.28 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 28.21 us | 27.17 us | 38.24 us | 73.28 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 544.47 us | 528.04 us | 916.89 us | 1.44 ms |
| roi_decode | 10.40 us | 9.57 us | 19.82 us | 50.81 us |
| roi_prefilter_candidate_decode_total | 555.28 us | 539.45 us | 926.94 us | 1.45 ms |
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
| > 2.50 ms | 152 |
| > 3.00 ms | 30 |
| > 3.50 ms | 2 |
| > 4.00 ms | 0 |
| real max | 3.74 ms |
| diagnostic max without single slowest frame | 3.55 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 4 |
| ccl_bound | 13 |
| roi_bound | 4 |
| mixed | 2 |
| aggregate_under_stage_targets | 7 |
| total | 30 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.74 ms | mixed | 951.00 us | 1.73 ms | 1.06 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 3 | 3.55 ms | roi_bound | 954.00 us | 1.16 ms | 1.44 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 27 | 3.43 ms | ccl_bound | 1.02 ms | 1.47 ms | 929.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 28 | 3.39 ms | ccl_bound | 990.00 us | 1.64 ms | 760.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 49 | 3.32 ms | ccl_bound | 1.01 ms | 1.36 ms | 947.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 9 | 3.30 ms | mask_bound | 1.35 ms | 1.16 ms | 800.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |
| 169 | 3.28 ms | ccl_bound | 1.03 ms | 1.40 ms | 846.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 121 | 3.25 ms | ccl_bound | 956.00 us | 1.36 ms | 940.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 20 | 3.23 ms | roi_bound | 949.00 us | 1.27 ms | 1.01 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 161 | 3.22 ms | roi_bound | 947.00 us | 1.19 ms | 1.08 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 0 | 3.17 ms | mask_bound | 1.23 ms | 1.25 ms | 696.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 117 | 3.17 ms | aggregate_under_stage_targets | 995.00 us | 1.25 ms | 916.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 111 | 3.16 ms | mixed | 1.28 ms | 1.35 ms | 528.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
| 109 | 3.15 ms | mask_bound | 1.53 ms | 1.26 ms | 362.00 us | 4625 | 5 | 5 | 13762 | 1 | 0 | 18573 |
| 47 | 3.12 ms | ccl_bound | 992.00 us | 1.39 ms | 735.00 us | 4780 | 8 | 8 | 20622 | 2 | 1 | 19770 |
| 124 | 3.11 ms | ccl_bound | 947.00 us | 1.39 ms | 771.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 153 | 3.10 ms | aggregate_under_stage_targets | 962.00 us | 1.27 ms | 865.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 34 | 3.10 ms | ccl_bound | 964.00 us | 1.42 ms | 705.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 199 | 3.08 ms | roi_bound | 947.00 us | 1.07 ms | 1.06 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 30 | 3.08 ms | ccl_bound | 983.00 us | 1.47 ms | 628.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 109 | 3.15 ms | mask_bound | 1.53 ms | 1.26 ms | 362.00 us | 4625 | 5 | 5 | 13762 | 1 | 0 | 18573 |
| 9 | 3.30 ms | mask_bound | 1.35 ms | 1.16 ms | 800.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |
| 111 | 3.16 ms | mixed | 1.28 ms | 1.35 ms | 528.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
| 0 | 3.17 ms | mask_bound | 1.23 ms | 1.25 ms | 696.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 130 | 3.04 ms | mask_bound | 1.10 ms | 1.16 ms | 774.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 154 | 2.89 ms | on_target | 1.05 ms | 1.30 ms | 551.00 us | 5414 | 7 | 7 | 20709 | 2 | 1 | 19032 |
| 150 | 2.97 ms | on_target | 1.04 ms | 1.05 ms | 877.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 169 | 3.28 ms | ccl_bound | 1.03 ms | 1.40 ms | 846.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 27 | 3.43 ms | ccl_bound | 1.02 ms | 1.47 ms | 929.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 46 | 2.86 ms | on_target | 1.02 ms | 1.31 ms | 525.00 us | 4640 | 7 | 7 | 16349 | 2 | 0 | 19906 |
| 66 | 2.61 ms | on_target | 1.01 ms | 1.25 ms | 343.00 us | 5093 | 6 | 6 | 11299 | 2 | 0 | 18283 |
| 49 | 3.32 ms | ccl_bound | 1.01 ms | 1.36 ms | 947.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 129 | 2.67 ms | on_target | 1.00 ms | 1.12 ms | 547.00 us | 3975 | 8 | 8 | 19659 | 3 | 2 | 16175 |
| 151 | 2.81 ms | on_target | 1.00 ms | 1.03 ms | 774.00 us | 3166 | 12 | 12 | 26367 | 4 | 1 | 14787 |
| 132 | 2.31 ms | on_target | 998.00 us | 986.00 us | 322.00 us | 3074 | 5 | 5 | 13836 | 2 | 2 | 13915 |
| 10 | 2.89 ms | on_target | 997.00 us | 1.16 ms | 729.00 us | 3236 | 9 | 9 | 24033 | 2 | 0 | 17833 |
| 87 | 2.28 ms | on_target | 996.00 us | 956.00 us | 330.00 us | 3023 | 5 | 5 | 11522 | 1 | 1 | 13505 |
| 48 | 2.89 ms | on_target | 995.00 us | 1.34 ms | 550.00 us | 5097 | 8 | 8 | 18476 | 2 | 1 | 20139 |
| 117 | 3.17 ms | aggregate_under_stage_targets | 995.00 us | 1.25 ms | 916.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 47 | 3.12 ms | ccl_bound | 992.00 us | 1.39 ms | 735.00 us | 4780 | 8 | 8 | 20622 | 2 | 1 | 19770 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.74 ms | mixed | 951.00 us | 1.73 ms | 1.06 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 28 | 3.39 ms | ccl_bound | 990.00 us | 1.64 ms | 760.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 39 | 2.86 ms | on_target | 948.00 us | 1.55 ms | 356.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 37 | 3.00 ms | ccl_bound | 947.00 us | 1.51 ms | 544.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 2.90 ms | on_target | 969.00 us | 1.50 ms | 426.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 2.92 ms | on_target | 961.00 us | 1.49 ms | 462.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 27 | 3.43 ms | ccl_bound | 1.02 ms | 1.47 ms | 929.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 30 | 3.08 ms | ccl_bound | 983.00 us | 1.47 ms | 628.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 170 | 3.01 ms | ccl_bound | 988.00 us | 1.46 ms | 562.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 35 | 2.94 ms | on_target | 942.00 us | 1.45 ms | 545.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 32 | 2.71 ms | on_target | 973.00 us | 1.45 ms | 287.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 40 | 2.89 ms | on_target | 947.00 us | 1.44 ms | 502.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 33 | 2.84 ms | on_target | 949.00 us | 1.43 ms | 465.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 34 | 3.10 ms | ccl_bound | 964.00 us | 1.42 ms | 705.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 36 | 3.05 ms | ccl_bound | 954.00 us | 1.42 ms | 669.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 169 | 3.28 ms | ccl_bound | 1.03 ms | 1.40 ms | 846.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 47 | 3.12 ms | ccl_bound | 992.00 us | 1.39 ms | 735.00 us | 4780 | 8 | 8 | 20622 | 2 | 1 | 19770 |
| 124 | 3.11 ms | ccl_bound | 947.00 us | 1.39 ms | 771.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 120 | 2.85 ms | on_target | 946.00 us | 1.39 ms | 519.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 123 | 2.82 ms | on_target | 946.00 us | 1.38 ms | 488.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.55 ms | roi_bound | 954.00 us | 1.16 ms | 1.44 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 161 | 3.22 ms | roi_bound | 947.00 us | 1.19 ms | 1.08 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 199 | 3.08 ms | roi_bound | 947.00 us | 1.07 ms | 1.06 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 38 | 3.74 ms | mixed | 951.00 us | 1.73 ms | 1.06 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 20 | 3.23 ms | roi_bound | 949.00 us | 1.27 ms | 1.01 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 13 | 3.04 ms | aggregate_under_stage_targets | 953.00 us | 1.10 ms | 991.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 49 | 3.32 ms | ccl_bound | 1.01 ms | 1.36 ms | 947.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 121 | 3.25 ms | ccl_bound | 956.00 us | 1.36 ms | 940.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 27 | 3.43 ms | ccl_bound | 1.02 ms | 1.47 ms | 929.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 117 | 3.17 ms | aggregate_under_stage_targets | 995.00 us | 1.25 ms | 916.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 160 | 3.06 ms | aggregate_under_stage_targets | 948.00 us | 1.22 ms | 893.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 150 | 2.97 ms | on_target | 1.04 ms | 1.05 ms | 877.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 153 | 3.10 ms | aggregate_under_stage_targets | 962.00 us | 1.27 ms | 865.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 169 | 3.28 ms | ccl_bound | 1.03 ms | 1.40 ms | 846.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 70 | 2.95 ms | on_target | 961.00 us | 1.17 ms | 814.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 |
| 163 | 2.89 ms | on_target | 944.00 us | 1.13 ms | 813.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 |
| 77 | 2.79 ms | on_target | 954.00 us | 1.03 ms | 805.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 |
| 116 | 3.03 ms | aggregate_under_stage_targets | 949.00 us | 1.28 ms | 802.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 9 | 3.30 ms | mask_bound | 1.35 ms | 1.16 ms | 800.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |
| 157 | 2.94 ms | on_target | 978.00 us | 1.16 ms | 798.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.25 ms | ccl_bound | 956.00 us | 1.36 ms | 940.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 3 | 3.55 ms | roi_bound | 954.00 us | 1.16 ms | 1.44 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 117 | 3.17 ms | aggregate_under_stage_targets | 995.00 us | 1.25 ms | 916.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 3.11 ms | ccl_bound | 947.00 us | 1.39 ms | 771.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 130 | 3.04 ms | mask_bound | 1.10 ms | 1.16 ms | 774.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 126 | 2.85 ms | on_target | 968.00 us | 1.19 ms | 686.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 |
| 116 | 3.03 ms | aggregate_under_stage_targets | 949.00 us | 1.28 ms | 802.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 161 | 3.22 ms | roi_bound | 947.00 us | 1.19 ms | 1.08 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 131 | 2.69 ms | on_target | 974.00 us | 1.06 ms | 650.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 |
| 199 | 3.08 ms | roi_bound | 947.00 us | 1.07 ms | 1.06 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 160 | 3.06 ms | aggregate_under_stage_targets | 948.00 us | 1.22 ms | 893.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 13 | 3.04 ms | aggregate_under_stage_targets | 953.00 us | 1.10 ms | 991.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 157 | 2.94 ms | on_target | 978.00 us | 1.16 ms | 798.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 20 | 3.23 ms | roi_bound | 949.00 us | 1.27 ms | 1.01 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 3.32 ms | ccl_bound | 1.01 ms | 1.36 ms | 947.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 38 | 3.74 ms | mixed | 951.00 us | 1.73 ms | 1.06 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 7 | 2.83 ms | on_target | 965.00 us | 1.09 ms | 765.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 |
| 150 | 2.97 ms | on_target | 1.04 ms | 1.05 ms | 877.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 176 | 2.67 ms | on_target | 961.00 us | 1.09 ms | 619.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 |
| 169 | 3.28 ms | ccl_bound | 1.03 ms | 1.40 ms | 846.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.74 ms | mixed | 951.00 us | 1.73 ms | 1.06 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 2.86 ms | on_target | 948.00 us | 1.55 ms | 356.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 3.39 ms | ccl_bound | 990.00 us | 1.64 ms | 760.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 29 | 2.90 ms | on_target | 969.00 us | 1.50 ms | 426.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 37 | 3.00 ms | ccl_bound | 947.00 us | 1.51 ms | 544.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 31 | 2.92 ms | on_target | 961.00 us | 1.49 ms | 462.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 169 | 3.28 ms | ccl_bound | 1.03 ms | 1.40 ms | 846.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 30 | 3.08 ms | ccl_bound | 983.00 us | 1.47 ms | 628.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 40 | 2.89 ms | on_target | 947.00 us | 1.44 ms | 502.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 3.11 ms | ccl_bound | 947.00 us | 1.39 ms | 771.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 168 | 3.03 ms | ccl_bound | 942.00 us | 1.35 ms | 730.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 32 | 2.71 ms | on_target | 973.00 us | 1.45 ms | 287.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 123 | 2.82 ms | on_target | 946.00 us | 1.38 ms | 488.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 170 | 3.01 ms | ccl_bound | 988.00 us | 1.46 ms | 562.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 27 | 3.43 ms | ccl_bound | 1.02 ms | 1.47 ms | 929.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 36 | 3.05 ms | ccl_bound | 954.00 us | 1.42 ms | 669.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 171 | 3.03 ms | aggregate_under_stage_targets | 965.00 us | 1.32 ms | 747.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 120 | 2.85 ms | on_target | 946.00 us | 1.39 ms | 519.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 35 | 2.94 ms | on_target | 942.00 us | 1.45 ms | 545.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 33 | 2.84 ms | on_target | 949.00 us | 1.43 ms | 465.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.74 ms | mixed | 951.00 us | 1.73 ms | 1.06 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 2.86 ms | on_target | 948.00 us | 1.55 ms | 356.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 3.39 ms | ccl_bound | 990.00 us | 1.64 ms | 760.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 3.00 ms | ccl_bound | 947.00 us | 1.51 ms | 544.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 2.90 ms | on_target | 969.00 us | 1.50 ms | 426.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 2.92 ms | on_target | 961.00 us | 1.49 ms | 462.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 3.08 ms | ccl_bound | 983.00 us | 1.47 ms | 628.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 3.43 ms | ccl_bound | 1.02 ms | 1.47 ms | 929.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 35 | 2.94 ms | on_target | 942.00 us | 1.45 ms | 545.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 32 | 2.71 ms | on_target | 973.00 us | 1.45 ms | 287.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 36 | 3.05 ms | ccl_bound | 954.00 us | 1.42 ms | 669.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 34 | 3.10 ms | ccl_bound | 964.00 us | 1.42 ms | 705.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 33 | 2.84 ms | on_target | 949.00 us | 1.43 ms | 465.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 40 | 2.89 ms | on_target | 947.00 us | 1.44 ms | 502.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 3.11 ms | ccl_bound | 947.00 us | 1.39 ms | 771.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 169 | 3.28 ms | ccl_bound | 1.03 ms | 1.40 ms | 846.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 2.82 ms | on_target | 946.00 us | 1.38 ms | 488.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 50 | 2.78 ms | on_target | 975.00 us | 1.36 ms | 439.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 120 | 2.85 ms | on_target | 946.00 us | 1.39 ms | 519.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 111 | 3.16 ms | mixed | 1.28 ms | 1.35 ms | 528.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
