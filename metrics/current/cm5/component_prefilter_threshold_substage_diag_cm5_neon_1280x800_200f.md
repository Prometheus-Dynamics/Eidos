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
| threshold-substage-timing | true |

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| estimated_total | 2.87 ms | 2.83 ms | 3.37 ms | 6.73 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.11 ms | 1.10 ms | 1.20 ms | 1.79 ms |
| mask_prep_column_init | 1.57 us | 1.48 us | 2.56 us | 5.91 us |
| mask_prep_column_update | 250.30 us | 241.50 us | 291.86 us | 444.12 us |
| mask_prep_threshold_rows | 767.39 us | 758.26 us | 805.83 us | 1.40 ms |
| run_length_ccl_no_label_image | 1.20 ms | 1.18 ms | 1.45 ms | 2.43 ms |
| run_length_ccl_scan | 1.17 ms | 1.16 ms | 1.42 ms | 2.39 ms |
| run_length_ccl_finalize | 26.28 us | 25.89 us | 35.15 us | 62.89 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.28 us | 25.89 us | 35.15 us | 62.89 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 558.61 us | 523.54 us | 936.06 us | 4.28 ms |
| roi_decode | 10.88 us | 10.09 us | 21.37 us | 48.54 us |
| roi_prefilter_candidate_decode_total | 569.88 us | 537.52 us | 947.04 us | 4.29 ms |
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
| > 2.50 ms | 183 |
| > 3.00 ms | 44 |
| > 3.50 ms | 5 |
| > 4.00 ms | 3 |
| real max | 6.73 ms |
| diagnostic max without single slowest frame | 4.96 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 10 |
| ccl_bound | 8 |
| roi_bound | 2 |
| mixed | 12 |
| aggregate_under_stage_targets | 12 |
| total | 44 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 55 | 6.73 ms | mixed | 1.09 ms | 1.36 ms | 4.28 ms | 5482 | 9 | 9 | 18187 | 2 | 1 | 19908 |
| 19 | 4.96 ms | mixed | 1.79 ms | 2.43 ms | 739.00 us | 4210 | 9 | 9 | 26825 | 2 | 1 | 19270 |
| 38 | 4.19 ms | mixed | 1.12 ms | 1.95 ms | 1.12 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 3 | 3.72 ms | mixed | 1.11 ms | 1.15 ms | 1.46 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 20 | 3.51 ms | mixed | 1.13 ms | 1.37 ms | 1.01 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 117 | 3.48 ms | mixed | 1.13 ms | 1.33 ms | 1.02 ms | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 27 | 3.46 ms | mixed | 1.10 ms | 1.46 ms | 899.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 121 | 3.39 ms | mask_bound | 1.11 ms | 1.34 ms | 936.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 49 | 3.38 ms | aggregate_under_stage_targets | 1.09 ms | 1.35 ms | 939.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 0 | 3.37 ms | mask_bound | 1.36 ms | 1.26 ms | 740.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 161 | 3.35 ms | roi_bound | 1.09 ms | 1.19 ms | 1.07 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 28 | 3.35 ms | mixed | 1.14 ms | 1.53 ms | 669.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 169 | 3.28 ms | ccl_bound | 1.09 ms | 1.39 ms | 796.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 116 | 3.26 ms | mask_bound | 1.16 ms | 1.29 ms | 814.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 124 | 3.25 ms | ccl_bound | 1.08 ms | 1.40 ms | 763.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 37 | 3.25 ms | mixed | 1.16 ms | 1.54 ms | 555.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 34 | 3.24 ms | ccl_bound | 1.09 ms | 1.41 ms | 729.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 199 | 3.22 ms | roi_bound | 1.09 ms | 1.07 ms | 1.06 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 57 | 3.19 ms | mask_bound | 1.43 ms | 1.25 ms | 506.00 us | 4514 | 7 | 7 | 16769 | 2 | 1 | 17871 |
| 153 | 3.18 ms | aggregate_under_stage_targets | 1.09 ms | 1.28 ms | 820.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 19 | 4.96 ms | mixed | 1.79 ms | 2.43 ms | 739.00 us | 4210 | 9 | 9 | 26825 | 2 | 1 | 19270 |
| 57 | 3.19 ms | mask_bound | 1.43 ms | 1.25 ms | 506.00 us | 4514 | 7 | 7 | 16769 | 2 | 1 | 17871 |
| 196 | 2.90 ms | on_target | 1.43 ms | 1.21 ms | 268.00 us | 4200 | 4 | 4 | 13609 | 2 | 2 | 17430 |
| 0 | 3.37 ms | mask_bound | 1.36 ms | 1.26 ms | 740.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 137 | 2.88 ms | on_target | 1.32 ms | 1.15 ms | 409.00 us | 3830 | 6 | 6 | 18881 | 2 | 2 | 15809 |
| 2 | 2.93 ms | on_target | 1.32 ms | 1.22 ms | 395.00 us | 2968 | 6 | 6 | 12247 | 2 | 0 | 18127 |
| 76 | 2.83 ms | on_target | 1.28 ms | 1.08 ms | 462.00 us | 3682 | 8 | 8 | 17426 | 2 | 2 | 14557 |
| 97 | 2.94 ms | on_target | 1.27 ms | 1.06 ms | 600.00 us | 3542 | 9 | 9 | 21375 | 2 | 1 | 14285 |
| 141 | 2.66 ms | on_target | 1.21 ms | 1.22 ms | 222.00 us | 4923 | 3 | 3 | 10019 | 2 | 2 | 17183 |
| 175 | 2.82 ms | on_target | 1.20 ms | 1.15 ms | 468.00 us | 3682 | 8 | 8 | 18684 | 3 | 1 | 16171 |
| 116 | 3.26 ms | mask_bound | 1.16 ms | 1.29 ms | 814.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 140 | 2.80 ms | on_target | 1.16 ms | 1.32 ms | 320.00 us | 5605 | 4 | 4 | 11681 | 1 | 1 | 18954 |
| 37 | 3.25 ms | mixed | 1.16 ms | 1.54 ms | 555.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 42 | 2.93 ms | on_target | 1.15 ms | 1.27 ms | 506.00 us | 4747 | 7 | 7 | 14681 | 0 | 0 | 19010 |
| 155 | 3.18 ms | mask_bound | 1.14 ms | 1.30 ms | 736.00 us | 5415 | 10 | 10 | 27279 | 4 | 1 | 18632 |
| 28 | 3.35 ms | mixed | 1.14 ms | 1.53 ms | 669.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 139 | 2.75 ms | on_target | 1.14 ms | 1.29 ms | 318.00 us | 5458 | 5 | 5 | 13406 | 3 | 1 | 18738 |
| 78 | 2.65 ms | on_target | 1.14 ms | 1.06 ms | 443.00 us | 3990 | 7 | 7 | 16200 | 2 | 1 | 15185 |
| 1 | 2.90 ms | on_target | 1.14 ms | 1.22 ms | 538.00 us | 3159 | 8 | 8 | 17073 | 3 | 0 | 18680 |
| 77 | 2.98 ms | on_target | 1.14 ms | 1.03 ms | 816.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 19 | 4.96 ms | mixed | 1.79 ms | 2.43 ms | 739.00 us | 4210 | 9 | 9 | 26825 | 2 | 1 | 19270 |
| 38 | 4.19 ms | mixed | 1.12 ms | 1.95 ms | 1.12 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 3.05 ms | mixed | 1.11 ms | 1.58 ms | 364.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 37 | 3.25 ms | mixed | 1.16 ms | 1.54 ms | 555.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 28 | 3.35 ms | mixed | 1.14 ms | 1.53 ms | 669.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 31 | 3.04 ms | ccl_bound | 1.08 ms | 1.50 ms | 459.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 29 | 3.02 ms | mixed | 1.11 ms | 1.49 ms | 420.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 30 | 3.18 ms | ccl_bound | 1.10 ms | 1.46 ms | 620.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 3.46 ms | mixed | 1.10 ms | 1.46 ms | 899.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 32 | 2.82 ms | on_target | 1.08 ms | 1.45 ms | 286.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 40 | 3.07 ms | mixed | 1.11 ms | 1.44 ms | 518.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 35 | 3.08 ms | ccl_bound | 1.10 ms | 1.44 ms | 538.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 36 | 3.18 ms | ccl_bound | 1.10 ms | 1.43 ms | 653.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 33 | 2.98 ms | on_target | 1.09 ms | 1.42 ms | 463.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 34 | 3.24 ms | ccl_bound | 1.09 ms | 1.41 ms | 729.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 124 | 3.25 ms | ccl_bound | 1.08 ms | 1.40 ms | 763.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 169 | 3.28 ms | ccl_bound | 1.09 ms | 1.39 ms | 796.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 2.98 ms | on_target | 1.10 ms | 1.39 ms | 488.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 20 | 3.51 ms | mixed | 1.13 ms | 1.37 ms | 1.01 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 120 | 2.99 ms | on_target | 1.11 ms | 1.37 ms | 516.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 55 | 6.73 ms | mixed | 1.09 ms | 1.36 ms | 4.28 ms | 5482 | 9 | 9 | 18187 | 2 | 1 | 19908 |
| 3 | 3.72 ms | mixed | 1.11 ms | 1.15 ms | 1.46 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 38 | 4.19 ms | mixed | 1.12 ms | 1.95 ms | 1.12 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 161 | 3.35 ms | roi_bound | 1.09 ms | 1.19 ms | 1.07 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 199 | 3.22 ms | roi_bound | 1.09 ms | 1.07 ms | 1.06 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 117 | 3.48 ms | mixed | 1.13 ms | 1.33 ms | 1.02 ms | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 20 | 3.51 ms | mixed | 1.13 ms | 1.37 ms | 1.01 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 13 | 3.17 ms | aggregate_under_stage_targets | 1.09 ms | 1.09 ms | 990.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 49 | 3.38 ms | aggregate_under_stage_targets | 1.09 ms | 1.35 ms | 939.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 121 | 3.39 ms | mask_bound | 1.11 ms | 1.34 ms | 936.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 27 | 3.46 ms | mixed | 1.10 ms | 1.46 ms | 899.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 160 | 3.18 ms | aggregate_under_stage_targets | 1.09 ms | 1.21 ms | 885.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 150 | 2.97 ms | on_target | 1.08 ms | 1.04 ms | 845.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 153 | 3.18 ms | aggregate_under_stage_targets | 1.09 ms | 1.28 ms | 820.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 77 | 2.98 ms | on_target | 1.14 ms | 1.03 ms | 816.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 |
| 116 | 3.26 ms | mask_bound | 1.16 ms | 1.29 ms | 814.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 163 | 3.06 ms | mask_bound | 1.11 ms | 1.14 ms | 811.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 |
| 157 | 3.08 ms | mask_bound | 1.11 ms | 1.18 ms | 797.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 169 | 3.28 ms | ccl_bound | 1.09 ms | 1.39 ms | 796.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 70 | 3.06 ms | aggregate_under_stage_targets | 1.10 ms | 1.17 ms | 788.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.39 ms | mask_bound | 1.11 ms | 1.34 ms | 936.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 3 | 3.72 ms | mixed | 1.11 ms | 1.15 ms | 1.46 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 117 | 3.48 ms | mixed | 1.13 ms | 1.33 ms | 1.02 ms | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 3.25 ms | ccl_bound | 1.08 ms | 1.40 ms | 763.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 130 | 2.96 ms | on_target | 1.08 ms | 1.12 ms | 749.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 126 | 2.97 ms | on_target | 1.09 ms | 1.20 ms | 678.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 |
| 116 | 3.26 ms | mask_bound | 1.16 ms | 1.29 ms | 814.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 161 | 3.35 ms | roi_bound | 1.09 ms | 1.19 ms | 1.07 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 131 | 2.80 ms | on_target | 1.09 ms | 1.06 ms | 634.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 |
| 199 | 3.22 ms | roi_bound | 1.09 ms | 1.07 ms | 1.06 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 160 | 3.18 ms | aggregate_under_stage_targets | 1.09 ms | 1.21 ms | 885.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 13 | 3.17 ms | aggregate_under_stage_targets | 1.09 ms | 1.09 ms | 990.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 157 | 3.08 ms | mask_bound | 1.11 ms | 1.18 ms | 797.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 20 | 3.51 ms | mixed | 1.13 ms | 1.37 ms | 1.01 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 3.38 ms | aggregate_under_stage_targets | 1.09 ms | 1.35 ms | 939.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 38 | 4.19 ms | mixed | 1.12 ms | 1.95 ms | 1.12 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 7 | 2.94 ms | on_target | 1.11 ms | 1.08 ms | 748.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 |
| 150 | 2.97 ms | on_target | 1.08 ms | 1.04 ms | 845.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 176 | 2.83 ms | on_target | 1.11 ms | 1.10 ms | 622.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 |
| 169 | 3.28 ms | ccl_bound | 1.09 ms | 1.39 ms | 796.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 4.19 ms | mixed | 1.12 ms | 1.95 ms | 1.12 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 3.05 ms | mixed | 1.11 ms | 1.58 ms | 364.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 3.35 ms | mixed | 1.14 ms | 1.53 ms | 669.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 29 | 3.02 ms | mixed | 1.11 ms | 1.49 ms | 420.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 37 | 3.25 ms | mixed | 1.16 ms | 1.54 ms | 555.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 31 | 3.04 ms | ccl_bound | 1.08 ms | 1.50 ms | 459.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 169 | 3.28 ms | ccl_bound | 1.09 ms | 1.39 ms | 796.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 30 | 3.18 ms | ccl_bound | 1.10 ms | 1.46 ms | 620.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 40 | 3.07 ms | mixed | 1.11 ms | 1.44 ms | 518.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 3.25 ms | ccl_bound | 1.08 ms | 1.40 ms | 763.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 168 | 3.15 ms | ccl_bound | 1.09 ms | 1.35 ms | 714.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 32 | 2.82 ms | on_target | 1.08 ms | 1.45 ms | 286.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 123 | 2.98 ms | on_target | 1.10 ms | 1.39 ms | 488.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 170 | 2.95 ms | on_target | 1.09 ms | 1.34 ms | 523.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 27 | 3.46 ms | mixed | 1.10 ms | 1.46 ms | 899.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 36 | 3.18 ms | ccl_bound | 1.10 ms | 1.43 ms | 653.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 171 | 3.12 ms | aggregate_under_stage_targets | 1.10 ms | 1.31 ms | 705.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 120 | 2.99 ms | on_target | 1.11 ms | 1.37 ms | 516.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 35 | 3.08 ms | ccl_bound | 1.10 ms | 1.44 ms | 538.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 33 | 2.98 ms | on_target | 1.09 ms | 1.42 ms | 463.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 4.19 ms | mixed | 1.12 ms | 1.95 ms | 1.12 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 3.05 ms | mixed | 1.11 ms | 1.58 ms | 364.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 3.35 ms | mixed | 1.14 ms | 1.53 ms | 669.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 3.25 ms | mixed | 1.16 ms | 1.54 ms | 555.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 3.02 ms | mixed | 1.11 ms | 1.49 ms | 420.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 3.04 ms | ccl_bound | 1.08 ms | 1.50 ms | 459.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 3.18 ms | ccl_bound | 1.10 ms | 1.46 ms | 620.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 3.46 ms | mixed | 1.10 ms | 1.46 ms | 899.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 35 | 3.08 ms | ccl_bound | 1.10 ms | 1.44 ms | 538.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 32 | 2.82 ms | on_target | 1.08 ms | 1.45 ms | 286.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 36 | 3.18 ms | ccl_bound | 1.10 ms | 1.43 ms | 653.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 34 | 3.24 ms | ccl_bound | 1.09 ms | 1.41 ms | 729.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 33 | 2.98 ms | on_target | 1.09 ms | 1.42 ms | 463.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 40 | 3.07 ms | mixed | 1.11 ms | 1.44 ms | 518.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 3.25 ms | ccl_bound | 1.08 ms | 1.40 ms | 763.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 169 | 3.28 ms | ccl_bound | 1.09 ms | 1.39 ms | 796.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 2.98 ms | on_target | 1.10 ms | 1.39 ms | 488.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 50 | 2.89 ms | on_target | 1.09 ms | 1.36 ms | 435.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 120 | 2.99 ms | on_target | 1.11 ms | 1.37 ms | 516.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 111 | 2.96 ms | on_target | 1.10 ms | 1.35 ms | 514.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
