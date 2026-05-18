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
| estimated_total | 875.82 us | 856.32 us | 1.09 ms | 1.36 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 247.35 us | 244.77 us | 263.48 us | 601.60 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 416.38 us | 405.51 us | 521.54 us | 643.75 us |
| run_length_ccl_scan | 401.18 us | 391.12 us | 500.98 us | 619.24 us |
| run_length_ccl_finalize | 14.81 us | 14.32 us | 20.42 us | 28.49 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 14.81 us | 14.32 us | 20.42 us | 28.49 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 212.09 us | 206.79 us | 366.51 us | 566.42 us |
| roi_decode | 3.68 us | 3.30 us | 7.10 us | 16.53 us |
| roi_prefilter_candidate_decode_total | 215.92 us | 212.54 us | 369.63 us | 569.83 us |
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
| real max | 1.36 ms |
| diagnostic max without single slowest frame | 1.30 ms |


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
| 0 | 1.36 ms | on_target | 601.00 us | 459.00 us | 298.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 38 | 1.30 ms | on_target | 245.00 us | 643.00 us | 415.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 3 | 1.20 ms | on_target | 248.00 us | 388.00 us | 566.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 159 | 1.15 ms | on_target | 312.00 us | 509.00 us | 325.00 us | 4643 | 12 | 12 | 26828 | 5 | 0 | 17262 |
| 27 | 1.13 ms | on_target | 243.00 us | 516.00 us | 366.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 55 | 1.11 ms | on_target | 245.00 us | 549.00 us | 316.00 us | 5482 | 9 | 9 | 18187 | 2 | 1 | 19908 |
| 49 | 1.10 ms | on_target | 247.00 us | 483.00 us | 369.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 48 | 1.09 ms | on_target | 314.00 us | 541.00 us | 237.00 us | 5097 | 8 | 8 | 18476 | 2 | 1 | 20139 |
| 56 | 1.09 ms | on_target | 246.00 us | 466.00 us | 377.00 us | 5157 | 10 | 10 | 20519 | 1 | 0 | 19243 |
| 161 | 1.09 ms | on_target | 253.00 us | 421.00 us | 416.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 121 | 1.08 ms | on_target | 248.00 us | 468.00 us | 366.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 20 | 1.08 ms | on_target | 242.00 us | 442.00 us | 395.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 28 | 1.05 ms | on_target | 244.00 us | 543.00 us | 262.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 42 | 1.04 ms | on_target | 250.00 us | 535.00 us | 258.00 us | 4747 | 7 | 7 | 14681 | 0 | 0 | 19010 |
| 106 | 1.04 ms | on_target | 244.00 us | 517.00 us | 279.00 us | 3997 | 8 | 8 | 20583 | 4 | 0 | 15893 |
| 34 | 1.03 ms | on_target | 244.00 us | 507.00 us | 278.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 169 | 1.03 ms | on_target | 242.00 us | 475.00 us | 311.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 124 | 1.03 ms | on_target | 248.00 us | 488.00 us | 291.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 45 | 1.02 ms | on_target | 261.00 us | 460.00 us | 302.00 us | 4728 | 11 | 11 | 24303 | 3 | 1 | 19890 |
| 153 | 1.02 ms | on_target | 243.00 us | 441.00 us | 333.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.36 ms | on_target | 601.00 us | 459.00 us | 298.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 142 | 962.00 us | on_target | 357.00 us | 441.00 us | 162.00 us | 4494 | 6 | 6 | 17464 | 2 | 2 | 16394 |
| 48 | 1.09 ms | on_target | 314.00 us | 541.00 us | 237.00 us | 5097 | 8 | 8 | 18476 | 2 | 1 | 20139 |
| 159 | 1.15 ms | on_target | 312.00 us | 509.00 us | 325.00 us | 4643 | 12 | 12 | 26828 | 5 | 0 | 17262 |
| 57 | 930.00 us | on_target | 293.00 us | 436.00 us | 200.00 us | 4514 | 7 | 7 | 16769 | 2 | 1 | 17871 |
| 46 | 981.00 us | on_target | 285.00 us | 489.00 us | 206.00 us | 4640 | 7 | 7 | 16349 | 2 | 0 | 19906 |
| 86 | 861.00 us | on_target | 274.00 us | 344.00 us | 243.00 us | 3141 | 10 | 10 | 21648 | 3 | 1 | 13689 |
| 107 | 750.00 us | on_target | 272.00 us | 383.00 us | 94.00 us | 3742 | 3 | 3 | 9519 | 1 | 1 | 15932 |
| 47 | 959.00 us | on_target | 268.00 us | 457.00 us | 233.00 us | 4780 | 8 | 8 | 20622 | 2 | 1 | 19770 |
| 2 | 824.00 us | on_target | 263.00 us | 400.00 us | 160.00 us | 2968 | 6 | 6 | 12247 | 2 | 0 | 18127 |
| 45 | 1.02 ms | on_target | 261.00 us | 460.00 us | 302.00 us | 4728 | 11 | 11 | 24303 | 3 | 1 | 19890 |
| 39 | 954.00 us | on_target | 260.00 us | 549.00 us | 144.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 87 | 715.00 us | on_target | 257.00 us | 329.00 us | 128.00 us | 3023 | 5 | 5 | 11522 | 1 | 1 | 13505 |
| 95 | 869.00 us | on_target | 254.00 us | 404.00 us | 209.00 us | 4777 | 9 | 9 | 20419 | 3 | 2 | 16662 |
| 74 | 892.00 us | on_target | 253.00 us | 368.00 us | 270.00 us | 3538 | 10 | 9 | 22669 | 2 | 0 | 14928 |
| 78 | 803.00 us | on_target | 253.00 us | 376.00 us | 173.00 us | 3990 | 7 | 7 | 16200 | 2 | 1 | 15185 |
| 161 | 1.09 ms | on_target | 253.00 us | 421.00 us | 416.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 9 | 951.00 us | on_target | 252.00 us | 391.00 us | 307.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |
| 73 | 743.00 us | on_target | 252.00 us | 373.00 us | 118.00 us | 3700 | 5 | 5 | 10203 | 1 | 0 | 15085 |
| 84 | 732.00 us | on_target | 252.00 us | 344.00 us | 135.00 us | 3447 | 6 | 6 | 12975 | 2 | 2 | 13697 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.30 ms | on_target | 245.00 us | 643.00 us | 415.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 954.00 us | on_target | 260.00 us | 549.00 us | 144.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 55 | 1.11 ms | on_target | 245.00 us | 549.00 us | 316.00 us | 5482 | 9 | 9 | 18187 | 2 | 1 | 19908 |
| 28 | 1.05 ms | on_target | 244.00 us | 543.00 us | 262.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 48 | 1.09 ms | on_target | 314.00 us | 541.00 us | 237.00 us | 5097 | 8 | 8 | 18476 | 2 | 1 | 20139 |
| 42 | 1.04 ms | on_target | 250.00 us | 535.00 us | 258.00 us | 4747 | 7 | 7 | 14681 | 0 | 0 | 19010 |
| 37 | 997.00 us | on_target | 250.00 us | 532.00 us | 215.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 936.00 us | on_target | 243.00 us | 526.00 us | 165.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 956.00 us | on_target | 246.00 us | 526.00 us | 183.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 1.01 ms | on_target | 242.00 us | 521.00 us | 247.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 106 | 1.04 ms | on_target | 244.00 us | 517.00 us | 279.00 us | 3997 | 8 | 8 | 20583 | 4 | 0 | 15893 |
| 27 | 1.13 ms | on_target | 243.00 us | 516.00 us | 366.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 40 | 961.00 us | on_target | 247.00 us | 516.00 us | 198.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 32 | 869.00 us | on_target | 244.00 us | 510.00 us | 114.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 159 | 1.15 ms | on_target | 312.00 us | 509.00 us | 325.00 us | 4643 | 12 | 12 | 26828 | 5 | 0 | 17262 |
| 34 | 1.03 ms | on_target | 244.00 us | 507.00 us | 278.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 35 | 971.00 us | on_target | 245.00 us | 506.00 us | 220.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 36 | 1.01 ms | on_target | 245.00 us | 506.00 us | 261.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 33 | 933.00 us | on_target | 246.00 us | 502.00 us | 185.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 46 | 981.00 us | on_target | 285.00 us | 489.00 us | 206.00 us | 4640 | 7 | 7 | 16349 | 2 | 0 | 19906 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.20 ms | on_target | 248.00 us | 388.00 us | 566.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 161 | 1.09 ms | on_target | 253.00 us | 421.00 us | 416.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 38 | 1.30 ms | on_target | 245.00 us | 643.00 us | 415.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 20 | 1.08 ms | on_target | 242.00 us | 442.00 us | 395.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 199 | 994.00 us | on_target | 239.00 us | 359.00 us | 395.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 13 | 1.01 ms | on_target | 247.00 us | 379.00 us | 381.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 56 | 1.09 ms | on_target | 246.00 us | 466.00 us | 377.00 us | 5157 | 10 | 10 | 20519 | 1 | 0 | 19243 |
| 49 | 1.10 ms | on_target | 247.00 us | 483.00 us | 369.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 27 | 1.13 ms | on_target | 243.00 us | 516.00 us | 366.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 121 | 1.08 ms | on_target | 248.00 us | 468.00 us | 366.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 160 | 1.02 ms | on_target | 235.00 us | 425.00 us | 356.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 77 | 965.00 us | on_target | 246.00 us | 367.00 us | 351.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 |
| 117 | 990.00 us | on_target | 234.00 us | 414.00 us | 340.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 150 | 926.00 us | on_target | 236.00 us | 352.00 us | 338.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 153 | 1.02 ms | on_target | 243.00 us | 441.00 us | 333.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 159 | 1.15 ms | on_target | 312.00 us | 509.00 us | 325.00 us | 4643 | 12 | 12 | 26828 | 5 | 0 | 17262 |
| 55 | 1.11 ms | on_target | 245.00 us | 549.00 us | 316.00 us | 5482 | 9 | 9 | 18187 | 2 | 1 | 19908 |
| 70 | 986.00 us | on_target | 251.00 us | 418.00 us | 316.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 |
| 116 | 1.00 ms | on_target | 241.00 us | 446.00 us | 312.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 169 | 1.03 ms | on_target | 242.00 us | 475.00 us | 311.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.08 ms | on_target | 248.00 us | 468.00 us | 366.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 3 | 1.20 ms | on_target | 248.00 us | 388.00 us | 566.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 117 | 990.00 us | on_target | 234.00 us | 414.00 us | 340.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 1.03 ms | on_target | 248.00 us | 488.00 us | 291.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 130 | 922.00 us | on_target | 240.00 us | 390.00 us | 291.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 126 | 896.00 us | on_target | 234.00 us | 406.00 us | 255.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 |
| 116 | 1.00 ms | on_target | 241.00 us | 446.00 us | 312.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 161 | 1.09 ms | on_target | 253.00 us | 421.00 us | 416.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 131 | 852.00 us | on_target | 244.00 us | 365.00 us | 242.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 |
| 199 | 994.00 us | on_target | 239.00 us | 359.00 us | 395.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 160 | 1.02 ms | on_target | 235.00 us | 425.00 us | 356.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 13 | 1.01 ms | on_target | 247.00 us | 379.00 us | 381.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 157 | 943.00 us | on_target | 243.00 us | 397.00 us | 303.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 20 | 1.08 ms | on_target | 242.00 us | 442.00 us | 395.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 1.10 ms | on_target | 247.00 us | 483.00 us | 369.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 38 | 1.30 ms | on_target | 245.00 us | 643.00 us | 415.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 7 | 912.00 us | on_target | 242.00 us | 374.00 us | 295.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 |
| 150 | 926.00 us | on_target | 236.00 us | 352.00 us | 338.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 176 | 847.00 us | on_target | 243.00 us | 370.00 us | 233.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 |
| 169 | 1.03 ms | on_target | 242.00 us | 475.00 us | 311.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.30 ms | on_target | 245.00 us | 643.00 us | 415.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 954.00 us | on_target | 260.00 us | 549.00 us | 144.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.05 ms | on_target | 244.00 us | 543.00 us | 262.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 29 | 936.00 us | on_target | 243.00 us | 526.00 us | 165.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 37 | 997.00 us | on_target | 250.00 us | 532.00 us | 215.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 31 | 956.00 us | on_target | 246.00 us | 526.00 us | 183.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 169 | 1.03 ms | on_target | 242.00 us | 475.00 us | 311.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 30 | 1.01 ms | on_target | 242.00 us | 521.00 us | 247.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 40 | 961.00 us | on_target | 247.00 us | 516.00 us | 198.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 1.03 ms | on_target | 248.00 us | 488.00 us | 291.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 168 | 997.00 us | on_target | 246.00 us | 471.00 us | 278.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 32 | 869.00 us | on_target | 244.00 us | 510.00 us | 114.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 123 | 921.00 us | on_target | 243.00 us | 486.00 us | 191.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 170 | 892.00 us | on_target | 235.00 us | 456.00 us | 199.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 27 | 1.13 ms | on_target | 243.00 us | 516.00 us | 366.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 36 | 1.01 ms | on_target | 245.00 us | 506.00 us | 261.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 171 | 952.00 us | on_target | 238.00 us | 444.00 us | 269.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 120 | 926.00 us | on_target | 239.00 us | 484.00 us | 202.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 35 | 971.00 us | on_target | 245.00 us | 506.00 us | 220.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 33 | 933.00 us | on_target | 246.00 us | 502.00 us | 185.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.30 ms | on_target | 245.00 us | 643.00 us | 415.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 954.00 us | on_target | 260.00 us | 549.00 us | 144.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.05 ms | on_target | 244.00 us | 543.00 us | 262.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 997.00 us | on_target | 250.00 us | 532.00 us | 215.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 936.00 us | on_target | 243.00 us | 526.00 us | 165.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 956.00 us | on_target | 246.00 us | 526.00 us | 183.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 1.01 ms | on_target | 242.00 us | 521.00 us | 247.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 1.13 ms | on_target | 243.00 us | 516.00 us | 366.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 35 | 971.00 us | on_target | 245.00 us | 506.00 us | 220.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 32 | 869.00 us | on_target | 244.00 us | 510.00 us | 114.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 36 | 1.01 ms | on_target | 245.00 us | 506.00 us | 261.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 34 | 1.03 ms | on_target | 244.00 us | 507.00 us | 278.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 33 | 933.00 us | on_target | 246.00 us | 502.00 us | 185.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 40 | 961.00 us | on_target | 247.00 us | 516.00 us | 198.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 1.03 ms | on_target | 248.00 us | 488.00 us | 291.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 169 | 1.03 ms | on_target | 242.00 us | 475.00 us | 311.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 921.00 us | on_target | 243.00 us | 486.00 us | 191.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 50 | 905.00 us | on_target | 245.00 us | 482.00 us | 176.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 120 | 926.00 us | on_target | 239.00 us | 484.00 us | 202.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 111 | 896.00 us | on_target | 234.00 us | 451.00 us | 210.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
