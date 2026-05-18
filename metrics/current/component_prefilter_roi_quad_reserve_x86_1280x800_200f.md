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
| estimated_total | 922.99 us | 907.46 us | 1.18 ms | 1.46 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 259.24 us | 249.20 us | 358.08 us | 618.88 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 436.54 us | 427.14 us | 546.72 us | 658.45 us |
| run_length_ccl_scan | 421.15 us | 411.81 us | 525.92 us | 633.56 us |
| run_length_ccl_finalize | 15.01 us | 14.56 us | 20.49 us | 24.46 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 15.01 us | 14.56 us | 20.49 us | 24.46 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 227.21 us | 221.04 us | 386.20 us | 619.13 us |
| roi_decode | 3.97 us | 3.43 us | 8.16 us | 12.29 us |
| roi_prefilter_candidate_decode_total | 231.32 us | 224.23 us | 389.84 us | 624.07 us |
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
| real max | 1.46 ms |
| diagnostic max without single slowest frame | 1.40 ms |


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
| 61 | 1.46 ms | on_target | 484.00 us | 622.00 us | 353.00 us | 4614 | 7 | 7 | 17614 | 2 | 1 | 18053 |
| 0 | 1.40 ms | on_target | 618.00 us | 471.00 us | 309.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 3 | 1.38 ms | on_target | 325.00 us | 435.00 us | 619.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 38 | 1.33 ms | on_target | 246.00 us | 649.00 us | 433.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 117 | 1.33 ms | on_target | 366.00 us | 581.00 us | 378.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 170 | 1.25 ms | on_target | 296.00 us | 658.00 us | 294.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 171 | 1.25 ms | on_target | 240.00 us | 629.00 us | 376.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 9 | 1.24 ms | on_target | 264.00 us | 534.00 us | 440.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |
| 153 | 1.18 ms | on_target | 248.00 us | 455.00 us | 474.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 155 | 1.18 ms | on_target | 369.00 us | 496.00 us | 309.00 us | 5415 | 10 | 10 | 27279 | 4 | 1 | 18632 |
| 62 | 1.16 ms | on_target | 378.00 us | 488.00 us | 290.00 us | 4471 | 10 | 10 | 21487 | 2 | 2 | 17764 |
| 27 | 1.16 ms | on_target | 247.00 us | 531.00 us | 376.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 154 | 1.14 ms | on_target | 321.00 us | 489.00 us | 324.00 us | 5414 | 7 | 7 | 20709 | 2 | 1 | 19032 |
| 118 | 1.13 ms | on_target | 358.00 us | 642.00 us | 132.00 us | 5604 | 4 | 4 | 10818 | 1 | 1 | 20165 |
| 161 | 1.12 ms | on_target | 248.00 us | 434.00 us | 441.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 121 | 1.12 ms | on_target | 250.00 us | 487.00 us | 387.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 20 | 1.12 ms | on_target | 245.00 us | 461.00 us | 415.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 1.12 ms | on_target | 246.00 us | 489.00 us | 386.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 10 | 1.10 ms | on_target | 311.00 us | 485.00 us | 300.00 us | 3236 | 9 | 9 | 24033 | 2 | 0 | 17833 |
| 169 | 1.09 ms | on_target | 248.00 us | 505.00 us | 336.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.40 ms | on_target | 618.00 us | 471.00 us | 309.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 61 | 1.46 ms | on_target | 484.00 us | 622.00 us | 353.00 us | 4614 | 7 | 7 | 17614 | 2 | 1 | 18053 |
| 62 | 1.16 ms | on_target | 378.00 us | 488.00 us | 290.00 us | 4471 | 10 | 10 | 21487 | 2 | 2 | 17764 |
| 155 | 1.18 ms | on_target | 369.00 us | 496.00 us | 309.00 us | 5415 | 10 | 10 | 27279 | 4 | 1 | 18632 |
| 100 | 1.01 ms | on_target | 368.00 us | 381.00 us | 256.00 us | 2943 | 9 | 9 | 21929 | 2 | 2 | 13495 |
| 190 | 1.02 ms | on_target | 368.00 us | 483.00 us | 169.00 us | 3520 | 5 | 5 | 16176 | 2 | 2 | 15737 |
| 79 | 1.02 ms | on_target | 366.00 us | 521.00 us | 127.00 us | 4592 | 5 | 5 | 11854 | 2 | 2 | 16154 |
| 117 | 1.33 ms | on_target | 366.00 us | 581.00 us | 378.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 135 | 1.02 ms | on_target | 366.00 us | 472.00 us | 177.00 us | 2737 | 7 | 7 | 17825 | 2 | 2 | 13723 |
| 118 | 1.13 ms | on_target | 358.00 us | 642.00 us | 132.00 us | 5604 | 4 | 4 | 10818 | 1 | 1 | 20165 |
| 80 | 1.01 ms | on_target | 328.00 us | 550.00 us | 131.00 us | 4750 | 4 | 4 | 10333 | 2 | 1 | 16609 |
| 3 | 1.38 ms | on_target | 325.00 us | 435.00 us | 619.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 154 | 1.14 ms | on_target | 321.00 us | 489.00 us | 324.00 us | 5414 | 7 | 7 | 20709 | 2 | 1 | 19032 |
| 136 | 962.00 us | on_target | 319.00 us | 438.00 us | 204.00 us | 2593 | 6 | 6 | 15262 | 3 | 2 | 13254 |
| 10 | 1.10 ms | on_target | 311.00 us | 485.00 us | 300.00 us | 3236 | 9 | 9 | 24033 | 2 | 0 | 17833 |
| 170 | 1.25 ms | on_target | 296.00 us | 658.00 us | 294.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 189 | 795.00 us | on_target | 284.00 us | 361.00 us | 149.00 us | 3553 | 4 | 4 | 17083 | 2 | 2 | 15741 |
| 99 | 874.00 us | on_target | 267.00 us | 331.00 us | 275.00 us | 2946 | 8 | 8 | 17940 | 2 | 2 | 13195 |
| 9 | 1.24 ms | on_target | 264.00 us | 534.00 us | 440.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |
| 172 | 909.00 us | on_target | 260.00 us | 448.00 us | 199.00 us | 5044 | 7 | 7 | 19249 | 3 | 1 | 18059 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 170 | 1.25 ms | on_target | 296.00 us | 658.00 us | 294.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 38 | 1.33 ms | on_target | 246.00 us | 649.00 us | 433.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 118 | 1.13 ms | on_target | 358.00 us | 642.00 us | 132.00 us | 5604 | 4 | 4 | 10818 | 1 | 1 | 20165 |
| 171 | 1.25 ms | on_target | 240.00 us | 629.00 us | 376.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 61 | 1.46 ms | on_target | 484.00 us | 622.00 us | 353.00 us | 4614 | 7 | 7 | 17614 | 2 | 1 | 18053 |
| 117 | 1.33 ms | on_target | 366.00 us | 581.00 us | 378.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 39 | 956.00 us | on_target | 246.00 us | 564.00 us | 145.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.08 ms | on_target | 252.00 us | 552.00 us | 274.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 80 | 1.01 ms | on_target | 328.00 us | 550.00 us | 131.00 us | 4750 | 4 | 4 | 10333 | 2 | 1 | 16609 |
| 37 | 1.02 ms | on_target | 246.00 us | 546.00 us | 225.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 960.00 us | on_target | 248.00 us | 540.00 us | 171.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 977.00 us | on_target | 247.00 us | 535.00 us | 195.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 9 | 1.24 ms | on_target | 264.00 us | 534.00 us | 440.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |
| 30 | 1.04 ms | on_target | 246.00 us | 533.00 us | 255.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 1.16 ms | on_target | 247.00 us | 531.00 us | 376.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 40 | 977.00 us | on_target | 246.00 us | 523.00 us | 207.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 32 | 889.00 us | on_target | 250.00 us | 522.00 us | 116.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 79 | 1.02 ms | on_target | 366.00 us | 521.00 us | 127.00 us | 4592 | 5 | 5 | 11854 | 2 | 2 | 16154 |
| 35 | 997.00 us | on_target | 252.00 us | 519.00 us | 225.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 33 | 952.00 us | on_target | 248.00 us | 511.00 us | 191.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.38 ms | on_target | 325.00 us | 435.00 us | 619.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 153 | 1.18 ms | on_target | 248.00 us | 455.00 us | 474.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 161 | 1.12 ms | on_target | 248.00 us | 434.00 us | 441.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 9 | 1.24 ms | on_target | 264.00 us | 534.00 us | 440.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |
| 199 | 1.08 ms | on_target | 254.00 us | 384.00 us | 437.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 38 | 1.33 ms | on_target | 246.00 us | 649.00 us | 433.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 20 | 1.12 ms | on_target | 245.00 us | 461.00 us | 415.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 13 | 1.04 ms | on_target | 244.00 us | 393.00 us | 399.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 121 | 1.12 ms | on_target | 250.00 us | 487.00 us | 387.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 49 | 1.12 ms | on_target | 246.00 us | 489.00 us | 386.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 117 | 1.33 ms | on_target | 366.00 us | 581.00 us | 378.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 27 | 1.16 ms | on_target | 247.00 us | 531.00 us | 376.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 171 | 1.25 ms | on_target | 240.00 us | 629.00 us | 376.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 160 | 1.06 ms | on_target | 254.00 us | 436.00 us | 369.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 61 | 1.46 ms | on_target | 484.00 us | 622.00 us | 353.00 us | 4614 | 7 | 7 | 17614 | 2 | 1 | 18053 |
| 150 | 981.00 us | on_target | 248.00 us | 380.00 us | 352.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 163 | 1.01 ms | on_target | 249.00 us | 411.00 us | 349.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 |
| 169 | 1.09 ms | on_target | 248.00 us | 505.00 us | 336.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 70 | 1.01 ms | on_target | 248.00 us | 426.00 us | 332.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 |
| 77 | 952.00 us | on_target | 248.00 us | 371.00 us | 332.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.12 ms | on_target | 250.00 us | 487.00 us | 387.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 3 | 1.38 ms | on_target | 325.00 us | 435.00 us | 619.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 117 | 1.33 ms | on_target | 366.00 us | 581.00 us | 378.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 1.08 ms | on_target | 249.00 us | 507.00 us | 320.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 130 | 966.00 us | on_target | 249.00 us | 398.00 us | 318.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 126 | 965.00 us | on_target | 250.00 us | 427.00 us | 287.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 |
| 116 | 1.04 ms | on_target | 250.00 us | 460.00 us | 331.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 161 | 1.12 ms | on_target | 248.00 us | 434.00 us | 441.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 131 | 897.00 us | on_target | 249.00 us | 384.00 us | 262.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 |
| 199 | 1.08 ms | on_target | 254.00 us | 384.00 us | 437.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 160 | 1.06 ms | on_target | 254.00 us | 436.00 us | 369.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 13 | 1.04 ms | on_target | 244.00 us | 393.00 us | 399.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 157 | 996.00 us | on_target | 253.00 us | 412.00 us | 330.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 20 | 1.12 ms | on_target | 245.00 us | 461.00 us | 415.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 1.12 ms | on_target | 246.00 us | 489.00 us | 386.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 38 | 1.33 ms | on_target | 246.00 us | 649.00 us | 433.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 7 | 898.00 us | on_target | 233.00 us | 373.00 us | 291.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 |
| 150 | 981.00 us | on_target | 248.00 us | 380.00 us | 352.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 176 | 893.00 us | on_target | 248.00 us | 387.00 us | 257.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 |
| 169 | 1.09 ms | on_target | 248.00 us | 505.00 us | 336.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.33 ms | on_target | 246.00 us | 649.00 us | 433.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 956.00 us | on_target | 246.00 us | 564.00 us | 145.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.08 ms | on_target | 252.00 us | 552.00 us | 274.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 29 | 960.00 us | on_target | 248.00 us | 540.00 us | 171.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 37 | 1.02 ms | on_target | 246.00 us | 546.00 us | 225.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 31 | 977.00 us | on_target | 247.00 us | 535.00 us | 195.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 169 | 1.09 ms | on_target | 248.00 us | 505.00 us | 336.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 30 | 1.04 ms | on_target | 246.00 us | 533.00 us | 255.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 40 | 977.00 us | on_target | 246.00 us | 523.00 us | 207.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 1.08 ms | on_target | 249.00 us | 507.00 us | 320.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 168 | 1.04 ms | on_target | 254.00 us | 492.00 us | 296.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 32 | 889.00 us | on_target | 250.00 us | 522.00 us | 116.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 123 | 958.00 us | on_target | 250.00 us | 498.00 us | 209.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 170 | 1.25 ms | on_target | 296.00 us | 658.00 us | 294.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 27 | 1.16 ms | on_target | 247.00 us | 531.00 us | 376.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 36 | 1.04 ms | on_target | 252.00 us | 511.00 us | 273.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 171 | 1.25 ms | on_target | 240.00 us | 629.00 us | 376.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 120 | 958.00 us | on_target | 248.00 us | 494.00 us | 215.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 35 | 997.00 us | on_target | 252.00 us | 519.00 us | 225.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 33 | 952.00 us | on_target | 248.00 us | 511.00 us | 191.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.33 ms | on_target | 246.00 us | 649.00 us | 433.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 956.00 us | on_target | 246.00 us | 564.00 us | 145.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.08 ms | on_target | 252.00 us | 552.00 us | 274.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 1.02 ms | on_target | 246.00 us | 546.00 us | 225.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 960.00 us | on_target | 248.00 us | 540.00 us | 171.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 977.00 us | on_target | 247.00 us | 535.00 us | 195.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 1.04 ms | on_target | 246.00 us | 533.00 us | 255.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 1.16 ms | on_target | 247.00 us | 531.00 us | 376.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 35 | 997.00 us | on_target | 252.00 us | 519.00 us | 225.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 32 | 889.00 us | on_target | 250.00 us | 522.00 us | 116.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 36 | 1.04 ms | on_target | 252.00 us | 511.00 us | 273.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 34 | 1.05 ms | on_target | 249.00 us | 506.00 us | 295.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 33 | 952.00 us | on_target | 248.00 us | 511.00 us | 191.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 40 | 977.00 us | on_target | 246.00 us | 523.00 us | 207.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 1.08 ms | on_target | 249.00 us | 507.00 us | 320.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 169 | 1.09 ms | on_target | 248.00 us | 505.00 us | 336.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 958.00 us | on_target | 250.00 us | 498.00 us | 209.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 50 | 925.00 us | on_target | 250.00 us | 490.00 us | 184.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 120 | 958.00 us | on_target | 248.00 us | 494.00 us | 215.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 111 | 948.00 us | on_target | 250.00 us | 480.00 us | 217.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
