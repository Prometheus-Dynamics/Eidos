# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw`
- size: 1280x800
- frames: 200
- prefilter: roi_ccl=run_length, mask_mode=box_local_high_pass, roi_contour_algorithm=suzuki_external, roi_report_mode=fast_no_report, min_width=20, min_height=20, min_area=300, max_area=4294967295, min_extent_percent=15, max_extent_percent=90, min_aspect_x100=0, max_aspect_x100=300, roi_pad=2, roi_pad_max=2, roi_pad_divisor=8, merge_gap=0, max_rois=18446744073709551615, mask_row_bands=1, ccl_bands=4

| Diagnostic Feature | Active |
| --- | ---: |
| ccl-substage-timing | true |
| threshold-substage-timing | false |

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| estimated_total | 8.83 ms | 8.78 ms | 10.66 ms | 12.68 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 982.78 us | 1.20 ms | 1.45 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 7.27 ms | 7.20 ms | 9.11 ms | 10.84 ms |
| run_length_ccl_scan | 6.89 ms | 6.82 ms | 8.61 ms | 10.50 ms |
| run_length_ccl_finalize | 383.42 us | 373.37 us | 535.15 us | 691.22 us |
| run_length_row_scan | 1.14 ms | 1.13 ms | 1.38 ms | 1.56 ms |
| run_length_run_emit | 712.67 us | 706.59 us | 892.29 us | 1.03 ms |
| run_length_overlap_resolve | 803.83 us | 797.13 us | 1.01 ms | 1.18 ms |
| run_length_component_stats | 798.17 us | 792.23 us | 994.67 us | 1.23 ms |
| run_length_filter | 168.16 us | 164.44 us | 235.71 us | 304.26 us |
| run_length_final_compact | 215.25 us | 208.93 us | 299.51 us | 386.96 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 548.75 us | 544.15 us | 914.63 us | 1.48 ms |
| roi_decode | 11.36 us | 10.85 us | 20.78 us | 27.63 us |
| roi_prefilter_candidate_decode_total | 560.52 us | 556.26 us | 925.37 us | 1.49 ms |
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
| > 2.50 ms | 200 |
| > 3.00 ms | 200 |
| > 3.50 ms | 200 |
| > 4.00 ms | 200 |
| real max | 12.68 ms |
| diagnostic max without single slowest frame | 12.42 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 0 |
| ccl_bound | 182 |
| roi_bound | 0 |
| mixed | 18 |
| aggregate_under_stage_targets | 0 |
| total | 200 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 12.68 ms | mixed | 976.00 us | 10.65 ms | 1.05 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 22 | 12.42 ms | ccl_bound | 1.00 ms | 10.84 ms | 582.00 us | 3582 | 7 | 7 | 16498 | 0 | 0 | 17497 |
| 28 | 11.52 ms | ccl_bound | 975.00 us | 9.74 ms | 807.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 27 | 11.11 ms | ccl_bound | 983.00 us | 9.21 ms | 915.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 39 | 11.09 ms | ccl_bound | 964.00 us | 9.76 ms | 365.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 37 | 11.06 ms | ccl_bound | 983.00 us | 9.53 ms | 550.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 10.88 ms | ccl_bound | 992.00 us | 9.44 ms | 443.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 30 | 10.82 ms | ccl_bound | 994.00 us | 9.20 ms | 629.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 31 | 10.73 ms | ccl_bound | 976.00 us | 9.29 ms | 463.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 34 | 10.66 ms | ccl_bound | 978.00 us | 8.94 ms | 745.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 35 | 10.65 ms | ccl_bound | 986.00 us | 9.11 ms | 554.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 36 | 10.62 ms | ccl_bound | 986.00 us | 8.97 ms | 663.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 40 | 10.61 ms | ccl_bound | 1.10 ms | 8.99 ms | 518.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 169 | 10.51 ms | ccl_bound | 974.00 us | 8.68 ms | 850.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 124 | 10.43 ms | ccl_bound | 993.00 us | 8.66 ms | 778.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 33 | 10.39 ms | ccl_bound | 973.00 us | 8.95 ms | 468.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 32 | 10.33 ms | ccl_bound | 983.00 us | 9.06 ms | 286.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 49 | 10.32 ms | ccl_bound | 988.00 us | 8.38 ms | 954.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 121 | 10.18 ms | ccl_bound | 1.00 ms | 8.23 ms | 944.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 47 | 10.18 ms | mixed | 1.45 ms | 8.12 ms | 611.00 us | 4780 | 8 | 8 | 20622 | 2 | 1 | 19770 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 60 | 9.62 ms | mixed | 1.45 ms | 7.69 ms | 482.00 us | 4761 | 6 | 6 | 15492 | 2 | 0 | 18562 |
| 47 | 10.18 ms | mixed | 1.45 ms | 8.12 ms | 611.00 us | 4780 | 8 | 8 | 20622 | 2 | 1 | 19770 |
| 67 | 9.47 ms | mixed | 1.44 ms | 7.71 ms | 312.00 us | 5309 | 6 | 6 | 11115 | 3 | 1 | 18534 |
| 126 | 9.34 ms | mixed | 1.40 ms | 7.23 ms | 711.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 |
| 16 | 8.77 ms | mixed | 1.36 ms | 6.86 ms | 556.00 us | 3090 | 8 | 8 | 17698 | 0 | 0 | 16747 |
| 177 | 8.78 ms | mixed | 1.35 ms | 6.89 ms | 526.00 us | 3692 | 8 | 8 | 20333 | 4 | 1 | 16612 |
| 170 | 10.15 ms | mixed | 1.31 ms | 8.30 ms | 544.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 0 | 9.71 ms | mixed | 1.22 ms | 7.79 ms | 701.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 98 | 7.34 ms | mixed | 1.22 ms | 5.78 ms | 348.00 us | 3295 | 6 | 6 | 14131 | 2 | 2 | 13814 |
| 9 | 9.01 ms | mixed | 1.20 ms | 7.00 ms | 805.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |
| 149 | 7.85 ms | mixed | 1.19 ms | 6.08 ms | 577.00 us | 3189 | 7 | 7 | 22281 | 3 | 1 | 14648 |
| 184 | 8.51 ms | mixed | 1.13 ms | 7.02 ms | 362.00 us | 4119 | 5 | 5 | 14137 | 2 | 1 | 16974 |
| 2 | 8.86 ms | mixed | 1.10 ms | 7.36 ms | 398.00 us | 2968 | 6 | 6 | 12247 | 2 | 0 | 18127 |
| 90 | 8.25 ms | ccl_bound | 1.10 ms | 6.53 ms | 627.00 us | 3868 | 6 | 6 | 21176 | 2 | 1 | 15696 |
| 40 | 10.61 ms | ccl_bound | 1.10 ms | 8.99 ms | 518.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 133 | 7.21 ms | ccl_bound | 1.07 ms | 5.71 ms | 436.00 us | 2872 | 6 | 6 | 16734 | 2 | 2 | 13652 |
| 41 | 9.64 ms | ccl_bound | 1.04 ms | 8.31 ms | 291.00 us | 5428 | 5 | 5 | 8385 | 0 | 0 | 20105 |
| 11 | 8.94 ms | ccl_bound | 1.03 ms | 7.16 ms | 735.00 us | 3123 | 9 | 9 | 25207 | 2 | 1 | 17709 |
| 53 | 10.00 ms | ccl_bound | 1.03 ms | 8.41 ms | 553.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 |
| 23 | 8.60 ms | ccl_bound | 1.03 ms | 7.08 ms | 487.00 us | 3466 | 8 | 8 | 14866 | 0 | 0 | 17400 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 22 | 12.42 ms | ccl_bound | 1.00 ms | 10.84 ms | 582.00 us | 3582 | 7 | 7 | 16498 | 0 | 0 | 17497 |
| 38 | 12.68 ms | mixed | 976.00 us | 10.65 ms | 1.05 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 11.09 ms | ccl_bound | 964.00 us | 9.76 ms | 365.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 11.52 ms | ccl_bound | 975.00 us | 9.74 ms | 807.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 11.06 ms | ccl_bound | 983.00 us | 9.53 ms | 550.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 10.88 ms | ccl_bound | 992.00 us | 9.44 ms | 443.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 10.73 ms | ccl_bound | 976.00 us | 9.29 ms | 463.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 27 | 11.11 ms | ccl_bound | 983.00 us | 9.21 ms | 915.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 30 | 10.82 ms | ccl_bound | 994.00 us | 9.20 ms | 629.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 35 | 10.65 ms | ccl_bound | 986.00 us | 9.11 ms | 554.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 32 | 10.33 ms | ccl_bound | 983.00 us | 9.06 ms | 286.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 40 | 10.61 ms | ccl_bound | 1.10 ms | 8.99 ms | 518.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 36 | 10.62 ms | ccl_bound | 986.00 us | 8.97 ms | 663.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 33 | 10.39 ms | ccl_bound | 973.00 us | 8.95 ms | 468.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 34 | 10.66 ms | ccl_bound | 978.00 us | 8.94 ms | 745.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 169 | 10.51 ms | ccl_bound | 974.00 us | 8.68 ms | 850.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 124 | 10.43 ms | ccl_bound | 993.00 us | 8.66 ms | 778.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 123 | 10.04 ms | ccl_bound | 987.00 us | 8.56 ms | 498.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 120 | 10.05 ms | ccl_bound | 1.01 ms | 8.51 ms | 531.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 50 | 9.88 ms | ccl_bound | 975.00 us | 8.47 ms | 440.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 9.68 ms | mixed | 1.00 ms | 7.20 ms | 1.48 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 199 | 8.63 ms | mixed | 1.01 ms | 6.54 ms | 1.07 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 161 | 9.28 ms | mixed | 970.00 us | 7.24 ms | 1.07 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 38 | 12.68 ms | mixed | 976.00 us | 10.65 ms | 1.05 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 20 | 10.02 ms | mixed | 984.00 us | 8.03 ms | 1.01 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 13 | 8.83 ms | ccl_bound | 975.00 us | 6.87 ms | 993.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 49 | 10.32 ms | ccl_bound | 988.00 us | 8.38 ms | 954.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 121 | 10.18 ms | ccl_bound | 1.00 ms | 8.23 ms | 944.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 27 | 11.11 ms | ccl_bound | 983.00 us | 9.21 ms | 915.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 117 | 9.55 ms | ccl_bound | 970.00 us | 7.66 ms | 914.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 160 | 9.19 ms | ccl_bound | 987.00 us | 7.30 ms | 894.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 150 | 8.08 ms | ccl_bound | 998.00 us | 6.22 ms | 860.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 169 | 10.51 ms | ccl_bound | 974.00 us | 8.68 ms | 850.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 163 | 8.68 ms | ccl_bound | 1.02 ms | 6.83 ms | 837.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 |
| 191 | 8.23 ms | ccl_bound | 999.00 us | 6.41 ms | 830.00 us | 3270 | 7 | 7 | 26530 | 2 | 2 | 15570 |
| 153 | 9.52 ms | ccl_bound | 978.00 us | 7.72 ms | 823.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 77 | 7.87 ms | ccl_bound | 975.00 us | 6.09 ms | 809.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 |
| 28 | 11.52 ms | ccl_bound | 975.00 us | 9.74 ms | 807.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 116 | 9.62 ms | ccl_bound | 982.00 us | 7.83 ms | 807.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 9 | 9.01 ms | mixed | 1.20 ms | 7.00 ms | 805.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 10.18 ms | ccl_bound | 1.00 ms | 8.23 ms | 944.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 3 | 9.68 ms | mixed | 1.00 ms | 7.20 ms | 1.48 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 117 | 9.55 ms | ccl_bound | 970.00 us | 7.66 ms | 914.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 10.43 ms | ccl_bound | 993.00 us | 8.66 ms | 778.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 130 | 8.34 ms | ccl_bound | 973.00 us | 6.61 ms | 756.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 126 | 9.34 ms | mixed | 1.40 ms | 7.23 ms | 711.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 |
| 116 | 9.62 ms | ccl_bound | 982.00 us | 7.83 ms | 807.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 161 | 9.28 ms | mixed | 970.00 us | 7.24 ms | 1.07 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 131 | 7.92 ms | ccl_bound | 977.00 us | 6.27 ms | 666.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 |
| 199 | 8.63 ms | mixed | 1.01 ms | 6.54 ms | 1.07 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 160 | 9.19 ms | ccl_bound | 987.00 us | 7.30 ms | 894.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 13 | 8.83 ms | ccl_bound | 975.00 us | 6.87 ms | 993.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 157 | 8.78 ms | ccl_bound | 1.03 ms | 6.95 ms | 801.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 20 | 10.02 ms | mixed | 984.00 us | 8.03 ms | 1.01 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 10.32 ms | ccl_bound | 988.00 us | 8.38 ms | 954.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 38 | 12.68 ms | mixed | 976.00 us | 10.65 ms | 1.05 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 7 | 8.52 ms | ccl_bound | 973.00 us | 6.80 ms | 752.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 |
| 150 | 8.08 ms | ccl_bound | 998.00 us | 6.22 ms | 860.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 176 | 8.16 ms | ccl_bound | 987.00 us | 6.54 ms | 638.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 |
| 169 | 10.51 ms | ccl_bound | 974.00 us | 8.68 ms | 850.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 12.68 ms | mixed | 976.00 us | 10.65 ms | 1.05 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 11.09 ms | ccl_bound | 964.00 us | 9.76 ms | 365.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 11.52 ms | ccl_bound | 975.00 us | 9.74 ms | 807.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 29 | 10.88 ms | ccl_bound | 992.00 us | 9.44 ms | 443.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 37 | 11.06 ms | ccl_bound | 983.00 us | 9.53 ms | 550.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 31 | 10.73 ms | ccl_bound | 976.00 us | 9.29 ms | 463.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 169 | 10.51 ms | ccl_bound | 974.00 us | 8.68 ms | 850.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 30 | 10.82 ms | ccl_bound | 994.00 us | 9.20 ms | 629.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 40 | 10.61 ms | ccl_bound | 1.10 ms | 8.99 ms | 518.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 10.43 ms | ccl_bound | 993.00 us | 8.66 ms | 778.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 168 | 10.13 ms | ccl_bound | 980.00 us | 8.44 ms | 708.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 32 | 10.33 ms | ccl_bound | 983.00 us | 9.06 ms | 286.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 123 | 10.04 ms | ccl_bound | 987.00 us | 8.56 ms | 498.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 170 | 10.15 ms | mixed | 1.31 ms | 8.30 ms | 544.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 27 | 11.11 ms | ccl_bound | 983.00 us | 9.21 ms | 915.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 36 | 10.62 ms | ccl_bound | 986.00 us | 8.97 ms | 663.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 171 | 9.81 ms | ccl_bound | 994.00 us | 8.09 ms | 719.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 120 | 10.05 ms | ccl_bound | 1.01 ms | 8.51 ms | 531.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 35 | 10.65 ms | ccl_bound | 986.00 us | 9.11 ms | 554.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 33 | 10.39 ms | ccl_bound | 973.00 us | 8.95 ms | 468.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 12.68 ms | mixed | 976.00 us | 10.65 ms | 1.05 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 11.09 ms | ccl_bound | 964.00 us | 9.76 ms | 365.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 11.52 ms | ccl_bound | 975.00 us | 9.74 ms | 807.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 11.06 ms | ccl_bound | 983.00 us | 9.53 ms | 550.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 10.88 ms | ccl_bound | 992.00 us | 9.44 ms | 443.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 10.73 ms | ccl_bound | 976.00 us | 9.29 ms | 463.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 10.82 ms | ccl_bound | 994.00 us | 9.20 ms | 629.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 11.11 ms | ccl_bound | 983.00 us | 9.21 ms | 915.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 35 | 10.65 ms | ccl_bound | 986.00 us | 9.11 ms | 554.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 32 | 10.33 ms | ccl_bound | 983.00 us | 9.06 ms | 286.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 36 | 10.62 ms | ccl_bound | 986.00 us | 8.97 ms | 663.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 34 | 10.66 ms | ccl_bound | 978.00 us | 8.94 ms | 745.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 33 | 10.39 ms | ccl_bound | 973.00 us | 8.95 ms | 468.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 40 | 10.61 ms | ccl_bound | 1.10 ms | 8.99 ms | 518.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 10.43 ms | ccl_bound | 993.00 us | 8.66 ms | 778.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 169 | 10.51 ms | ccl_bound | 974.00 us | 8.68 ms | 850.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 10.04 ms | ccl_bound | 987.00 us | 8.56 ms | 498.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 50 | 9.88 ms | ccl_bound | 975.00 us | 8.47 ms | 440.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 120 | 10.05 ms | ccl_bound | 1.01 ms | 8.51 ms | 531.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 111 | 9.95 ms | ccl_bound | 980.00 us | 8.45 ms | 522.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
