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
| estimated_total | 2.87 ms | 2.85 ms | 3.36 ms | 3.90 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.14 ms | 1.12 ms | 1.20 ms | 1.76 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.19 ms | 1.18 ms | 1.45 ms | 1.75 ms |
| run_length_ccl_scan | 1.16 ms | 1.15 ms | 1.41 ms | 1.70 ms |
| run_length_ccl_finalize | 28.15 us | 27.91 us | 39.11 us | 47.89 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 28.15 us | 27.91 us | 39.11 us | 47.89 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 538.39 us | 524.18 us | 900.72 us | 1.42 ms |
| roi_decode | 10.21 us | 9.96 us | 19.26 us | 30.52 us |
| roi_prefilter_candidate_decode_total | 549.02 us | 535.18 us | 910.05 us | 1.43 ms |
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
| > 2.50 ms | 182 |
| > 3.00 ms | 67 |
| > 3.50 ms | 4 |
| > 4.00 ms | 0 |
| real max | 3.90 ms |
| diagnostic max without single slowest frame | 3.82 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 38 |
| ccl_bound | 0 |
| roi_bound | 0 |
| mixed | 29 |
| aggregate_under_stage_targets | 0 |
| total | 67 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.90 ms | mixed | 1.11 ms | 1.75 ms | 1.04 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 168 | 3.82 ms | mixed | 1.70 ms | 1.39 ms | 730.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 3 | 3.69 ms | mixed | 1.13 ms | 1.14 ms | 1.42 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 49 | 3.62 ms | mixed | 1.14 ms | 1.44 ms | 1.04 ms | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 13 | 3.50 ms | mixed | 1.39 ms | 1.10 ms | 1.00 ms | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 27 | 3.46 ms | mixed | 1.10 ms | 1.46 ms | 900.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 169 | 3.43 ms | mixed | 1.19 ms | 1.41 ms | 821.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 20 | 3.39 ms | mask_bound | 1.12 ms | 1.27 ms | 988.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 121 | 3.38 ms | mask_bound | 1.11 ms | 1.34 ms | 924.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 161 | 3.36 ms | mixed | 1.11 ms | 1.19 ms | 1.05 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 0 | 3.33 ms | mask_bound | 1.38 ms | 1.25 ms | 704.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 184 | 3.33 ms | mask_bound | 1.76 ms | 1.21 ms | 363.00 us | 4119 | 5 | 5 | 14137 | 2 | 1 | 16974 |
| 28 | 3.31 ms | mixed | 1.11 ms | 1.53 ms | 666.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 69 | 3.29 ms | mask_bound | 1.49 ms | 1.23 ms | 573.00 us | 4947 | 8 | 8 | 18015 | 2 | 0 | 17774 |
| 117 | 3.29 ms | mask_bound | 1.11 ms | 1.25 ms | 920.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 34 | 3.28 ms | mixed | 1.16 ms | 1.42 ms | 701.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 124 | 3.27 ms | mixed | 1.11 ms | 1.41 ms | 760.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 150 | 3.27 ms | mask_bound | 1.36 ms | 1.06 ms | 852.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 30 | 3.26 ms | mixed | 1.16 ms | 1.47 ms | 632.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 167 | 3.25 ms | mask_bound | 1.20 ms | 1.32 ms | 734.00 us | 5054 | 11 | 11 | 23963 | 2 | 1 | 18612 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 184 | 3.33 ms | mask_bound | 1.76 ms | 1.21 ms | 363.00 us | 4119 | 5 | 5 | 14137 | 2 | 1 | 16974 |
| 168 | 3.82 ms | mixed | 1.70 ms | 1.39 ms | 730.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 69 | 3.29 ms | mask_bound | 1.49 ms | 1.23 ms | 573.00 us | 4947 | 8 | 8 | 18015 | 2 | 0 | 17774 |
| 90 | 3.08 ms | mask_bound | 1.39 ms | 1.08 ms | 610.00 us | 3868 | 6 | 6 | 21176 | 2 | 1 | 15696 |
| 13 | 3.50 ms | mixed | 1.39 ms | 1.10 ms | 1.00 ms | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 129 | 3.11 ms | mask_bound | 1.39 ms | 1.18 ms | 545.00 us | 3975 | 8 | 8 | 19659 | 3 | 2 | 16175 |
| 0 | 3.33 ms | mask_bound | 1.38 ms | 1.25 ms | 704.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 150 | 3.27 ms | mask_bound | 1.36 ms | 1.06 ms | 852.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 186 | 3.06 ms | mask_bound | 1.29 ms | 1.20 ms | 561.00 us | 3836 | 7 | 7 | 25638 | 4 | 1 | 16435 |
| 167 | 3.25 ms | mask_bound | 1.20 ms | 1.32 ms | 734.00 us | 5054 | 11 | 11 | 23963 | 2 | 1 | 18612 |
| 88 | 2.73 ms | on_target | 1.20 ms | 1.01 ms | 523.00 us | 3313 | 7 | 7 | 18019 | 2 | 1 | 14476 |
| 169 | 3.43 ms | mixed | 1.19 ms | 1.41 ms | 821.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 11 | 3.10 ms | mask_bound | 1.19 ms | 1.17 ms | 738.00 us | 3123 | 9 | 9 | 25207 | 2 | 1 | 17709 |
| 48 | 3.09 ms | mixed | 1.19 ms | 1.36 ms | 547.00 us | 5097 | 8 | 8 | 18476 | 2 | 1 | 20139 |
| 166 | 2.95 ms | on_target | 1.18 ms | 1.20 ms | 563.00 us | 4317 | 9 | 8 | 20277 | 4 | 1 | 16937 |
| 148 | 2.67 ms | on_target | 1.18 ms | 1.06 ms | 435.00 us | 3412 | 7 | 7 | 16471 | 2 | 2 | 14768 |
| 185 | 2.76 ms | on_target | 1.18 ms | 1.15 ms | 441.00 us | 3672 | 6 | 6 | 16321 | 2 | 2 | 16358 |
| 130 | 3.05 ms | mask_bound | 1.17 ms | 1.12 ms | 763.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 171 | 3.20 ms | mask_bound | 1.17 ms | 1.32 ms | 711.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 109 | 2.77 ms | on_target | 1.17 ms | 1.25 ms | 355.00 us | 4625 | 5 | 5 | 13762 | 1 | 0 | 18573 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.90 ms | mixed | 1.11 ms | 1.75 ms | 1.04 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 3.04 ms | mixed | 1.13 ms | 1.55 ms | 356.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 31 | 3.16 ms | mixed | 1.15 ms | 1.54 ms | 466.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 28 | 3.31 ms | mixed | 1.11 ms | 1.53 ms | 666.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 3.17 ms | mixed | 1.10 ms | 1.52 ms | 542.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 3.04 ms | mixed | 1.11 ms | 1.50 ms | 441.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 30 | 3.26 ms | mixed | 1.16 ms | 1.47 ms | 632.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 3.46 ms | mixed | 1.10 ms | 1.46 ms | 900.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 32 | 2.87 ms | on_target | 1.13 ms | 1.46 ms | 289.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 40 | 3.06 ms | mixed | 1.11 ms | 1.45 ms | 498.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 35 | 3.11 ms | mixed | 1.13 ms | 1.44 ms | 539.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 49 | 3.62 ms | mixed | 1.14 ms | 1.44 ms | 1.04 ms | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 36 | 3.20 ms | mixed | 1.12 ms | 1.43 ms | 652.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 33 | 3.03 ms | mixed | 1.15 ms | 1.42 ms | 466.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 34 | 3.28 ms | mixed | 1.16 ms | 1.42 ms | 701.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 169 | 3.43 ms | mixed | 1.19 ms | 1.41 ms | 821.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 3.00 ms | mixed | 1.11 ms | 1.41 ms | 487.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 124 | 3.27 ms | mixed | 1.11 ms | 1.41 ms | 760.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 112 | 3.08 ms | mixed | 1.13 ms | 1.40 ms | 550.00 us | 5611 | 5 | 5 | 22176 | 2 | 1 | 19952 |
| 168 | 3.82 ms | mixed | 1.70 ms | 1.39 ms | 730.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.69 ms | mixed | 1.13 ms | 1.14 ms | 1.42 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 161 | 3.36 ms | mixed | 1.11 ms | 1.19 ms | 1.05 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 49 | 3.62 ms | mixed | 1.14 ms | 1.44 ms | 1.04 ms | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 199 | 3.22 ms | mixed | 1.11 ms | 1.07 ms | 1.04 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 38 | 3.90 ms | mixed | 1.11 ms | 1.75 ms | 1.04 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 13 | 3.50 ms | mixed | 1.39 ms | 1.10 ms | 1.00 ms | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 20 | 3.39 ms | mask_bound | 1.12 ms | 1.27 ms | 988.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 121 | 3.38 ms | mask_bound | 1.11 ms | 1.34 ms | 924.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 117 | 3.29 ms | mask_bound | 1.11 ms | 1.25 ms | 920.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 27 | 3.46 ms | mixed | 1.10 ms | 1.46 ms | 900.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 160 | 3.22 ms | mask_bound | 1.13 ms | 1.21 ms | 880.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 150 | 3.27 ms | mask_bound | 1.36 ms | 1.06 ms | 852.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 163 | 3.15 ms | mask_bound | 1.15 ms | 1.18 ms | 827.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 |
| 169 | 3.43 ms | mixed | 1.19 ms | 1.41 ms | 821.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 153 | 3.22 ms | mask_bound | 1.12 ms | 1.28 ms | 816.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 77 | 2.94 ms | on_target | 1.11 ms | 1.01 ms | 812.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 |
| 116 | 3.21 ms | mask_bound | 1.11 ms | 1.28 ms | 811.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 70 | 3.12 ms | mask_bound | 1.14 ms | 1.18 ms | 792.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 |
| 157 | 3.05 ms | mask_bound | 1.11 ms | 1.15 ms | 785.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 9 | 3.01 ms | mask_bound | 1.11 ms | 1.12 ms | 780.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.38 ms | mask_bound | 1.11 ms | 1.34 ms | 924.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 3 | 3.69 ms | mixed | 1.13 ms | 1.14 ms | 1.42 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 117 | 3.29 ms | mask_bound | 1.11 ms | 1.25 ms | 920.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 3.27 ms | mixed | 1.11 ms | 1.41 ms | 760.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 130 | 3.05 ms | mask_bound | 1.17 ms | 1.12 ms | 763.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 126 | 2.98 ms | on_target | 1.11 ms | 1.19 ms | 675.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 |
| 116 | 3.21 ms | mask_bound | 1.11 ms | 1.28 ms | 811.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 161 | 3.36 ms | mixed | 1.11 ms | 1.19 ms | 1.05 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 131 | 2.85 ms | on_target | 1.12 ms | 1.08 ms | 641.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 |
| 199 | 3.22 ms | mixed | 1.11 ms | 1.07 ms | 1.04 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 160 | 3.22 ms | mask_bound | 1.13 ms | 1.21 ms | 880.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 13 | 3.50 ms | mixed | 1.39 ms | 1.10 ms | 1.00 ms | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 157 | 3.05 ms | mask_bound | 1.11 ms | 1.15 ms | 785.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 20 | 3.39 ms | mask_bound | 1.12 ms | 1.27 ms | 988.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 3.62 ms | mixed | 1.14 ms | 1.44 ms | 1.04 ms | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 38 | 3.90 ms | mixed | 1.11 ms | 1.75 ms | 1.04 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 7 | 2.95 ms | on_target | 1.11 ms | 1.08 ms | 756.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 |
| 150 | 3.27 ms | mask_bound | 1.36 ms | 1.06 ms | 852.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 176 | 2.85 ms | on_target | 1.13 ms | 1.08 ms | 636.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 |
| 169 | 3.43 ms | mixed | 1.19 ms | 1.41 ms | 821.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.90 ms | mixed | 1.11 ms | 1.75 ms | 1.04 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 3.04 ms | mixed | 1.13 ms | 1.55 ms | 356.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 3.31 ms | mixed | 1.11 ms | 1.53 ms | 666.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 29 | 3.04 ms | mixed | 1.11 ms | 1.50 ms | 441.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 37 | 3.17 ms | mixed | 1.10 ms | 1.52 ms | 542.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 31 | 3.16 ms | mixed | 1.15 ms | 1.54 ms | 466.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 169 | 3.43 ms | mixed | 1.19 ms | 1.41 ms | 821.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 30 | 3.26 ms | mixed | 1.16 ms | 1.47 ms | 632.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 40 | 3.06 ms | mixed | 1.11 ms | 1.45 ms | 498.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 3.27 ms | mixed | 1.11 ms | 1.41 ms | 760.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 168 | 3.82 ms | mixed | 1.70 ms | 1.39 ms | 730.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 32 | 2.87 ms | on_target | 1.13 ms | 1.46 ms | 289.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 123 | 3.00 ms | mixed | 1.11 ms | 1.41 ms | 487.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 170 | 3.02 ms | mask_bound | 1.14 ms | 1.35 ms | 527.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 27 | 3.46 ms | mixed | 1.10 ms | 1.46 ms | 900.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 36 | 3.20 ms | mixed | 1.12 ms | 1.43 ms | 652.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 171 | 3.20 ms | mask_bound | 1.17 ms | 1.32 ms | 711.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 120 | 3.01 ms | mixed | 1.12 ms | 1.37 ms | 513.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 35 | 3.11 ms | mixed | 1.13 ms | 1.44 ms | 539.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 33 | 3.03 ms | mixed | 1.15 ms | 1.42 ms | 466.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.90 ms | mixed | 1.11 ms | 1.75 ms | 1.04 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 3.04 ms | mixed | 1.13 ms | 1.55 ms | 356.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 3.31 ms | mixed | 1.11 ms | 1.53 ms | 666.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 3.17 ms | mixed | 1.10 ms | 1.52 ms | 542.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 3.04 ms | mixed | 1.11 ms | 1.50 ms | 441.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 3.16 ms | mixed | 1.15 ms | 1.54 ms | 466.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 3.26 ms | mixed | 1.16 ms | 1.47 ms | 632.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 3.46 ms | mixed | 1.10 ms | 1.46 ms | 900.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 35 | 3.11 ms | mixed | 1.13 ms | 1.44 ms | 539.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 32 | 2.87 ms | on_target | 1.13 ms | 1.46 ms | 289.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 36 | 3.20 ms | mixed | 1.12 ms | 1.43 ms | 652.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 34 | 3.28 ms | mixed | 1.16 ms | 1.42 ms | 701.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 33 | 3.03 ms | mixed | 1.15 ms | 1.42 ms | 466.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 40 | 3.06 ms | mixed | 1.11 ms | 1.45 ms | 498.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 3.27 ms | mixed | 1.11 ms | 1.41 ms | 760.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 169 | 3.43 ms | mixed | 1.19 ms | 1.41 ms | 821.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 3.00 ms | mixed | 1.11 ms | 1.41 ms | 487.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 50 | 2.96 ms | on_target | 1.13 ms | 1.39 ms | 443.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 120 | 3.01 ms | mixed | 1.12 ms | 1.37 ms | 513.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 111 | 3.04 ms | mixed | 1.16 ms | 1.35 ms | 523.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
