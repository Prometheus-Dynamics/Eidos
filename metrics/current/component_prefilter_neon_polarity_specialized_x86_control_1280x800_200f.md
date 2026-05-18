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
| estimated_total | 870.92 us | 863.48 us | 1.06 ms | 1.44 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 245.53 us | 240.50 us | 252.91 us | 610.44 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 410.22 us | 405.69 us | 498.94 us | 628.20 us |
| run_length_ccl_scan | 394.82 us | 390.46 us | 478.80 us | 603.04 us |
| run_length_ccl_finalize | 15.06 us | 14.71 us | 20.40 us | 24.81 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 15.06 us | 14.71 us | 20.40 us | 24.81 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 215.18 us | 209.61 us | 363.81 us | 624.28 us |
| roi_decode | 3.58 us | 3.24 us | 6.89 us | 9.96 us |
| roi_prefilter_candidate_decode_total | 218.87 us | 213.69 us | 367.00 us | 627.88 us |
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
| real max | 1.44 ms |
| diagnostic max without single slowest frame | 1.38 ms |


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
| 3 | 1.44 ms | on_target | 308.00 us | 502.00 us | 624.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 0 | 1.38 ms | on_target | 610.00 us | 468.00 us | 303.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 38 | 1.29 ms | on_target | 241.00 us | 628.00 us | 417.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 27 | 1.10 ms | on_target | 242.00 us | 496.00 us | 363.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 15 | 1.09 ms | on_target | 370.00 us | 477.00 us | 242.00 us | 3161 | 7 | 7 | 22012 | 2 | 0 | 16978 |
| 49 | 1.08 ms | on_target | 239.00 us | 461.00 us | 382.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 18 | 1.08 ms | on_target | 315.00 us | 479.00 us | 282.00 us | 3879 | 9 | 9 | 25843 | 2 | 0 | 18475 |
| 161 | 1.07 ms | on_target | 239.00 us | 414.00 us | 420.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 121 | 1.07 ms | on_target | 237.00 us | 462.00 us | 367.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 169 | 1.06 ms | on_target | 248.00 us | 492.00 us | 320.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 20 | 1.05 ms | on_target | 233.00 us | 424.00 us | 393.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 2 | 1.04 ms | on_target | 314.00 us | 521.00 us | 208.00 us | 2968 | 6 | 6 | 12247 | 2 | 0 | 18127 |
| 13 | 1.04 ms | on_target | 248.00 us | 394.00 us | 398.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 117 | 1.03 ms | on_target | 239.00 us | 430.00 us | 358.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 168 | 1.03 ms | on_target | 253.00 us | 482.00 us | 293.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 124 | 1.02 ms | on_target | 239.00 us | 480.00 us | 304.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 28 | 1.02 ms | on_target | 235.00 us | 523.00 us | 260.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 199 | 1.02 ms | on_target | 238.00 us | 362.00 us | 417.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 160 | 1.01 ms | on_target | 238.00 us | 414.00 us | 353.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 153 | 1.00 ms | on_target | 240.00 us | 430.00 us | 333.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.38 ms | on_target | 610.00 us | 468.00 us | 303.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 15 | 1.09 ms | on_target | 370.00 us | 477.00 us | 242.00 us | 3161 | 7 | 7 | 22012 | 2 | 0 | 16978 |
| 18 | 1.08 ms | on_target | 315.00 us | 479.00 us | 282.00 us | 3879 | 9 | 9 | 25843 | 2 | 0 | 18475 |
| 2 | 1.04 ms | on_target | 314.00 us | 521.00 us | 208.00 us | 2968 | 6 | 6 | 12247 | 2 | 0 | 18127 |
| 3 | 1.44 ms | on_target | 308.00 us | 502.00 us | 624.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 39 | 950.00 us | on_target | 270.00 us | 539.00 us | 140.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 174 | 863.00 us | on_target | 266.00 us | 380.00 us | 216.00 us | 4031 | 8 | 8 | 21631 | 4 | 2 | 16217 |
| 11 | 961.00 us | on_target | 253.00 us | 409.00 us | 298.00 us | 3123 | 9 | 9 | 25207 | 2 | 1 | 17709 |
| 168 | 1.03 ms | on_target | 253.00 us | 482.00 us | 293.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 48 | 941.00 us | on_target | 252.00 us | 468.00 us | 219.00 us | 5097 | 8 | 8 | 18476 | 2 | 1 | 20139 |
| 167 | 998.00 us | on_target | 252.00 us | 449.00 us | 295.00 us | 5054 | 11 | 11 | 23963 | 2 | 1 | 18612 |
| 4 | 845.00 us | on_target | 251.00 us | 388.00 us | 204.00 us | 2664 | 8 | 8 | 15958 | 2 | 0 | 17673 |
| 14 | 923.00 us | on_target | 251.00 us | 383.00 us | 288.00 us | 2919 | 9 | 9 | 26186 | 1 | 0 | 16538 |
| 53 | 940.00 us | on_target | 251.00 us | 477.00 us | 210.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 |
| 106 | 845.00 us | on_target | 251.00 us | 384.00 us | 209.00 us | 3997 | 8 | 8 | 20583 | 4 | 0 | 15893 |
| 143 | 770.00 us | on_target | 251.00 us | 393.00 us | 125.00 us | 4167 | 5 | 5 | 15146 | 3 | 2 | 15924 |
| 107 | 726.00 us | on_target | 250.00 us | 381.00 us | 94.00 us | 3742 | 3 | 3 | 9519 | 1 | 1 | 15932 |
| 108 | 844.00 us | on_target | 250.00 us | 397.00 us | 196.00 us | 3930 | 7 | 7 | 18933 | 3 | 2 | 16881 |
| 1 | 937.00 us | on_target | 249.00 us | 418.00 us | 269.00 us | 3159 | 8 | 8 | 17073 | 3 | 0 | 18680 |
| 55 | 957.00 us | on_target | 249.00 us | 480.00 us | 227.00 us | 5482 | 9 | 9 | 18187 | 2 | 1 | 19908 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.29 ms | on_target | 241.00 us | 628.00 us | 417.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 950.00 us | on_target | 270.00 us | 539.00 us | 140.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.02 ms | on_target | 235.00 us | 523.00 us | 260.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 2 | 1.04 ms | on_target | 314.00 us | 521.00 us | 208.00 us | 2968 | 6 | 6 | 12247 | 2 | 0 | 18127 |
| 37 | 972.00 us | on_target | 238.00 us | 519.00 us | 215.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 31 | 932.00 us | on_target | 236.00 us | 514.00 us | 182.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 29 | 911.00 us | on_target | 240.00 us | 507.00 us | 164.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 3 | 1.44 ms | on_target | 308.00 us | 502.00 us | 624.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 30 | 987.00 us | on_target | 236.00 us | 500.00 us | 250.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 40 | 936.00 us | on_target | 240.00 us | 498.00 us | 197.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 27 | 1.10 ms | on_target | 242.00 us | 496.00 us | 363.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 32 | 844.00 us | on_target | 238.00 us | 495.00 us | 111.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 169 | 1.06 ms | on_target | 248.00 us | 492.00 us | 320.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 36 | 993.00 us | on_target | 241.00 us | 491.00 us | 260.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 35 | 942.00 us | on_target | 237.00 us | 490.00 us | 213.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 168 | 1.03 ms | on_target | 253.00 us | 482.00 us | 293.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 33 | 906.00 us | on_target | 242.00 us | 480.00 us | 183.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 55 | 957.00 us | on_target | 249.00 us | 480.00 us | 227.00 us | 5482 | 9 | 9 | 18187 | 2 | 1 | 19908 |
| 124 | 1.02 ms | on_target | 239.00 us | 480.00 us | 304.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 18 | 1.08 ms | on_target | 315.00 us | 479.00 us | 282.00 us | 3879 | 9 | 9 | 25843 | 2 | 0 | 18475 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.44 ms | on_target | 308.00 us | 502.00 us | 624.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 161 | 1.07 ms | on_target | 239.00 us | 414.00 us | 420.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 38 | 1.29 ms | on_target | 241.00 us | 628.00 us | 417.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 199 | 1.02 ms | on_target | 238.00 us | 362.00 us | 417.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 13 | 1.04 ms | on_target | 248.00 us | 394.00 us | 398.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 20 | 1.05 ms | on_target | 233.00 us | 424.00 us | 393.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 1.08 ms | on_target | 239.00 us | 461.00 us | 382.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 121 | 1.07 ms | on_target | 237.00 us | 462.00 us | 367.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 150 | 963.00 us | on_target | 241.00 us | 357.00 us | 364.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 27 | 1.10 ms | on_target | 242.00 us | 496.00 us | 363.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 117 | 1.03 ms | on_target | 239.00 us | 430.00 us | 358.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 160 | 1.01 ms | on_target | 238.00 us | 414.00 us | 353.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 153 | 1.00 ms | on_target | 240.00 us | 430.00 us | 333.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 163 | 954.00 us | on_target | 237.00 us | 389.00 us | 327.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 |
| 77 | 913.00 us | on_target | 241.00 us | 351.00 us | 321.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 |
| 9 | 962.00 us | on_target | 245.00 us | 396.00 us | 320.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |
| 116 | 992.00 us | on_target | 239.00 us | 432.00 us | 320.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 169 | 1.06 ms | on_target | 248.00 us | 492.00 us | 320.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 70 | 966.00 us | on_target | 239.00 us | 408.00 us | 318.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 |
| 157 | 949.00 us | on_target | 238.00 us | 393.00 us | 318.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.07 ms | on_target | 237.00 us | 462.00 us | 367.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 3 | 1.44 ms | on_target | 308.00 us | 502.00 us | 624.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 117 | 1.03 ms | on_target | 239.00 us | 430.00 us | 358.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 1.02 ms | on_target | 239.00 us | 480.00 us | 304.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 130 | 922.00 us | on_target | 243.00 us | 379.00 us | 298.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 126 | 919.00 us | on_target | 239.00 us | 404.00 us | 276.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 |
| 116 | 992.00 us | on_target | 239.00 us | 432.00 us | 320.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 161 | 1.07 ms | on_target | 239.00 us | 414.00 us | 420.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 131 | 863.00 us | on_target | 240.00 us | 361.00 us | 261.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 |
| 199 | 1.02 ms | on_target | 238.00 us | 362.00 us | 417.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 160 | 1.01 ms | on_target | 238.00 us | 414.00 us | 353.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 13 | 1.04 ms | on_target | 248.00 us | 394.00 us | 398.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 157 | 949.00 us | on_target | 238.00 us | 393.00 us | 318.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 20 | 1.05 ms | on_target | 233.00 us | 424.00 us | 393.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 1.08 ms | on_target | 239.00 us | 461.00 us | 382.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 38 | 1.29 ms | on_target | 241.00 us | 628.00 us | 417.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 7 | 936.00 us | on_target | 245.00 us | 387.00 us | 303.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 |
| 150 | 963.00 us | on_target | 241.00 us | 357.00 us | 364.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 176 | 866.00 us | on_target | 246.00 us | 373.00 us | 246.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 |
| 169 | 1.06 ms | on_target | 248.00 us | 492.00 us | 320.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.29 ms | on_target | 241.00 us | 628.00 us | 417.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 950.00 us | on_target | 270.00 us | 539.00 us | 140.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.02 ms | on_target | 235.00 us | 523.00 us | 260.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 29 | 911.00 us | on_target | 240.00 us | 507.00 us | 164.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 37 | 972.00 us | on_target | 238.00 us | 519.00 us | 215.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 31 | 932.00 us | on_target | 236.00 us | 514.00 us | 182.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 169 | 1.06 ms | on_target | 248.00 us | 492.00 us | 320.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 30 | 987.00 us | on_target | 236.00 us | 500.00 us | 250.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 40 | 936.00 us | on_target | 240.00 us | 498.00 us | 197.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 1.02 ms | on_target | 239.00 us | 480.00 us | 304.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 168 | 1.03 ms | on_target | 253.00 us | 482.00 us | 293.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 32 | 844.00 us | on_target | 238.00 us | 495.00 us | 111.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 123 | 910.00 us | on_target | 240.00 us | 476.00 us | 194.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 170 | 912.00 us | on_target | 240.00 us | 463.00 us | 207.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 27 | 1.10 ms | on_target | 242.00 us | 496.00 us | 363.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 36 | 993.00 us | on_target | 241.00 us | 491.00 us | 260.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 171 | 968.00 us | on_target | 237.00 us | 448.00 us | 281.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 120 | 917.00 us | on_target | 241.00 us | 473.00 us | 203.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 35 | 942.00 us | on_target | 237.00 us | 490.00 us | 213.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 33 | 906.00 us | on_target | 242.00 us | 480.00 us | 183.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.29 ms | on_target | 241.00 us | 628.00 us | 417.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 950.00 us | on_target | 270.00 us | 539.00 us | 140.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.02 ms | on_target | 235.00 us | 523.00 us | 260.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 972.00 us | on_target | 238.00 us | 519.00 us | 215.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 911.00 us | on_target | 240.00 us | 507.00 us | 164.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 932.00 us | on_target | 236.00 us | 514.00 us | 182.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 987.00 us | on_target | 236.00 us | 500.00 us | 250.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 1.10 ms | on_target | 242.00 us | 496.00 us | 363.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 35 | 942.00 us | on_target | 237.00 us | 490.00 us | 213.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 32 | 844.00 us | on_target | 238.00 us | 495.00 us | 111.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 36 | 993.00 us | on_target | 241.00 us | 491.00 us | 260.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 34 | 999.00 us | on_target | 236.00 us | 479.00 us | 283.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 33 | 906.00 us | on_target | 242.00 us | 480.00 us | 183.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 40 | 936.00 us | on_target | 240.00 us | 498.00 us | 197.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 1.02 ms | on_target | 239.00 us | 480.00 us | 304.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 169 | 1.06 ms | on_target | 248.00 us | 492.00 us | 320.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 910.00 us | on_target | 240.00 us | 476.00 us | 194.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 50 | 896.00 us | on_target | 247.00 us | 474.00 us | 173.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 120 | 917.00 us | on_target | 241.00 us | 473.00 us | 203.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 111 | 904.00 us | on_target | 244.00 us | 457.00 us | 202.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
