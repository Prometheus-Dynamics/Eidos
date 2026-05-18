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
| estimated_total | 873.62 us | 868.39 us | 1.07 ms | 1.43 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 245.50 us | 239.65 us | 288.00 us | 637.65 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 412.89 us | 406.99 us | 513.48 us | 644.57 us |
| run_length_ccl_scan | 397.36 us | 391.66 us | 491.38 us | 613.81 us |
| run_length_ccl_finalize | 15.20 us | 15.16 us | 20.30 us | 30.25 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 15.20 us | 15.16 us | 20.30 us | 30.25 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 215.23 us | 207.94 us | 370.04 us | 604.56 us |
| roi_decode | 3.48 us | 3.19 us | 6.67 us | 11.14 us |
| roi_prefilter_candidate_decode_total | 218.84 us | 211.10 us | 374.30 us | 607.85 us |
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
| > 2.50 ms | 0 |
| > 3.00 ms | 0 |
| > 3.50 ms | 0 |
| > 4.00 ms | 0 |
| real max | 1.43 ms |
| diagnostic max without single slowest frame | 1.32 ms |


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
| 0 | 1.43 ms | on_target | 637.00 us | 466.00 us | 324.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 38 | 1.32 ms | on_target | 244.00 us | 644.00 us | 428.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 3 | 1.24 ms | on_target | 247.00 us | 392.00 us | 604.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 124 | 1.22 ms | on_target | 301.00 us | 583.00 us | 339.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 9 | 1.21 ms | on_target | 247.00 us | 540.00 us | 423.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |
| 19 | 1.20 ms | on_target | 293.00 us | 538.00 us | 370.00 us | 4210 | 9 | 9 | 26825 | 2 | 1 | 19270 |
| 27 | 1.09 ms | on_target | 234.00 us | 496.00 us | 361.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 161 | 1.07 ms | on_target | 242.00 us | 409.00 us | 423.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 49 | 1.07 ms | on_target | 245.00 us | 460.00 us | 365.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 121 | 1.07 ms | on_target | 238.00 us | 459.00 us | 371.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 169 | 1.04 ms | on_target | 239.00 us | 477.00 us | 323.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 34 | 1.04 ms | on_target | 245.00 us | 503.00 us | 289.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 20 | 1.03 ms | on_target | 228.00 us | 422.00 us | 383.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 117 | 1.03 ms | on_target | 238.00 us | 424.00 us | 371.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 36 | 1.03 ms | on_target | 247.00 us | 511.00 us | 273.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 45 | 1.03 ms | on_target | 246.00 us | 473.00 us | 308.00 us | 4728 | 11 | 11 | 24303 | 3 | 1 | 19890 |
| 199 | 1.02 ms | on_target | 238.00 us | 369.00 us | 413.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 28 | 1.02 ms | on_target | 234.00 us | 524.00 us | 260.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 1.01 ms | on_target | 251.00 us | 543.00 us | 221.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 153 | 1.00 ms | on_target | 238.00 us | 431.00 us | 331.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.43 ms | on_target | 637.00 us | 466.00 us | 324.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 189 | 924.00 us | on_target | 302.00 us | 474.00 us | 146.00 us | 3553 | 4 | 4 | 17083 | 2 | 2 | 15741 |
| 124 | 1.22 ms | on_target | 301.00 us | 583.00 us | 339.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 84 | 891.00 us | on_target | 300.00 us | 423.00 us | 168.00 us | 3447 | 6 | 6 | 12975 | 2 | 2 | 13697 |
| 139 | 941.00 us | on_target | 299.00 us | 522.00 us | 118.00 us | 5458 | 5 | 5 | 13406 | 3 | 1 | 18738 |
| 125 | 882.00 us | on_target | 297.00 us | 424.00 us | 159.00 us | 4891 | 7 | 7 | 16518 | 4 | 0 | 18036 |
| 85 | 809.00 us | on_target | 295.00 us | 411.00 us | 102.00 us | 3379 | 4 | 4 | 9494 | 2 | 2 | 13842 |
| 191 | 943.00 us | on_target | 294.00 us | 363.00 us | 285.00 us | 3270 | 7 | 7 | 26530 | 2 | 2 | 15570 |
| 19 | 1.20 ms | on_target | 293.00 us | 538.00 us | 370.00 us | 4210 | 9 | 9 | 26825 | 2 | 1 | 19270 |
| 137 | 968.00 us | on_target | 288.00 us | 473.00 us | 206.00 us | 3830 | 6 | 6 | 18881 | 2 | 2 | 15809 |
| 136 | 729.00 us | on_target | 259.00 us | 316.00 us | 153.00 us | 2593 | 6 | 6 | 15262 | 3 | 2 | 13254 |
| 190 | 889.00 us | on_target | 254.00 us | 441.00 us | 193.00 us | 3520 | 5 | 5 | 16176 | 2 | 2 | 15737 |
| 46 | 895.00 us | on_target | 253.00 us | 443.00 us | 198.00 us | 4640 | 7 | 7 | 16349 | 2 | 0 | 19906 |
| 5 | 912.00 us | on_target | 252.00 us | 397.00 us | 263.00 us | 2901 | 9 | 9 | 23413 | 2 | 0 | 18001 |
| 35 | 985.00 us | on_target | 252.00 us | 509.00 us | 223.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 102 | 671.00 us | on_target | 252.00 us | 346.00 us | 73.00 us | 3167 | 3 | 3 | 8758 | 2 | 2 | 14286 |
| 195 | 895.00 us | on_target | 252.00 us | 414.00 us | 229.00 us | 4303 | 8 | 8 | 23796 | 3 | 2 | 17697 |
| 37 | 1.01 ms | on_target | 251.00 us | 543.00 us | 221.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 39 | 944.00 us | on_target | 251.00 us | 549.00 us | 143.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 104 | 787.00 us | on_target | 251.00 us | 361.00 us | 175.00 us | 3583 | 6 | 6 | 16331 | 3 | 1 | 14762 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 244.00 us | 644.00 us | 428.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 124 | 1.22 ms | on_target | 301.00 us | 583.00 us | 339.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 39 | 944.00 us | on_target | 251.00 us | 549.00 us | 143.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 37 | 1.01 ms | on_target | 251.00 us | 543.00 us | 221.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 9 | 1.21 ms | on_target | 247.00 us | 540.00 us | 423.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |
| 19 | 1.20 ms | on_target | 293.00 us | 538.00 us | 370.00 us | 4210 | 9 | 9 | 26825 | 2 | 1 | 19270 |
| 28 | 1.02 ms | on_target | 234.00 us | 524.00 us | 260.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 139 | 941.00 us | on_target | 299.00 us | 522.00 us | 118.00 us | 5458 | 5 | 5 | 13406 | 3 | 1 | 18738 |
| 40 | 970.00 us | on_target | 245.00 us | 514.00 us | 210.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 31 | 937.00 us | on_target | 237.00 us | 513.00 us | 187.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 36 | 1.03 ms | on_target | 247.00 us | 511.00 us | 273.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 35 | 985.00 us | on_target | 252.00 us | 509.00 us | 223.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 29 | 905.00 us | on_target | 234.00 us | 508.00 us | 163.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 32 | 869.00 us | on_target | 249.00 us | 506.00 us | 113.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 34 | 1.04 ms | on_target | 245.00 us | 503.00 us | 289.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 30 | 983.00 us | on_target | 236.00 us | 502.00 us | 244.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 33 | 935.00 us | on_target | 244.00 us | 497.00 us | 193.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 27 | 1.09 ms | on_target | 234.00 us | 496.00 us | 361.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 41 | 847.00 us | on_target | 246.00 us | 484.00 us | 116.00 us | 5428 | 5 | 5 | 8385 | 0 | 0 | 20105 |
| 169 | 1.04 ms | on_target | 239.00 us | 477.00 us | 323.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.24 ms | on_target | 247.00 us | 392.00 us | 604.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 38 | 1.32 ms | on_target | 244.00 us | 644.00 us | 428.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 9 | 1.21 ms | on_target | 247.00 us | 540.00 us | 423.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |
| 161 | 1.07 ms | on_target | 242.00 us | 409.00 us | 423.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 199 | 1.02 ms | on_target | 238.00 us | 369.00 us | 413.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 13 | 990.00 us | on_target | 234.00 us | 366.00 us | 388.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 20 | 1.03 ms | on_target | 228.00 us | 422.00 us | 383.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 117 | 1.03 ms | on_target | 238.00 us | 424.00 us | 371.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 121 | 1.07 ms | on_target | 238.00 us | 459.00 us | 371.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 19 | 1.20 ms | on_target | 293.00 us | 538.00 us | 370.00 us | 4210 | 9 | 9 | 26825 | 2 | 1 | 19270 |
| 49 | 1.07 ms | on_target | 245.00 us | 460.00 us | 365.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 27 | 1.09 ms | on_target | 234.00 us | 496.00 us | 361.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 160 | 1.00 ms | on_target | 237.00 us | 419.00 us | 346.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 150 | 956.00 us | on_target | 242.00 us | 370.00 us | 343.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 124 | 1.22 ms | on_target | 301.00 us | 583.00 us | 339.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 153 | 1.00 ms | on_target | 238.00 us | 431.00 us | 331.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 0 | 1.43 ms | on_target | 637.00 us | 466.00 us | 324.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 169 | 1.04 ms | on_target | 239.00 us | 477.00 us | 323.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 77 | 912.00 us | on_target | 240.00 us | 349.00 us | 322.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 |
| 163 | 957.00 us | on_target | 239.00 us | 394.00 us | 322.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.07 ms | on_target | 238.00 us | 459.00 us | 371.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 3 | 1.24 ms | on_target | 247.00 us | 392.00 us | 604.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 117 | 1.03 ms | on_target | 238.00 us | 424.00 us | 371.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 1.22 ms | on_target | 301.00 us | 583.00 us | 339.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 130 | 920.00 us | on_target | 241.00 us | 381.00 us | 296.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 126 | 921.00 us | on_target | 239.00 us | 406.00 us | 275.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 |
| 116 | 990.00 us | on_target | 243.00 us | 431.00 us | 315.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 161 | 1.07 ms | on_target | 242.00 us | 409.00 us | 423.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 131 | 855.00 us | on_target | 238.00 us | 361.00 us | 256.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 |
| 199 | 1.02 ms | on_target | 238.00 us | 369.00 us | 413.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 160 | 1.00 ms | on_target | 237.00 us | 419.00 us | 346.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 13 | 990.00 us | on_target | 234.00 us | 366.00 us | 388.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 157 | 948.00 us | on_target | 237.00 us | 397.00 us | 312.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 20 | 1.03 ms | on_target | 228.00 us | 422.00 us | 383.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 1.07 ms | on_target | 245.00 us | 460.00 us | 365.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 38 | 1.32 ms | on_target | 244.00 us | 644.00 us | 428.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 7 | 937.00 us | on_target | 246.00 us | 382.00 us | 309.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 |
| 150 | 956.00 us | on_target | 242.00 us | 370.00 us | 343.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 176 | 847.00 us | on_target | 236.00 us | 363.00 us | 247.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 |
| 169 | 1.04 ms | on_target | 239.00 us | 477.00 us | 323.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 244.00 us | 644.00 us | 428.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 944.00 us | on_target | 251.00 us | 549.00 us | 143.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.02 ms | on_target | 234.00 us | 524.00 us | 260.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 29 | 905.00 us | on_target | 234.00 us | 508.00 us | 163.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 37 | 1.01 ms | on_target | 251.00 us | 543.00 us | 221.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 31 | 937.00 us | on_target | 237.00 us | 513.00 us | 187.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 169 | 1.04 ms | on_target | 239.00 us | 477.00 us | 323.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 30 | 983.00 us | on_target | 236.00 us | 502.00 us | 244.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 40 | 970.00 us | on_target | 245.00 us | 514.00 us | 210.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 1.22 ms | on_target | 301.00 us | 583.00 us | 339.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 168 | 990.00 us | on_target | 242.00 us | 465.00 us | 282.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 32 | 869.00 us | on_target | 249.00 us | 506.00 us | 113.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 123 | 910.00 us | on_target | 244.00 us | 472.00 us | 194.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 170 | 921.00 us | on_target | 242.00 us | 470.00 us | 208.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 27 | 1.09 ms | on_target | 234.00 us | 496.00 us | 361.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 36 | 1.03 ms | on_target | 247.00 us | 511.00 us | 273.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 171 | 973.00 us | on_target | 243.00 us | 450.00 us | 279.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 120 | 914.00 us | on_target | 239.00 us | 471.00 us | 203.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 35 | 985.00 us | on_target | 252.00 us | 509.00 us | 223.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 33 | 935.00 us | on_target | 244.00 us | 497.00 us | 193.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 244.00 us | 644.00 us | 428.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 944.00 us | on_target | 251.00 us | 549.00 us | 143.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.02 ms | on_target | 234.00 us | 524.00 us | 260.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 1.01 ms | on_target | 251.00 us | 543.00 us | 221.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 905.00 us | on_target | 234.00 us | 508.00 us | 163.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 937.00 us | on_target | 237.00 us | 513.00 us | 187.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 983.00 us | on_target | 236.00 us | 502.00 us | 244.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 1.09 ms | on_target | 234.00 us | 496.00 us | 361.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 35 | 985.00 us | on_target | 252.00 us | 509.00 us | 223.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 32 | 869.00 us | on_target | 249.00 us | 506.00 us | 113.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 36 | 1.03 ms | on_target | 247.00 us | 511.00 us | 273.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 34 | 1.04 ms | on_target | 245.00 us | 503.00 us | 289.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 33 | 935.00 us | on_target | 244.00 us | 497.00 us | 193.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 40 | 970.00 us | on_target | 245.00 us | 514.00 us | 210.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 1.22 ms | on_target | 301.00 us | 583.00 us | 339.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 169 | 1.04 ms | on_target | 239.00 us | 477.00 us | 323.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 910.00 us | on_target | 244.00 us | 472.00 us | 194.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 50 | 883.00 us | on_target | 239.00 us | 466.00 us | 176.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 120 | 914.00 us | on_target | 239.00 us | 471.00 us | 203.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 111 | 902.00 us | on_target | 239.00 us | 460.00 us | 202.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
