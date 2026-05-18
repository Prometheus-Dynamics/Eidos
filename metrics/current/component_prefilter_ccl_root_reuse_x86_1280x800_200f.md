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
| estimated_total | 869.80 us | 861.10 us | 1.05 ms | 1.43 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 250.37 us | 244.61 us | 260.72 us | 661.75 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 415.66 us | 409.91 us | 518.05 us | 632.07 us |
| run_length_ccl_scan | 399.24 us | 393.77 us | 495.29 us | 605.17 us |
| run_length_ccl_finalize | 16.07 us | 15.78 us | 21.69 us | 26.63 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 16.07 us | 15.78 us | 21.69 us | 26.63 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 203.77 us | 198.99 us | 335.78 us | 571.73 us |
| roi_decode | 3.53 us | 3.28 us | 6.86 us | 10.20 us |
| roi_prefilter_candidate_decode_total | 207.43 us | 203.74 us | 341.15 us | 575.14 us |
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
| > 2.50 ms | 0 |
| > 3.00 ms | 0 |
| > 3.50 ms | 0 |
| > 4.00 ms | 0 |
| real max | 1.43 ms |
| diagnostic max without single slowest frame | 1.31 ms |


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


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.43 ms | on_target | 661.00 us | 475.00 us | 295.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 20 | 1.31 ms | on_target | 285.00 us | 547.00 us | 478.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 38 | 1.27 ms | on_target | 242.00 us | 632.00 us | 397.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 3 | 1.24 ms | on_target | 262.00 us | 406.00 us | 571.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 5 | 1.12 ms | on_target | 257.00 us | 535.00 us | 330.00 us | 2901 | 9 | 9 | 23413 | 2 | 0 | 18001 |
| 49 | 1.10 ms | on_target | 257.00 us | 480.00 us | 361.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 27 | 1.08 ms | on_target | 244.00 us | 499.00 us | 340.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 161 | 1.06 ms | on_target | 245.00 us | 412.00 us | 402.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 110 | 1.05 ms | on_target | 273.00 us | 562.00 us | 213.00 us | 5125 | 6 | 6 | 16649 | 2 | 1 | 19721 |
| 121 | 1.05 ms | on_target | 247.00 us | 458.00 us | 344.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 16 | 1.04 ms | on_target | 372.00 us | 464.00 us | 203.00 us | 3090 | 8 | 8 | 17698 | 0 | 0 | 16747 |
| 169 | 1.03 ms | on_target | 241.00 us | 484.00 us | 303.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 28 | 1.02 ms | on_target | 240.00 us | 530.00 us | 247.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 13 | 1.01 ms | on_target | 250.00 us | 390.00 us | 370.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 124 | 1.01 ms | on_target | 244.00 us | 479.00 us | 284.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 199 | 1.01 ms | on_target | 243.00 us | 366.00 us | 398.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 117 | 1.00 ms | on_target | 244.00 us | 424.00 us | 335.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 50 | 1.00 ms | on_target | 313.00 us | 518.00 us | 171.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 160 | 998.00 us | on_target | 244.00 us | 421.00 us | 332.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 153 | 990.00 us | on_target | 243.00 us | 437.00 us | 310.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.43 ms | on_target | 661.00 us | 475.00 us | 295.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 103 | 962.00 us | on_target | 373.00 us | 370.00 us | 218.00 us | 3525 | 8 | 8 | 21622 | 3 | 2 | 14604 |
| 16 | 1.04 ms | on_target | 372.00 us | 464.00 us | 203.00 us | 3090 | 8 | 8 | 17698 | 0 | 0 | 16747 |
| 6 | 988.00 us | on_target | 318.00 us | 488.00 us | 181.00 us | 2692 | 5 | 5 | 16160 | 1 | 0 | 16975 |
| 50 | 1.00 ms | on_target | 313.00 us | 518.00 us | 171.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 20 | 1.31 ms | on_target | 285.00 us | 547.00 us | 478.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 110 | 1.05 ms | on_target | 273.00 us | 562.00 us | 213.00 us | 5125 | 6 | 6 | 16649 | 2 | 1 | 19721 |
| 3 | 1.24 ms | on_target | 262.00 us | 406.00 us | 571.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 14 | 910.00 us | on_target | 262.00 us | 380.00 us | 268.00 us | 2919 | 9 | 9 | 26186 | 1 | 0 | 16538 |
| 54 | 953.00 us | on_target | 260.00 us | 482.00 us | 210.00 us | 5330 | 7 | 7 | 17320 | 0 | 0 | 19816 |
| 140 | 847.00 us | on_target | 259.00 us | 468.00 us | 119.00 us | 5605 | 4 | 4 | 11681 | 1 | 1 | 18954 |
| 4 | 864.00 us | on_target | 258.00 us | 406.00 us | 198.00 us | 2664 | 8 | 8 | 15958 | 2 | 0 | 17673 |
| 145 | 917.00 us | on_target | 258.00 us | 403.00 us | 254.00 us | 4071 | 10 | 10 | 27124 | 4 | 2 | 15901 |
| 5 | 1.12 ms | on_target | 257.00 us | 535.00 us | 330.00 us | 2901 | 9 | 9 | 23413 | 2 | 0 | 18001 |
| 49 | 1.10 ms | on_target | 257.00 us | 480.00 us | 361.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 11 | 943.00 us | on_target | 256.00 us | 406.00 us | 280.00 us | 3123 | 9 | 9 | 25207 | 2 | 1 | 17709 |
| 51 | 942.00 us | on_target | 256.00 us | 469.00 us | 215.00 us | 5086 | 8 | 8 | 18143 | 2 | 0 | 20016 |
| 106 | 844.00 us | on_target | 256.00 us | 390.00 us | 197.00 us | 3997 | 8 | 8 | 20583 | 4 | 0 | 15893 |
| 107 | 791.00 us | on_target | 256.00 us | 435.00 us | 99.00 us | 3742 | 3 | 3 | 9519 | 1 | 1 | 15932 |
| 150 | 938.00 us | on_target | 256.00 us | 362.00 us | 319.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.27 ms | on_target | 242.00 us | 632.00 us | 397.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 110 | 1.05 ms | on_target | 273.00 us | 562.00 us | 213.00 us | 5125 | 6 | 6 | 16649 | 2 | 1 | 19721 |
| 20 | 1.31 ms | on_target | 285.00 us | 547.00 us | 478.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 39 | 925.00 us | on_target | 245.00 us | 540.00 us | 139.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 31 | 967.00 us | on_target | 250.00 us | 537.00 us | 179.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 5 | 1.12 ms | on_target | 257.00 us | 535.00 us | 330.00 us | 2901 | 9 | 9 | 23413 | 2 | 0 | 18001 |
| 28 | 1.02 ms | on_target | 240.00 us | 530.00 us | 247.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 973.00 us | on_target | 243.00 us | 520.00 us | 209.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 917.00 us | on_target | 243.00 us | 518.00 us | 155.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 50 | 1.00 ms | on_target | 313.00 us | 518.00 us | 171.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 40 | 942.00 us | on_target | 245.00 us | 508.00 us | 188.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 30 | 980.00 us | on_target | 245.00 us | 502.00 us | 232.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 32 | 844.00 us | on_target | 239.00 us | 500.00 us | 105.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 27 | 1.08 ms | on_target | 244.00 us | 499.00 us | 340.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 53 | 962.00 us | on_target | 253.00 us | 499.00 us | 209.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 |
| 35 | 941.00 us | on_target | 241.00 us | 496.00 us | 204.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 36 | 982.00 us | on_target | 246.00 us | 489.00 us | 246.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 6 | 988.00 us | on_target | 318.00 us | 488.00 us | 181.00 us | 2692 | 5 | 5 | 16160 | 1 | 0 | 16975 |
| 33 | 903.00 us | on_target | 244.00 us | 485.00 us | 173.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 123 | 909.00 us | on_target | 240.00 us | 485.00 us | 183.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.24 ms | on_target | 262.00 us | 406.00 us | 571.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 20 | 1.31 ms | on_target | 285.00 us | 547.00 us | 478.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 161 | 1.06 ms | on_target | 245.00 us | 412.00 us | 402.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 199 | 1.01 ms | on_target | 243.00 us | 366.00 us | 398.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 38 | 1.27 ms | on_target | 242.00 us | 632.00 us | 397.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 13 | 1.01 ms | on_target | 250.00 us | 390.00 us | 370.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 49 | 1.10 ms | on_target | 257.00 us | 480.00 us | 361.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 121 | 1.05 ms | on_target | 247.00 us | 458.00 us | 344.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 27 | 1.08 ms | on_target | 244.00 us | 499.00 us | 340.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 117 | 1.00 ms | on_target | 244.00 us | 424.00 us | 335.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 160 | 998.00 us | on_target | 244.00 us | 421.00 us | 332.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 5 | 1.12 ms | on_target | 257.00 us | 535.00 us | 330.00 us | 2901 | 9 | 9 | 23413 | 2 | 0 | 18001 |
| 150 | 938.00 us | on_target | 256.00 us | 362.00 us | 319.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 153 | 990.00 us | on_target | 243.00 us | 437.00 us | 310.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 163 | 949.00 us | on_target | 244.00 us | 396.00 us | 308.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 |
| 9 | 952.00 us | on_target | 251.00 us | 395.00 us | 305.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |
| 169 | 1.03 ms | on_target | 241.00 us | 484.00 us | 303.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 77 | 902.00 us | on_target | 243.00 us | 358.00 us | 301.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 |
| 70 | 953.00 us | on_target | 242.00 us | 413.00 us | 297.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 |
| 0 | 1.43 ms | on_target | 661.00 us | 475.00 us | 295.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.05 ms | on_target | 247.00 us | 458.00 us | 344.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 3 | 1.24 ms | on_target | 262.00 us | 406.00 us | 571.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 117 | 1.00 ms | on_target | 244.00 us | 424.00 us | 335.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 1.01 ms | on_target | 244.00 us | 479.00 us | 284.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 130 | 903.00 us | on_target | 244.00 us | 378.00 us | 280.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 126 | 906.00 us | on_target | 241.00 us | 413.00 us | 251.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 |
| 116 | 982.00 us | on_target | 249.00 us | 441.00 us | 292.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 161 | 1.06 ms | on_target | 245.00 us | 412.00 us | 402.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 131 | 855.00 us | on_target | 253.00 us | 366.00 us | 235.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 |
| 199 | 1.01 ms | on_target | 243.00 us | 366.00 us | 398.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 160 | 998.00 us | on_target | 244.00 us | 421.00 us | 332.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 13 | 1.01 ms | on_target | 250.00 us | 390.00 us | 370.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 157 | 938.00 us | on_target | 246.00 us | 397.00 us | 294.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 20 | 1.31 ms | on_target | 285.00 us | 547.00 us | 478.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 1.10 ms | on_target | 257.00 us | 480.00 us | 361.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 38 | 1.27 ms | on_target | 242.00 us | 632.00 us | 397.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 7 | 929.00 us | on_target | 250.00 us | 388.00 us | 290.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 |
| 150 | 938.00 us | on_target | 256.00 us | 362.00 us | 319.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 176 | 839.00 us | on_target | 240.00 us | 370.00 us | 228.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 |
| 169 | 1.03 ms | on_target | 241.00 us | 484.00 us | 303.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.27 ms | on_target | 242.00 us | 632.00 us | 397.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 925.00 us | on_target | 245.00 us | 540.00 us | 139.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.02 ms | on_target | 240.00 us | 530.00 us | 247.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 29 | 917.00 us | on_target | 243.00 us | 518.00 us | 155.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 37 | 973.00 us | on_target | 243.00 us | 520.00 us | 209.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 31 | 967.00 us | on_target | 250.00 us | 537.00 us | 179.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 169 | 1.03 ms | on_target | 241.00 us | 484.00 us | 303.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 30 | 980.00 us | on_target | 245.00 us | 502.00 us | 232.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 40 | 942.00 us | on_target | 245.00 us | 508.00 us | 188.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 1.01 ms | on_target | 244.00 us | 479.00 us | 284.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 168 | 985.00 us | on_target | 243.00 us | 467.00 us | 274.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 32 | 844.00 us | on_target | 239.00 us | 500.00 us | 105.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 123 | 909.00 us | on_target | 240.00 us | 485.00 us | 183.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 170 | 906.00 us | on_target | 247.00 us | 461.00 us | 197.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 27 | 1.08 ms | on_target | 244.00 us | 499.00 us | 340.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 36 | 982.00 us | on_target | 246.00 us | 489.00 us | 246.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 171 | 969.00 us | on_target | 243.00 us | 453.00 us | 272.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 120 | 903.00 us | on_target | 238.00 us | 471.00 us | 192.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 35 | 941.00 us | on_target | 241.00 us | 496.00 us | 204.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 33 | 903.00 us | on_target | 244.00 us | 485.00 us | 173.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.27 ms | on_target | 242.00 us | 632.00 us | 397.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 925.00 us | on_target | 245.00 us | 540.00 us | 139.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.02 ms | on_target | 240.00 us | 530.00 us | 247.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 973.00 us | on_target | 243.00 us | 520.00 us | 209.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 917.00 us | on_target | 243.00 us | 518.00 us | 155.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 967.00 us | on_target | 250.00 us | 537.00 us | 179.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 980.00 us | on_target | 245.00 us | 502.00 us | 232.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 1.08 ms | on_target | 244.00 us | 499.00 us | 340.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 35 | 941.00 us | on_target | 241.00 us | 496.00 us | 204.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 32 | 844.00 us | on_target | 239.00 us | 500.00 us | 105.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 36 | 982.00 us | on_target | 246.00 us | 489.00 us | 246.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 34 | 988.00 us | on_target | 240.00 us | 482.00 us | 266.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 33 | 903.00 us | on_target | 244.00 us | 485.00 us | 173.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 40 | 942.00 us | on_target | 245.00 us | 508.00 us | 188.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 1.01 ms | on_target | 244.00 us | 479.00 us | 284.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 169 | 1.03 ms | on_target | 241.00 us | 484.00 us | 303.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 909.00 us | on_target | 240.00 us | 485.00 us | 183.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 50 | 1.00 ms | on_target | 313.00 us | 518.00 us | 171.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 120 | 903.00 us | on_target | 238.00 us | 471.00 us | 192.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 111 | 884.00 us | on_target | 239.00 us | 450.00 us | 194.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
