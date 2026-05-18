# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- size: 1280x800
- frames: 200
- prefilter: roi_ccl=run_length, mask_mode=box_local_high_pass, roi_contour_algorithm=suzuki_external, roi_report_mode=fast_no_report, min_width=20, min_height=20, min_area=300, max_area=4294967295, min_extent_percent=15, max_extent_percent=90, min_aspect_x100=0, max_aspect_x100=300, roi_pad=2, roi_pad_max=2, roi_pad_divisor=8, merge_gap=0, max_rois=18446744073709551615, mask_row_bands=1, ccl_bands=4

| Diagnostic Feature | Active |
| --- | ---: |
| ccl-substage-timing | false |
| threshold-substage-timing | false |

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| estimated_total | 884.67 us | 871.76 us | 1.13 ms | 1.43 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 246.51 us | 239.54 us | 296.66 us | 598.37 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 419.75 us | 412.03 us | 522.91 us | 634.62 us |
| run_length_ccl_scan | 404.75 us | 395.72 us | 502.16 us | 613.60 us |
| run_length_ccl_finalize | 14.65 us | 13.93 us | 20.45 us | 30.30 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 14.65 us | 13.93 us | 20.45 us | 30.30 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 218.42 us | 210.89 us | 369.68 us | 588.46 us |
| roi_decode | 3.75 us | 3.37 us | 7.44 us | 11.14 us |
| roi_prefilter_candidate_decode_total | 222.29 us | 214.28 us | 373.25 us | 592.08 us |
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
| > 2.50 ms | 0 |
| > 3.00 ms | 0 |
| > 3.50 ms | 0 |
| > 4.00 ms | 0 |
| real max | 1.43 ms |
| diagnostic max without single slowest frame | 1.42 ms |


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


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.43 ms | on_target | 244.00 us | 626.00 us | 560.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 70 | 1.42 ms | on_target | 371.00 us | 555.00 us | 488.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 |
| 0 | 1.41 ms | on_target | 598.00 us | 513.00 us | 299.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 3 | 1.27 ms | on_target | 244.00 us | 440.00 us | 588.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 38 | 1.26 ms | on_target | 234.00 us | 613.00 us | 416.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 123 | 1.23 ms | on_target | 356.00 us | 634.00 us | 239.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 69 | 1.20 ms | on_target | 257.00 us | 595.00 us | 349.00 us | 4947 | 8 | 8 | 18015 | 2 | 0 | 17774 |
| 4 | 1.19 ms | on_target | 366.00 us | 537.00 us | 282.00 us | 2664 | 8 | 8 | 15958 | 2 | 0 | 17673 |
| 124 | 1.13 ms | on_target | 302.00 us | 501.00 us | 325.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 122 | 1.13 ms | on_target | 334.00 us | 595.00 us | 196.00 us | 5562 | 6 | 6 | 15110 | 4 | 1 | 19895 |
| 27 | 1.10 ms | on_target | 242.00 us | 505.00 us | 356.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 161 | 1.07 ms | on_target | 234.00 us | 413.00 us | 424.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 49 | 1.06 ms | on_target | 235.00 us | 458.00 us | 369.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 20 | 1.06 ms | on_target | 238.00 us | 434.00 us | 386.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 117 | 1.05 ms | on_target | 240.00 us | 442.00 us | 372.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 142 | 1.03 ms | on_target | 246.00 us | 554.00 us | 226.00 us | 4494 | 6 | 6 | 17464 | 2 | 2 | 16394 |
| 169 | 1.03 ms | on_target | 238.00 us | 472.00 us | 317.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 28 | 1.02 ms | on_target | 238.00 us | 522.00 us | 260.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 116 | 1.02 ms | on_target | 265.00 us | 428.00 us | 322.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 199 | 1.02 ms | on_target | 240.00 us | 363.00 us | 413.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.41 ms | on_target | 598.00 us | 513.00 us | 299.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 70 | 1.42 ms | on_target | 371.00 us | 555.00 us | 488.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 |
| 4 | 1.19 ms | on_target | 366.00 us | 537.00 us | 282.00 us | 2664 | 8 | 8 | 15958 | 2 | 0 | 17673 |
| 123 | 1.23 ms | on_target | 356.00 us | 634.00 us | 239.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 122 | 1.13 ms | on_target | 334.00 us | 595.00 us | 196.00 us | 5562 | 6 | 6 | 15110 | 4 | 1 | 19895 |
| 134 | 879.00 us | on_target | 331.00 us | 439.00 us | 108.00 us | 2775 | 5 | 5 | 11931 | 3 | 2 | 13647 |
| 86 | 964.00 us | on_target | 317.00 us | 377.00 us | 269.00 us | 3141 | 10 | 10 | 21648 | 3 | 1 | 13689 |
| 97 | 927.00 us | on_target | 304.00 us | 361.00 us | 262.00 us | 3542 | 9 | 9 | 21375 | 2 | 1 | 14285 |
| 124 | 1.13 ms | on_target | 302.00 us | 501.00 us | 325.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 99 | 859.00 us | on_target | 296.00 us | 345.00 us | 216.00 us | 2946 | 8 | 8 | 17940 | 2 | 2 | 13195 |
| 143 | 795.00 us | on_target | 271.00 us | 392.00 us | 131.00 us | 4167 | 5 | 5 | 15146 | 3 | 2 | 15924 |
| 71 | 888.00 us | on_target | 270.00 us | 393.00 us | 225.00 us | 4170 | 8 | 8 | 18936 | 1 | 0 | 15944 |
| 116 | 1.02 ms | on_target | 265.00 us | 428.00 us | 322.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 119 | 934.00 us | on_target | 261.00 us | 467.00 us | 205.00 us | 5449 | 7 | 7 | 18711 | 2 | 0 | 19623 |
| 152 | 862.00 us | on_target | 259.00 us | 361.00 us | 242.00 us | 3552 | 8 | 8 | 21858 | 2 | 1 | 15529 |
| 69 | 1.20 ms | on_target | 257.00 us | 595.00 us | 349.00 us | 4947 | 8 | 8 | 18015 | 2 | 0 | 17774 |
| 84 | 736.00 us | on_target | 253.00 us | 343.00 us | 139.00 us | 3447 | 6 | 6 | 12975 | 2 | 2 | 13697 |
| 100 | 845.00 us | on_target | 253.00 us | 337.00 us | 253.00 us | 2943 | 9 | 9 | 21929 | 2 | 2 | 13495 |
| 1 | 925.00 us | on_target | 252.00 us | 458.00 us | 215.00 us | 3159 | 8 | 8 | 17073 | 3 | 0 | 18680 |
| 58 | 832.00 us | on_target | 251.00 us | 429.00 us | 151.00 us | 4394 | 6 | 6 | 11564 | 2 | 1 | 17710 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 123 | 1.23 ms | on_target | 356.00 us | 634.00 us | 239.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 121 | 1.43 ms | on_target | 244.00 us | 626.00 us | 560.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 38 | 1.26 ms | on_target | 234.00 us | 613.00 us | 416.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 69 | 1.20 ms | on_target | 257.00 us | 595.00 us | 349.00 us | 4947 | 8 | 8 | 18015 | 2 | 0 | 17774 |
| 122 | 1.13 ms | on_target | 334.00 us | 595.00 us | 196.00 us | 5562 | 6 | 6 | 15110 | 4 | 1 | 19895 |
| 70 | 1.42 ms | on_target | 371.00 us | 555.00 us | 488.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 |
| 142 | 1.03 ms | on_target | 246.00 us | 554.00 us | 226.00 us | 4494 | 6 | 6 | 17464 | 2 | 2 | 16394 |
| 4 | 1.19 ms | on_target | 366.00 us | 537.00 us | 282.00 us | 2664 | 8 | 8 | 15958 | 2 | 0 | 17673 |
| 39 | 907.00 us | on_target | 235.00 us | 533.00 us | 138.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.02 ms | on_target | 238.00 us | 522.00 us | 260.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 31 | 946.00 us | on_target | 244.00 us | 521.00 us | 179.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 37 | 965.00 us | on_target | 235.00 us | 518.00 us | 212.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 0 | 1.41 ms | on_target | 598.00 us | 513.00 us | 299.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 29 | 931.00 us | on_target | 235.00 us | 513.00 us | 182.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 27 | 1.10 ms | on_target | 242.00 us | 505.00 us | 356.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 30 | 987.00 us | on_target | 237.00 us | 505.00 us | 245.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 124 | 1.13 ms | on_target | 302.00 us | 501.00 us | 325.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 120 | 949.00 us | on_target | 243.00 us | 494.00 us | 211.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 32 | 837.00 us | on_target | 235.00 us | 491.00 us | 110.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 40 | 921.00 us | on_target | 234.00 us | 491.00 us | 195.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.27 ms | on_target | 244.00 us | 440.00 us | 588.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 121 | 1.43 ms | on_target | 244.00 us | 626.00 us | 560.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 70 | 1.42 ms | on_target | 371.00 us | 555.00 us | 488.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 |
| 161 | 1.07 ms | on_target | 234.00 us | 413.00 us | 424.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 38 | 1.26 ms | on_target | 234.00 us | 613.00 us | 416.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 199 | 1.02 ms | on_target | 240.00 us | 363.00 us | 413.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 20 | 1.06 ms | on_target | 238.00 us | 434.00 us | 386.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 13 | 996.00 us | on_target | 240.00 us | 380.00 us | 376.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 117 | 1.05 ms | on_target | 240.00 us | 442.00 us | 372.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 49 | 1.06 ms | on_target | 235.00 us | 458.00 us | 369.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 160 | 1.01 ms | on_target | 234.00 us | 412.00 us | 363.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 27 | 1.10 ms | on_target | 242.00 us | 505.00 us | 356.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 69 | 1.20 ms | on_target | 257.00 us | 595.00 us | 349.00 us | 4947 | 8 | 8 | 18015 | 2 | 0 | 17774 |
| 150 | 925.00 us | on_target | 237.00 us | 354.00 us | 333.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 163 | 954.00 us | on_target | 233.00 us | 388.00 us | 332.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 |
| 157 | 981.00 us | on_target | 243.00 us | 408.00 us | 329.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 153 | 997.00 us | on_target | 235.00 us | 435.00 us | 327.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 77 | 931.00 us | on_target | 241.00 us | 363.00 us | 326.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 |
| 124 | 1.13 ms | on_target | 302.00 us | 501.00 us | 325.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 116 | 1.02 ms | on_target | 265.00 us | 428.00 us | 322.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.43 ms | on_target | 244.00 us | 626.00 us | 560.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 3 | 1.27 ms | on_target | 244.00 us | 440.00 us | 588.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 117 | 1.05 ms | on_target | 240.00 us | 442.00 us | 372.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 1.13 ms | on_target | 302.00 us | 501.00 us | 325.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 130 | 954.00 us | on_target | 251.00 us | 393.00 us | 309.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 126 | 951.00 us | on_target | 250.00 us | 422.00 us | 279.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 |
| 116 | 1.02 ms | on_target | 265.00 us | 428.00 us | 322.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 161 | 1.07 ms | on_target | 234.00 us | 413.00 us | 424.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 131 | 890.00 us | on_target | 249.00 us | 375.00 us | 265.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 |
| 199 | 1.02 ms | on_target | 240.00 us | 363.00 us | 413.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 160 | 1.01 ms | on_target | 234.00 us | 412.00 us | 363.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 13 | 996.00 us | on_target | 240.00 us | 380.00 us | 376.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 157 | 981.00 us | on_target | 243.00 us | 408.00 us | 329.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 20 | 1.06 ms | on_target | 238.00 us | 434.00 us | 386.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 1.06 ms | on_target | 235.00 us | 458.00 us | 369.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 38 | 1.26 ms | on_target | 234.00 us | 613.00 us | 416.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 7 | 913.00 us | on_target | 230.00 us | 392.00 us | 290.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 |
| 150 | 925.00 us | on_target | 237.00 us | 354.00 us | 333.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 176 | 843.00 us | on_target | 239.00 us | 362.00 us | 240.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 |
| 169 | 1.03 ms | on_target | 238.00 us | 472.00 us | 317.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.26 ms | on_target | 234.00 us | 613.00 us | 416.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 907.00 us | on_target | 235.00 us | 533.00 us | 138.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.02 ms | on_target | 238.00 us | 522.00 us | 260.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 29 | 931.00 us | on_target | 235.00 us | 513.00 us | 182.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 37 | 965.00 us | on_target | 235.00 us | 518.00 us | 212.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 31 | 946.00 us | on_target | 244.00 us | 521.00 us | 179.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 169 | 1.03 ms | on_target | 238.00 us | 472.00 us | 317.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 30 | 987.00 us | on_target | 237.00 us | 505.00 us | 245.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 40 | 921.00 us | on_target | 234.00 us | 491.00 us | 195.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 1.13 ms | on_target | 302.00 us | 501.00 us | 325.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 168 | 983.00 us | on_target | 233.00 us | 469.00 us | 279.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 32 | 837.00 us | on_target | 235.00 us | 491.00 us | 110.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 123 | 1.23 ms | on_target | 356.00 us | 634.00 us | 239.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 170 | 903.00 us | on_target | 234.00 us | 461.00 us | 208.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 27 | 1.10 ms | on_target | 242.00 us | 505.00 us | 356.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 36 | 979.00 us | on_target | 233.00 us | 488.00 us | 257.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 171 | 965.00 us | on_target | 235.00 us | 451.00 us | 278.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 120 | 949.00 us | on_target | 243.00 us | 494.00 us | 211.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 35 | 938.00 us | on_target | 233.00 us | 487.00 us | 217.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 33 | 902.00 us | on_target | 236.00 us | 484.00 us | 181.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.26 ms | on_target | 234.00 us | 613.00 us | 416.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 907.00 us | on_target | 235.00 us | 533.00 us | 138.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.02 ms | on_target | 238.00 us | 522.00 us | 260.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 965.00 us | on_target | 235.00 us | 518.00 us | 212.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 931.00 us | on_target | 235.00 us | 513.00 us | 182.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 946.00 us | on_target | 244.00 us | 521.00 us | 179.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 987.00 us | on_target | 237.00 us | 505.00 us | 245.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 1.10 ms | on_target | 242.00 us | 505.00 us | 356.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 35 | 938.00 us | on_target | 233.00 us | 487.00 us | 217.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 32 | 837.00 us | on_target | 235.00 us | 491.00 us | 110.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 36 | 979.00 us | on_target | 233.00 us | 488.00 us | 257.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 34 | 993.00 us | on_target | 236.00 us | 483.00 us | 273.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 33 | 902.00 us | on_target | 236.00 us | 484.00 us | 181.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 40 | 921.00 us | on_target | 234.00 us | 491.00 us | 195.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 1.13 ms | on_target | 302.00 us | 501.00 us | 325.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 169 | 1.03 ms | on_target | 238.00 us | 472.00 us | 317.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 1.23 ms | on_target | 356.00 us | 634.00 us | 239.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 50 | 879.00 us | on_target | 237.00 us | 471.00 us | 170.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 120 | 949.00 us | on_target | 243.00 us | 494.00 us | 211.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 111 | 900.00 us | on_target | 233.00 us | 462.00 us | 204.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
