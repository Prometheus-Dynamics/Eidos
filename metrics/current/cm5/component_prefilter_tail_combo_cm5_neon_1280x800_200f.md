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
| estimated_total | 2.75 ms | 2.73 ms | 3.25 ms | 3.81 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 991.11 us | 1.08 ms | 1.44 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.19 ms | 1.18 ms | 1.45 ms | 2.02 ms |
| run_length_ccl_scan | 1.16 ms | 1.15 ms | 1.42 ms | 1.99 ms |
| run_length_ccl_finalize | 27.47 us | 26.89 us | 37.46 us | 45.30 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 27.47 us | 26.89 us | 37.46 us | 45.30 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 544.42 us | 535.43 us | 919.83 us | 1.44 ms |
| roi_decode | 10.18 us | 9.41 us | 20.82 us | 34.61 us |
| roi_prefilter_candidate_decode_total | 555.08 us | 541.35 us | 928.37 us | 1.45 ms |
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
| > 2.50 ms | 157 |
| > 3.00 ms | 32 |
| > 3.50 ms | 4 |
| > 4.00 ms | 0 |
| real max | 3.81 ms |
| diagnostic max without single slowest frame | 3.71 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 3 |
| ccl_bound | 9 |
| roi_bound | 3 |
| mixed | 3 |
| aggregate_under_stage_targets | 14 |
| total | 32 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 3 |
| ccl | 9 |
| roi | 3 |
| mask+ccl | 1 |
| mask+roi | 1 |
| ccl+roi | 1 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 14 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.81 ms | mixed | 1.01 ms | 1.75 ms | 1.05 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 35 | 3.71 ms | mixed | 1.12 ms | 2.02 ms | 566.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 199 | 3.61 ms | mixed | 1.44 ms | 1.08 ms | 1.09 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 3 | 3.58 ms | roi_bound | 1.01 ms | 1.14 ms | 1.44 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 27 | 3.49 ms | ccl_bound | 981.00 us | 1.58 ms | 919.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 20 | 3.36 ms | roi_bound | 997.00 us | 1.34 ms | 1.02 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 161 | 3.31 ms | roi_bound | 1.04 ms | 1.20 ms | 1.08 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 121 | 3.29 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 940.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 49 | 3.28 ms | aggregate_under_stage_targets | 988.00 us | 1.34 ms | 949.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 117 | 3.25 ms | aggregate_under_stage_targets | 1.02 ms | 1.26 ms | 976.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 3.22 ms | ccl_bound | 989.00 us | 1.45 ms | 785.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 36 | 3.21 ms | ccl_bound | 1.02 ms | 1.51 ms | 670.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 28 | 3.20 ms | ccl_bound | 987.00 us | 1.54 ms | 675.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 0 | 3.18 ms | mask_bound | 1.23 ms | 1.24 ms | 717.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 169 | 3.18 ms | ccl_bound | 982.00 us | 1.39 ms | 805.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 160 | 3.16 ms | aggregate_under_stage_targets | 1.04 ms | 1.21 ms | 898.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 34 | 3.13 ms | ccl_bound | 988.00 us | 1.42 ms | 715.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 116 | 3.12 ms | aggregate_under_stage_targets | 1.01 ms | 1.29 ms | 814.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 37 | 3.10 ms | ccl_bound | 1.00 ms | 1.54 ms | 552.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 55 | 3.09 ms | ccl_bound | 1.10 ms | 1.42 ms | 570.00 us | 5482 | 9 | 9 | 18187 | 2 | 1 | 19908 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 199 | 3.61 ms | mixed | 1.44 ms | 1.08 ms | 1.09 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 97 | 3.06 ms | mask_bound | 1.43 ms | 1.03 ms | 603.00 us | 3542 | 9 | 9 | 21375 | 2 | 1 | 14285 |
| 139 | 2.98 ms | on_target | 1.34 ms | 1.32 ms | 316.00 us | 5458 | 5 | 5 | 13406 | 3 | 1 | 18738 |
| 61 | 3.08 ms | mask_bound | 1.29 ms | 1.24 ms | 541.00 us | 4614 | 7 | 7 | 17614 | 2 | 1 | 18053 |
| 0 | 3.18 ms | mask_bound | 1.23 ms | 1.24 ms | 717.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 138 | 2.88 ms | on_target | 1.16 ms | 1.28 ms | 432.00 us | 5040 | 5 | 5 | 16328 | 2 | 1 | 18109 |
| 35 | 3.71 ms | mixed | 1.12 ms | 2.02 ms | 566.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 55 | 3.09 ms | ccl_bound | 1.10 ms | 1.42 ms | 570.00 us | 5482 | 9 | 9 | 18187 | 2 | 1 | 19908 |
| 157 | 3.05 ms | aggregate_under_stage_targets | 1.08 ms | 1.16 ms | 809.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 74 | 2.81 ms | on_target | 1.08 ms | 1.04 ms | 687.00 us | 3538 | 10 | 9 | 22669 | 2 | 0 | 14928 |
| 16 | 2.76 ms | on_target | 1.07 ms | 1.14 ms | 539.00 us | 3090 | 8 | 8 | 17698 | 0 | 0 | 16747 |
| 197 | 2.86 ms | on_target | 1.07 ms | 1.11 ms | 682.00 us | 3736 | 9 | 9 | 27510 | 2 | 1 | 16301 |
| 76 | 2.55 ms | on_target | 1.06 ms | 1.03 ms | 466.00 us | 3682 | 8 | 8 | 17426 | 2 | 2 | 14557 |
| 158 | 3.07 ms | aggregate_under_stage_targets | 1.06 ms | 1.25 ms | 762.00 us | 4705 | 11 | 11 | 24990 | 5 | 0 | 17008 |
| 176 | 2.78 ms | on_target | 1.06 ms | 1.09 ms | 632.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 |
| 182 | 2.79 ms | on_target | 1.05 ms | 1.23 ms | 507.00 us | 4589 | 8 | 8 | 19496 | 3 | 2 | 18425 |
| 75 | 2.54 ms | on_target | 1.05 ms | 1.06 ms | 430.00 us | 3722 | 6 | 6 | 13668 | 1 | 1 | 15065 |
| 160 | 3.16 ms | aggregate_under_stage_targets | 1.04 ms | 1.21 ms | 898.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 99 | 2.49 ms | on_target | 1.04 ms | 940.00 us | 503.00 us | 2946 | 8 | 8 | 17940 | 2 | 2 | 13195 |
| 46 | 2.88 ms | on_target | 1.04 ms | 1.32 ms | 517.00 us | 4640 | 7 | 7 | 16349 | 2 | 0 | 19906 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 35 | 3.71 ms | mixed | 1.12 ms | 2.02 ms | 566.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 38 | 3.81 ms | mixed | 1.01 ms | 1.75 ms | 1.05 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 27 | 3.49 ms | ccl_bound | 981.00 us | 1.58 ms | 919.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 39 | 2.91 ms | on_target | 1.01 ms | 1.54 ms | 360.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 3.20 ms | ccl_bound | 987.00 us | 1.54 ms | 675.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 3.10 ms | ccl_bound | 1.00 ms | 1.54 ms | 552.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 36 | 3.21 ms | ccl_bound | 1.02 ms | 1.51 ms | 670.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 29 | 2.90 ms | on_target | 988.00 us | 1.48 ms | 434.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 2.93 ms | on_target | 984.00 us | 1.48 ms | 463.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 3.06 ms | ccl_bound | 985.00 us | 1.45 ms | 620.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 124 | 3.22 ms | ccl_bound | 989.00 us | 1.45 ms | 785.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 32 | 2.72 ms | on_target | 997.00 us | 1.44 ms | 285.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 40 | 2.95 ms | on_target | 1.01 ms | 1.43 ms | 504.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 34 | 3.13 ms | ccl_bound | 988.00 us | 1.42 ms | 715.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 55 | 3.09 ms | ccl_bound | 1.10 ms | 1.42 ms | 570.00 us | 5482 | 9 | 9 | 18187 | 2 | 1 | 19908 |
| 33 | 2.87 ms | on_target | 989.00 us | 1.42 ms | 465.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 169 | 3.18 ms | ccl_bound | 982.00 us | 1.39 ms | 805.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 2.87 ms | on_target | 990.00 us | 1.39 ms | 491.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 53 | 2.93 ms | on_target | 989.00 us | 1.39 ms | 554.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 |
| 120 | 2.88 ms | on_target | 999.00 us | 1.37 ms | 518.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.58 ms | roi_bound | 1.01 ms | 1.14 ms | 1.44 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 199 | 3.61 ms | mixed | 1.44 ms | 1.08 ms | 1.09 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 161 | 3.31 ms | roi_bound | 1.04 ms | 1.20 ms | 1.08 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 38 | 3.81 ms | mixed | 1.01 ms | 1.75 ms | 1.05 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 20 | 3.36 ms | roi_bound | 997.00 us | 1.34 ms | 1.02 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 13 | 3.06 ms | aggregate_under_stage_targets | 980.00 us | 1.09 ms | 992.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 117 | 3.25 ms | aggregate_under_stage_targets | 1.02 ms | 1.26 ms | 976.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 49 | 3.28 ms | aggregate_under_stage_targets | 988.00 us | 1.34 ms | 949.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 121 | 3.29 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 940.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 27 | 3.49 ms | ccl_bound | 981.00 us | 1.58 ms | 919.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 160 | 3.16 ms | aggregate_under_stage_targets | 1.04 ms | 1.21 ms | 898.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 150 | 2.87 ms | on_target | 978.00 us | 1.04 ms | 851.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 17 | 3.05 ms | aggregate_under_stage_targets | 1.03 ms | 1.18 ms | 841.00 us | 3378 | 8 | 8 | 24167 | 2 | 0 | 17587 |
| 153 | 3.08 ms | aggregate_under_stage_targets | 985.00 us | 1.27 ms | 824.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 77 | 2.87 ms | on_target | 1.02 ms | 1.03 ms | 821.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 |
| 163 | 2.96 ms | on_target | 990.00 us | 1.15 ms | 820.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 |
| 116 | 3.12 ms | aggregate_under_stage_targets | 1.01 ms | 1.29 ms | 814.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 157 | 3.05 ms | aggregate_under_stage_targets | 1.08 ms | 1.16 ms | 809.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 169 | 3.18 ms | ccl_bound | 982.00 us | 1.39 ms | 805.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 70 | 2.95 ms | on_target | 988.00 us | 1.17 ms | 792.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.29 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 940.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 3 | 3.58 ms | roi_bound | 1.01 ms | 1.14 ms | 1.44 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 117 | 3.25 ms | aggregate_under_stage_targets | 1.02 ms | 1.26 ms | 976.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 3.22 ms | ccl_bound | 989.00 us | 1.45 ms | 785.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 130 | 2.86 ms | on_target | 982.00 us | 1.11 ms | 772.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 126 | 2.85 ms | on_target | 984.00 us | 1.18 ms | 683.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 |
| 116 | 3.12 ms | aggregate_under_stage_targets | 1.01 ms | 1.29 ms | 814.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 161 | 3.31 ms | roi_bound | 1.04 ms | 1.20 ms | 1.08 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 131 | 2.68 ms | on_target | 983.00 us | 1.05 ms | 642.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 |
| 199 | 3.61 ms | mixed | 1.44 ms | 1.08 ms | 1.09 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 160 | 3.16 ms | aggregate_under_stage_targets | 1.04 ms | 1.21 ms | 898.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 13 | 3.06 ms | aggregate_under_stage_targets | 980.00 us | 1.09 ms | 992.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 157 | 3.05 ms | aggregate_under_stage_targets | 1.08 ms | 1.16 ms | 809.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 20 | 3.36 ms | roi_bound | 997.00 us | 1.34 ms | 1.02 ms | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 3.28 ms | aggregate_under_stage_targets | 988.00 us | 1.34 ms | 949.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 38 | 3.81 ms | mixed | 1.01 ms | 1.75 ms | 1.05 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 7 | 2.83 ms | on_target | 985.00 us | 1.08 ms | 762.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 |
| 150 | 2.87 ms | on_target | 978.00 us | 1.04 ms | 851.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 176 | 2.78 ms | on_target | 1.06 ms | 1.09 ms | 632.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 |
| 169 | 3.18 ms | ccl_bound | 982.00 us | 1.39 ms | 805.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.81 ms | mixed | 1.01 ms | 1.75 ms | 1.05 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 2.91 ms | on_target | 1.01 ms | 1.54 ms | 360.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 3.20 ms | ccl_bound | 987.00 us | 1.54 ms | 675.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 29 | 2.90 ms | on_target | 988.00 us | 1.48 ms | 434.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 37 | 3.10 ms | ccl_bound | 1.00 ms | 1.54 ms | 552.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 31 | 2.93 ms | on_target | 984.00 us | 1.48 ms | 463.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 169 | 3.18 ms | ccl_bound | 982.00 us | 1.39 ms | 805.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 30 | 3.06 ms | ccl_bound | 985.00 us | 1.45 ms | 620.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 40 | 2.95 ms | on_target | 1.01 ms | 1.43 ms | 504.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 3.22 ms | ccl_bound | 989.00 us | 1.45 ms | 785.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 168 | 3.06 ms | aggregate_under_stage_targets | 998.00 us | 1.35 ms | 709.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 32 | 2.72 ms | on_target | 997.00 us | 1.44 ms | 285.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 123 | 2.87 ms | on_target | 990.00 us | 1.39 ms | 491.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 170 | 2.85 ms | on_target | 986.00 us | 1.34 ms | 529.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 27 | 3.49 ms | ccl_bound | 981.00 us | 1.58 ms | 919.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 36 | 3.21 ms | ccl_bound | 1.02 ms | 1.51 ms | 670.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 171 | 3.01 ms | aggregate_under_stage_targets | 983.00 us | 1.31 ms | 711.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 120 | 2.88 ms | on_target | 999.00 us | 1.37 ms | 518.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 35 | 3.71 ms | mixed | 1.12 ms | 2.02 ms | 566.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 33 | 2.87 ms | on_target | 989.00 us | 1.42 ms | 465.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.81 ms | mixed | 1.01 ms | 1.75 ms | 1.05 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 2.91 ms | on_target | 1.01 ms | 1.54 ms | 360.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 3.20 ms | ccl_bound | 987.00 us | 1.54 ms | 675.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 3.10 ms | ccl_bound | 1.00 ms | 1.54 ms | 552.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 2.90 ms | on_target | 988.00 us | 1.48 ms | 434.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 2.93 ms | on_target | 984.00 us | 1.48 ms | 463.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 3.06 ms | ccl_bound | 985.00 us | 1.45 ms | 620.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 3.49 ms | ccl_bound | 981.00 us | 1.58 ms | 919.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 35 | 3.71 ms | mixed | 1.12 ms | 2.02 ms | 566.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 32 | 2.72 ms | on_target | 997.00 us | 1.44 ms | 285.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 36 | 3.21 ms | ccl_bound | 1.02 ms | 1.51 ms | 670.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 34 | 3.13 ms | ccl_bound | 988.00 us | 1.42 ms | 715.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 33 | 2.87 ms | on_target | 989.00 us | 1.42 ms | 465.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 40 | 2.95 ms | on_target | 1.01 ms | 1.43 ms | 504.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 3.22 ms | ccl_bound | 989.00 us | 1.45 ms | 785.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 169 | 3.18 ms | ccl_bound | 982.00 us | 1.39 ms | 805.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 2.87 ms | on_target | 990.00 us | 1.39 ms | 491.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 50 | 2.77 ms | on_target | 982.00 us | 1.35 ms | 437.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 120 | 2.88 ms | on_target | 999.00 us | 1.37 ms | 518.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 111 | 2.85 ms | on_target | 991.00 us | 1.34 ms | 520.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
