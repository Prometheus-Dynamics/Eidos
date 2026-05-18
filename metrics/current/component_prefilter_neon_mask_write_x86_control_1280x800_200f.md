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
| estimated_total | 852.04 us | 844.80 us | 1.03 ms | 1.35 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 241.95 us | 238.16 us | 250.82 us | 600.60 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 404.69 us | 394.68 us | 500.65 us | 628.55 us |
| run_length_ccl_scan | 389.98 us | 381.39 us | 481.48 us | 604.10 us |
| run_length_ccl_finalize | 14.37 us | 14.01 us | 19.64 us | 25.46 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 14.37 us | 14.01 us | 19.64 us | 25.46 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 205.41 us | 200.32 us | 347.82 us | 543.89 us |
| roi_decode | 3.47 us | 3.21 us | 6.85 us | 10.26 us |
| roi_prefilter_candidate_decode_total | 209.00 us | 202.21 us | 350.96 us | 547.36 us |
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
| real max | 1.35 ms |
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
| 0 | 1.35 ms | on_target | 600.00 us | 459.00 us | 292.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 45 | 1.32 ms | on_target | 312.00 us | 617.00 us | 389.00 us | 4728 | 11 | 11 | 24303 | 3 | 1 | 19890 |
| 38 | 1.30 ms | on_target | 248.00 us | 628.00 us | 419.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 3 | 1.19 ms | on_target | 245.00 us | 398.00 us | 543.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 49 | 1.09 ms | on_target | 245.00 us | 473.00 us | 371.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 27 | 1.08 ms | on_target | 238.00 us | 500.00 us | 346.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 161 | 1.05 ms | on_target | 236.00 us | 411.00 us | 402.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 121 | 1.05 ms | on_target | 238.00 us | 460.00 us | 348.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 20 | 1.04 ms | on_target | 235.00 us | 432.00 us | 373.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 169 | 1.02 ms | on_target | 241.00 us | 472.00 us | 311.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 28 | 1.01 ms | on_target | 243.00 us | 515.00 us | 256.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 124 | 1.01 ms | on_target | 239.00 us | 472.00 us | 294.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 199 | 1.00 ms | on_target | 236.00 us | 361.00 us | 406.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 117 | 1.00 ms | on_target | 237.00 us | 420.00 us | 347.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 160 | 986.00 us | on_target | 238.00 us | 409.00 us | 338.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 37 | 984.00 us | on_target | 243.00 us | 526.00 us | 214.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 153 | 983.00 us | on_target | 237.00 us | 425.00 us | 320.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 34 | 980.00 us | on_target | 236.00 us | 477.00 us | 266.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 30 | 977.00 us | on_target | 238.00 us | 501.00 us | 237.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 36 | 974.00 us | on_target | 236.00 us | 481.00 us | 256.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.35 ms | on_target | 600.00 us | 459.00 us | 292.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 45 | 1.32 ms | on_target | 312.00 us | 617.00 us | 389.00 us | 4728 | 11 | 11 | 24303 | 3 | 1 | 19890 |
| 46 | 948.00 us | on_target | 277.00 us | 463.00 us | 207.00 us | 4640 | 7 | 7 | 16349 | 2 | 0 | 19906 |
| 43 | 850.00 us | on_target | 263.00 us | 434.00 us | 153.00 us | 4305 | 5 | 5 | 11738 | 1 | 0 | 18528 |
| 48 | 936.00 us | on_target | 256.00 us | 468.00 us | 211.00 us | 5097 | 8 | 8 | 18476 | 2 | 1 | 20139 |
| 40 | 961.00 us | on_target | 254.00 us | 509.00 us | 197.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 54 | 918.00 us | on_target | 252.00 us | 461.00 us | 204.00 us | 5330 | 7 | 7 | 17320 | 0 | 0 | 19816 |
| 97 | 811.00 us | on_target | 251.00 us | 336.00 us | 223.00 us | 3542 | 9 | 9 | 21375 | 2 | 1 | 14285 |
| 44 | 932.00 us | on_target | 250.00 us | 439.00 us | 242.00 us | 4328 | 7 | 7 | 18036 | 0 | 0 | 18720 |
| 51 | 948.00 us | on_target | 250.00 us | 472.00 us | 225.00 us | 5086 | 8 | 8 | 18143 | 2 | 0 | 20016 |
| 126 | 918.00 us | on_target | 250.00 us | 412.00 us | 255.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 |
| 38 | 1.30 ms | on_target | 248.00 us | 628.00 us | 419.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 42 | 906.00 us | on_target | 248.00 us | 457.00 us | 200.00 us | 4747 | 7 | 7 | 14681 | 0 | 0 | 19010 |
| 41 | 842.00 us | on_target | 247.00 us | 483.00 us | 112.00 us | 5428 | 5 | 5 | 8385 | 0 | 0 | 20105 |
| 47 | 946.00 us | on_target | 247.00 us | 465.00 us | 233.00 us | 4780 | 8 | 8 | 20622 | 2 | 1 | 19770 |
| 96 | 726.00 us | on_target | 247.00 us | 355.00 us | 124.00 us | 3979 | 6 | 6 | 13733 | 2 | 2 | 15176 |
| 50 | 903.00 us | on_target | 246.00 us | 485.00 us | 171.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 52 | 845.00 us | on_target | 246.00 us | 467.00 us | 130.00 us | 5111 | 6 | 6 | 10659 | 3 | 0 | 19970 |
| 53 | 942.00 us | on_target | 246.00 us | 484.00 us | 210.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 |
| 144 | 888.00 us | on_target | 246.00 us | 388.00 us | 253.00 us | 3877 | 10 | 10 | 27380 | 4 | 2 | 15473 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.30 ms | on_target | 248.00 us | 628.00 us | 419.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 45 | 1.32 ms | on_target | 312.00 us | 617.00 us | 389.00 us | 4728 | 11 | 11 | 24303 | 3 | 1 | 19890 |
| 39 | 914.00 us | on_target | 239.00 us | 535.00 us | 140.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 37 | 984.00 us | on_target | 243.00 us | 526.00 us | 214.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 28 | 1.01 ms | on_target | 243.00 us | 515.00 us | 256.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 29 | 909.00 us | on_target | 237.00 us | 511.00 us | 160.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 40 | 961.00 us | on_target | 254.00 us | 509.00 us | 197.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 31 | 917.00 us | on_target | 239.00 us | 502.00 us | 175.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 977.00 us | on_target | 238.00 us | 501.00 us | 237.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 1.08 ms | on_target | 238.00 us | 500.00 us | 346.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 32 | 839.00 us | on_target | 237.00 us | 490.00 us | 112.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 50 | 903.00 us | on_target | 246.00 us | 485.00 us | 171.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 53 | 942.00 us | on_target | 246.00 us | 484.00 us | 210.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 |
| 41 | 842.00 us | on_target | 247.00 us | 483.00 us | 112.00 us | 5428 | 5 | 5 | 8385 | 0 | 0 | 20105 |
| 33 | 896.00 us | on_target | 236.00 us | 482.00 us | 177.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 35 | 929.00 us | on_target | 240.00 us | 481.00 us | 207.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 36 | 974.00 us | on_target | 236.00 us | 481.00 us | 256.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 34 | 980.00 us | on_target | 236.00 us | 477.00 us | 266.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 49 | 1.09 ms | on_target | 245.00 us | 473.00 us | 371.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 51 | 948.00 us | on_target | 250.00 us | 472.00 us | 225.00 us | 5086 | 8 | 8 | 18143 | 2 | 0 | 20016 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.19 ms | on_target | 245.00 us | 398.00 us | 543.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 38 | 1.30 ms | on_target | 248.00 us | 628.00 us | 419.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 199 | 1.00 ms | on_target | 236.00 us | 361.00 us | 406.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 161 | 1.05 ms | on_target | 236.00 us | 411.00 us | 402.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 45 | 1.32 ms | on_target | 312.00 us | 617.00 us | 389.00 us | 4728 | 11 | 11 | 24303 | 3 | 1 | 19890 |
| 20 | 1.04 ms | on_target | 235.00 us | 432.00 us | 373.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 1.09 ms | on_target | 245.00 us | 473.00 us | 371.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 13 | 970.00 us | on_target | 242.00 us | 363.00 us | 364.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 121 | 1.05 ms | on_target | 238.00 us | 460.00 us | 348.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 117 | 1.00 ms | on_target | 237.00 us | 420.00 us | 347.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 27 | 1.08 ms | on_target | 238.00 us | 500.00 us | 346.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 160 | 986.00 us | on_target | 238.00 us | 409.00 us | 338.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 150 | 927.00 us | on_target | 235.00 us | 367.00 us | 324.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 153 | 983.00 us | on_target | 237.00 us | 425.00 us | 320.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 163 | 937.00 us | on_target | 236.00 us | 386.00 us | 314.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 |
| 169 | 1.02 ms | on_target | 241.00 us | 472.00 us | 311.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 77 | 894.00 us | on_target | 237.00 us | 346.00 us | 310.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 |
| 70 | 948.00 us | on_target | 240.00 us | 400.00 us | 307.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 |
| 157 | 931.00 us | on_target | 237.00 us | 390.00 us | 304.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 116 | 969.00 us | on_target | 243.00 us | 427.00 us | 298.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.05 ms | on_target | 238.00 us | 460.00 us | 348.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 3 | 1.19 ms | on_target | 245.00 us | 398.00 us | 543.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 117 | 1.00 ms | on_target | 237.00 us | 420.00 us | 347.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 1.01 ms | on_target | 239.00 us | 472.00 us | 294.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 130 | 898.00 us | on_target | 236.00 us | 379.00 us | 282.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 126 | 918.00 us | on_target | 250.00 us | 412.00 us | 255.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 |
| 116 | 969.00 us | on_target | 243.00 us | 427.00 us | 298.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 161 | 1.05 ms | on_target | 236.00 us | 411.00 us | 402.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 131 | 837.00 us | on_target | 240.00 us | 358.00 us | 238.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 |
| 199 | 1.00 ms | on_target | 236.00 us | 361.00 us | 406.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 160 | 986.00 us | on_target | 238.00 us | 409.00 us | 338.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 13 | 970.00 us | on_target | 242.00 us | 363.00 us | 364.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 157 | 931.00 us | on_target | 237.00 us | 390.00 us | 304.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 20 | 1.04 ms | on_target | 235.00 us | 432.00 us | 373.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 1.09 ms | on_target | 245.00 us | 473.00 us | 371.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 38 | 1.30 ms | on_target | 248.00 us | 628.00 us | 419.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 7 | 882.00 us | on_target | 233.00 us | 369.00 us | 278.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 |
| 150 | 927.00 us | on_target | 235.00 us | 367.00 us | 324.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 176 | 834.00 us | on_target | 236.00 us | 364.00 us | 232.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 |
| 169 | 1.02 ms | on_target | 241.00 us | 472.00 us | 311.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.30 ms | on_target | 248.00 us | 628.00 us | 419.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 914.00 us | on_target | 239.00 us | 535.00 us | 140.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.01 ms | on_target | 243.00 us | 515.00 us | 256.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 29 | 909.00 us | on_target | 237.00 us | 511.00 us | 160.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 37 | 984.00 us | on_target | 243.00 us | 526.00 us | 214.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 31 | 917.00 us | on_target | 239.00 us | 502.00 us | 175.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 169 | 1.02 ms | on_target | 241.00 us | 472.00 us | 311.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 30 | 977.00 us | on_target | 238.00 us | 501.00 us | 237.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 40 | 961.00 us | on_target | 254.00 us | 509.00 us | 197.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 1.01 ms | on_target | 239.00 us | 472.00 us | 294.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 168 | 971.00 us | on_target | 236.00 us | 463.00 us | 270.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 32 | 839.00 us | on_target | 237.00 us | 490.00 us | 112.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 123 | 897.00 us | on_target | 242.00 us | 468.00 us | 186.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 170 | 899.00 us | on_target | 239.00 us | 458.00 us | 200.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 27 | 1.08 ms | on_target | 238.00 us | 500.00 us | 346.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 36 | 974.00 us | on_target | 236.00 us | 481.00 us | 256.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 171 | 957.00 us | on_target | 237.00 us | 449.00 us | 270.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 120 | 898.00 us | on_target | 237.00 us | 465.00 us | 196.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 35 | 929.00 us | on_target | 240.00 us | 481.00 us | 207.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 33 | 896.00 us | on_target | 236.00 us | 482.00 us | 177.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.30 ms | on_target | 248.00 us | 628.00 us | 419.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 914.00 us | on_target | 239.00 us | 535.00 us | 140.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.01 ms | on_target | 243.00 us | 515.00 us | 256.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 984.00 us | on_target | 243.00 us | 526.00 us | 214.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 909.00 us | on_target | 237.00 us | 511.00 us | 160.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 917.00 us | on_target | 239.00 us | 502.00 us | 175.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 977.00 us | on_target | 238.00 us | 501.00 us | 237.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 1.08 ms | on_target | 238.00 us | 500.00 us | 346.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 35 | 929.00 us | on_target | 240.00 us | 481.00 us | 207.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 32 | 839.00 us | on_target | 237.00 us | 490.00 us | 112.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 36 | 974.00 us | on_target | 236.00 us | 481.00 us | 256.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 34 | 980.00 us | on_target | 236.00 us | 477.00 us | 266.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 33 | 896.00 us | on_target | 236.00 us | 482.00 us | 177.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 40 | 961.00 us | on_target | 254.00 us | 509.00 us | 197.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 1.01 ms | on_target | 239.00 us | 472.00 us | 294.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 169 | 1.02 ms | on_target | 241.00 us | 472.00 us | 311.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 897.00 us | on_target | 242.00 us | 468.00 us | 186.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 50 | 903.00 us | on_target | 246.00 us | 485.00 us | 171.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 120 | 898.00 us | on_target | 237.00 us | 465.00 us | 196.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 111 | 886.00 us | on_target | 237.00 us | 455.00 us | 194.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
