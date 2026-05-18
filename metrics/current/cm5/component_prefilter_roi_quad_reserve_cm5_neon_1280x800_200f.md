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
| estimated_total | 2.74 ms | 2.70 ms | 3.30 ms | 4.11 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 985.52 us | 961.07 us | 1.13 ms | 1.58 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.21 ms | 1.19 ms | 1.48 ms | 1.86 ms |
| run_length_ccl_scan | 1.18 ms | 1.16 ms | 1.44 ms | 1.82 ms |
| run_length_ccl_finalize | 27.86 us | 27.04 us | 37.76 us | 63.81 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 27.86 us | 27.04 us | 37.76 us | 63.81 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 545.45 us | 531.57 us | 911.65 us | 1.50 ms |
| roi_decode | 10.73 us | 9.94 us | 21.78 us | 56.13 us |
| roi_prefilter_candidate_decode_total | 556.51 us | 541.02 us | 921.76 us | 1.52 ms |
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
| > 2.50 ms | 156 |
| > 3.00 ms | 34 |
| > 3.50 ms | 5 |
| > 4.00 ms | 1 |
| real max | 4.11 ms |
| diagnostic max without single slowest frame | 3.93 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 4 |
| ccl_bound | 11 |
| roi_bound | 4 |
| mixed | 8 |
| aggregate_under_stage_targets | 7 |
| total | 34 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 18 | 4.11 ms | mixed | 1.51 ms | 1.86 ms | 742.00 us | 3879 | 9 | 9 | 25843 | 2 | 0 | 18475 |
| 27 | 3.93 ms | mixed | 964.00 us | 1.47 ms | 1.50 ms | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 38 | 3.76 ms | mixed | 958.00 us | 1.76 ms | 1.04 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 3 | 3.55 ms | roi_bound | 982.00 us | 1.15 ms | 1.42 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 9 | 3.51 ms | mask_bound | 1.58 ms | 1.14 ms | 787.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |
| 46 | 3.49 ms | mixed | 1.50 ms | 1.45 ms | 531.00 us | 4640 | 7 | 7 | 16349 | 2 | 0 | 19906 |
| 10 | 3.45 ms | mask_bound | 1.40 ms | 1.31 ms | 737.00 us | 3236 | 9 | 9 | 24033 | 2 | 0 | 17833 |
| 28 | 3.43 ms | mixed | 1.15 ms | 1.59 ms | 686.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 20 | 3.40 ms | mixed | 961.00 us | 1.42 ms | 1.02 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 3.30 ms | ccl_bound | 966.00 us | 1.38 ms | 952.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 121 | 3.26 ms | ccl_bound | 958.00 us | 1.36 ms | 936.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 161 | 3.23 ms | roi_bound | 956.00 us | 1.20 ms | 1.07 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 169 | 3.23 ms | ccl_bound | 997.00 us | 1.41 ms | 815.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 0 | 3.21 ms | mask_bound | 1.25 ms | 1.26 ms | 696.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 13 | 3.17 ms | roi_bound | 1.04 ms | 1.12 ms | 1.01 ms | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 111 | 3.14 ms | mixed | 1.25 ms | 1.36 ms | 524.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
| 48 | 3.14 ms | mixed | 1.21 ms | 1.38 ms | 550.00 us | 5097 | 8 | 8 | 18476 | 2 | 1 | 20139 |
| 117 | 3.13 ms | aggregate_under_stage_targets | 954.00 us | 1.26 ms | 911.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 3.12 ms | ccl_bound | 958.00 us | 1.40 ms | 761.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 30 | 3.10 ms | ccl_bound | 964.00 us | 1.48 ms | 660.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 9 | 3.51 ms | mask_bound | 1.58 ms | 1.14 ms | 787.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |
| 18 | 4.11 ms | mixed | 1.51 ms | 1.86 ms | 742.00 us | 3879 | 9 | 9 | 25843 | 2 | 0 | 18475 |
| 46 | 3.49 ms | mixed | 1.50 ms | 1.45 ms | 531.00 us | 4640 | 7 | 7 | 16349 | 2 | 0 | 19906 |
| 10 | 3.45 ms | mask_bound | 1.40 ms | 1.31 ms | 737.00 us | 3236 | 9 | 9 | 24033 | 2 | 0 | 17833 |
| 111 | 3.14 ms | mixed | 1.25 ms | 1.36 ms | 524.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
| 0 | 3.21 ms | mask_bound | 1.25 ms | 1.26 ms | 696.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 48 | 3.14 ms | mixed | 1.21 ms | 1.38 ms | 550.00 us | 5097 | 8 | 8 | 18476 | 2 | 1 | 20139 |
| 130 | 3.10 ms | mask_bound | 1.16 ms | 1.17 ms | 772.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 28 | 3.43 ms | mixed | 1.15 ms | 1.59 ms | 686.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 194 | 2.66 ms | on_target | 1.13 ms | 1.17 ms | 351.00 us | 3853 | 5 | 5 | 15395 | 2 | 2 | 16914 |
| 89 | 2.63 ms | on_target | 1.09 ms | 1.12 ms | 410.00 us | 3515 | 6 | 6 | 15225 | 2 | 2 | 15013 |
| 63 | 2.72 ms | on_target | 1.09 ms | 1.22 ms | 408.00 us | 4479 | 6 | 6 | 13541 | 2 | 1 | 17805 |
| 190 | 2.58 ms | on_target | 1.08 ms | 1.09 ms | 406.00 us | 3520 | 5 | 5 | 16176 | 2 | 2 | 15737 |
| 151 | 2.93 ms | on_target | 1.07 ms | 1.05 ms | 805.00 us | 3166 | 12 | 12 | 26367 | 4 | 1 | 14787 |
| 44 | 2.94 ms | on_target | 1.07 ms | 1.27 ms | 603.00 us | 4328 | 7 | 7 | 18036 | 0 | 0 | 18720 |
| 13 | 3.17 ms | roi_bound | 1.04 ms | 1.12 ms | 1.01 ms | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 109 | 2.66 ms | on_target | 1.04 ms | 1.26 ms | 357.00 us | 4625 | 5 | 5 | 13762 | 1 | 0 | 18573 |
| 11 | 2.99 ms | on_target | 1.03 ms | 1.17 ms | 790.00 us | 3123 | 9 | 9 | 25207 | 2 | 1 | 17709 |
| 150 | 2.97 ms | on_target | 1.03 ms | 1.07 ms | 880.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 66 | 2.63 ms | on_target | 1.02 ms | 1.27 ms | 345.00 us | 5093 | 6 | 6 | 11299 | 2 | 0 | 18283 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 18 | 4.11 ms | mixed | 1.51 ms | 1.86 ms | 742.00 us | 3879 | 9 | 9 | 25843 | 2 | 0 | 18475 |
| 38 | 3.76 ms | mixed | 958.00 us | 1.76 ms | 1.04 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 65 | 3.06 ms | ccl_bound | 986.00 us | 1.73 ms | 336.00 us | 4632 | 6 | 6 | 10841 | 3 | 0 | 17702 |
| 29 | 3.06 ms | ccl_bound | 1.01 ms | 1.61 ms | 434.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 28 | 3.43 ms | mixed | 1.15 ms | 1.59 ms | 686.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 39 | 2.90 ms | on_target | 959.00 us | 1.58 ms | 358.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 37 | 3.04 ms | ccl_bound | 960.00 us | 1.53 ms | 546.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 33 | 2.96 ms | on_target | 958.00 us | 1.53 ms | 472.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 31 | 2.96 ms | on_target | 971.00 us | 1.50 ms | 479.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 3.10 ms | ccl_bound | 964.00 us | 1.48 ms | 660.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 36 | 3.08 ms | ccl_bound | 956.00 us | 1.47 ms | 659.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 27 | 3.93 ms | mixed | 964.00 us | 1.47 ms | 1.50 ms | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 32 | 2.71 ms | on_target | 961.00 us | 1.46 ms | 287.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 46 | 3.49 ms | mixed | 1.50 ms | 1.45 ms | 531.00 us | 4640 | 7 | 7 | 16349 | 2 | 0 | 19906 |
| 35 | 2.96 ms | on_target | 970.00 us | 1.45 ms | 541.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 40 | 2.91 ms | on_target | 949.00 us | 1.45 ms | 512.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 34 | 3.10 ms | ccl_bound | 968.00 us | 1.43 ms | 702.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 20 | 3.40 ms | mixed | 961.00 us | 1.42 ms | 1.02 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 169 | 3.23 ms | ccl_bound | 997.00 us | 1.41 ms | 815.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 124 | 3.12 ms | ccl_bound | 958.00 us | 1.40 ms | 761.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 27 | 3.93 ms | mixed | 964.00 us | 1.47 ms | 1.50 ms | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 3 | 3.55 ms | roi_bound | 982.00 us | 1.15 ms | 1.42 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 161 | 3.23 ms | roi_bound | 956.00 us | 1.20 ms | 1.07 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 199 | 3.09 ms | roi_bound | 943.00 us | 1.10 ms | 1.05 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 38 | 3.76 ms | mixed | 958.00 us | 1.76 ms | 1.04 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 20 | 3.40 ms | mixed | 961.00 us | 1.42 ms | 1.02 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 13 | 3.17 ms | roi_bound | 1.04 ms | 1.12 ms | 1.01 ms | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 49 | 3.30 ms | ccl_bound | 966.00 us | 1.38 ms | 952.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 121 | 3.26 ms | ccl_bound | 958.00 us | 1.36 ms | 936.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 117 | 3.13 ms | aggregate_under_stage_targets | 954.00 us | 1.26 ms | 911.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 160 | 3.06 ms | aggregate_under_stage_targets | 951.00 us | 1.21 ms | 898.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 150 | 2.97 ms | on_target | 1.03 ms | 1.07 ms | 880.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 153 | 3.08 ms | aggregate_under_stage_targets | 966.00 us | 1.28 ms | 826.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 191 | 2.90 ms | on_target | 1.00 ms | 1.07 ms | 818.00 us | 3270 | 7 | 7 | 26530 | 2 | 2 | 15570 |
| 169 | 3.23 ms | ccl_bound | 997.00 us | 1.41 ms | 815.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 163 | 2.92 ms | on_target | 969.00 us | 1.14 ms | 812.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 |
| 70 | 2.95 ms | on_target | 956.00 us | 1.18 ms | 807.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 |
| 151 | 2.93 ms | on_target | 1.07 ms | 1.05 ms | 805.00 us | 3166 | 12 | 12 | 26367 | 4 | 1 | 14787 |
| 77 | 2.78 ms | on_target | 944.00 us | 1.04 ms | 803.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 |
| 116 | 3.04 ms | aggregate_under_stage_targets | 960.00 us | 1.28 ms | 798.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.26 ms | ccl_bound | 958.00 us | 1.36 ms | 936.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 3 | 3.55 ms | roi_bound | 982.00 us | 1.15 ms | 1.42 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 117 | 3.13 ms | aggregate_under_stage_targets | 954.00 us | 1.26 ms | 911.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 3.12 ms | ccl_bound | 958.00 us | 1.40 ms | 761.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 130 | 3.10 ms | mask_bound | 1.16 ms | 1.17 ms | 772.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 126 | 2.85 ms | on_target | 959.00 us | 1.21 ms | 681.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 |
| 116 | 3.04 ms | aggregate_under_stage_targets | 960.00 us | 1.28 ms | 798.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 161 | 3.23 ms | roi_bound | 956.00 us | 1.20 ms | 1.07 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 131 | 2.69 ms | on_target | 967.00 us | 1.07 ms | 649.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 |
| 199 | 3.09 ms | roi_bound | 943.00 us | 1.10 ms | 1.05 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 160 | 3.06 ms | aggregate_under_stage_targets | 951.00 us | 1.21 ms | 898.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 13 | 3.17 ms | roi_bound | 1.04 ms | 1.12 ms | 1.01 ms | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 157 | 2.92 ms | on_target | 955.00 us | 1.17 ms | 793.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 20 | 3.40 ms | mixed | 961.00 us | 1.42 ms | 1.02 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 3.30 ms | ccl_bound | 966.00 us | 1.38 ms | 952.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 38 | 3.76 ms | mixed | 958.00 us | 1.76 ms | 1.04 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 7 | 2.82 ms | on_target | 963.00 us | 1.10 ms | 753.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 |
| 150 | 2.97 ms | on_target | 1.03 ms | 1.07 ms | 880.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 176 | 2.65 ms | on_target | 950.00 us | 1.08 ms | 612.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 |
| 169 | 3.23 ms | ccl_bound | 997.00 us | 1.41 ms | 815.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.76 ms | mixed | 958.00 us | 1.76 ms | 1.04 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 2.90 ms | on_target | 959.00 us | 1.58 ms | 358.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 3.43 ms | mixed | 1.15 ms | 1.59 ms | 686.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 29 | 3.06 ms | ccl_bound | 1.01 ms | 1.61 ms | 434.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 37 | 3.04 ms | ccl_bound | 960.00 us | 1.53 ms | 546.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 31 | 2.96 ms | on_target | 971.00 us | 1.50 ms | 479.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 169 | 3.23 ms | ccl_bound | 997.00 us | 1.41 ms | 815.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 30 | 3.10 ms | ccl_bound | 964.00 us | 1.48 ms | 660.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 40 | 2.91 ms | on_target | 949.00 us | 1.45 ms | 512.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 3.12 ms | ccl_bound | 958.00 us | 1.40 ms | 761.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 168 | 3.04 ms | ccl_bound | 968.00 us | 1.36 ms | 705.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 32 | 2.71 ms | on_target | 961.00 us | 1.46 ms | 287.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 123 | 2.84 ms | on_target | 958.00 us | 1.40 ms | 485.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 170 | 2.94 ms | on_target | 1.01 ms | 1.35 ms | 574.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 27 | 3.93 ms | mixed | 964.00 us | 1.47 ms | 1.50 ms | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 36 | 3.08 ms | ccl_bound | 956.00 us | 1.47 ms | 659.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 171 | 3.02 ms | aggregate_under_stage_targets | 973.00 us | 1.33 ms | 714.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 120 | 2.87 ms | on_target | 954.00 us | 1.40 ms | 516.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 35 | 2.96 ms | on_target | 970.00 us | 1.45 ms | 541.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 33 | 2.96 ms | on_target | 958.00 us | 1.53 ms | 472.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.76 ms | mixed | 958.00 us | 1.76 ms | 1.04 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 2.90 ms | on_target | 959.00 us | 1.58 ms | 358.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 3.43 ms | mixed | 1.15 ms | 1.59 ms | 686.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 3.04 ms | ccl_bound | 960.00 us | 1.53 ms | 546.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 3.06 ms | ccl_bound | 1.01 ms | 1.61 ms | 434.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 2.96 ms | on_target | 971.00 us | 1.50 ms | 479.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 3.10 ms | ccl_bound | 964.00 us | 1.48 ms | 660.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 3.93 ms | mixed | 964.00 us | 1.47 ms | 1.50 ms | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 35 | 2.96 ms | on_target | 970.00 us | 1.45 ms | 541.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 32 | 2.71 ms | on_target | 961.00 us | 1.46 ms | 287.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 36 | 3.08 ms | ccl_bound | 956.00 us | 1.47 ms | 659.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 34 | 3.10 ms | ccl_bound | 968.00 us | 1.43 ms | 702.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 33 | 2.96 ms | on_target | 958.00 us | 1.53 ms | 472.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 40 | 2.91 ms | on_target | 949.00 us | 1.45 ms | 512.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 3.12 ms | ccl_bound | 958.00 us | 1.40 ms | 761.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 169 | 3.23 ms | ccl_bound | 997.00 us | 1.41 ms | 815.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 2.84 ms | on_target | 958.00 us | 1.40 ms | 485.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 50 | 2.80 ms | on_target | 966.00 us | 1.39 ms | 443.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 120 | 2.87 ms | on_target | 954.00 us | 1.40 ms | 516.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 111 | 3.14 ms | mixed | 1.25 ms | 1.36 ms | 524.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
