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
| ccl-root-hit-diagnostics | true |
| threshold-substage-timing | false |

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| estimated_total | 2.72 ms | 2.69 ms | 3.17 ms | 3.84 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.02 ms | 1.00 ms | 1.07 ms | 1.46 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.16 ms | 1.15 ms | 1.41 ms | 1.69 ms |
| run_length_ccl_scan | 1.14 ms | 1.12 ms | 1.38 ms | 1.65 ms |
| run_length_ccl_finalize | 26.31 us | 25.65 us | 35.89 us | 43.09 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.31 us | 25.65 us | 35.89 us | 43.09 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 536.92 us | 526.37 us | 920.74 us | 1.41 ms |
| roi_decode | 10.59 us | 10.04 us | 19.52 us | 46.56 us |
| roi_prefilter_candidate_decode_total | 548.08 us | 535.24 us | 928.50 us | 1.42 ms |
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
| run_length_root_finds | 10290 | 13261.19 | 17796 |
| run_length_root_canonical_hits | 10265 | 13237.51 | 17766 |
| run_length_root_full_walks | 8 | 23.68 | 44 |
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
| > 3.00 ms | 27 |
| > 3.50 ms | 3 |
| > 4.00 ms | 0 |
| real max | 3.84 ms |
| diagnostic max without single slowest frame | 3.72 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 4 |
| ccl_bound | 7 |
| roi_bound | 3 |
| mixed | 2 |
| aggregate_under_stage_targets | 11 |
| total | 27 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 4 |
| ccl | 7 |
| roi | 3 |
| mask+ccl | 1 |
| mask+roi | 0 |
| ccl+roi | 1 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 11 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 49 | 3.27 ms | 272.00 us | 1.01 ms | 1.31 ms | 948.00 us | 92.00 us | 36.00 us | 52.00 us | 20388 | 11 | 30573 |
| 20 | 3.23 ms | 231.00 us | 989.00 us | 1.24 ms | 996.00 us | 111.00 us | 106.00 us | 4.00 us | 19706 | 13 | 34001 |
| 121 | 3.23 ms | 225.00 us | 988.00 us | 1.32 ms | 920.00 us | 112.00 us | 34.00 us | 80.00 us | 19949 | 8 | 57681 |
| 117 | 3.14 ms | 136.00 us | 991.00 us | 1.22 ms | 921.00 us | 109.00 us | 127.00 us | 79.00 us | 18552 | 8 | 45267 |
| 153 | 3.07 ms | 73.00 us | 1.00 ms | 1.24 ms | 830.00 us | 95.00 us | 113.00 us | 170.00 us | 18634 | 11 | 28666 |
| 45 | 3.07 ms | 71.00 us | 1.02 ms | 1.30 ms | 755.00 us | 81.00 us | 54.00 us | 245.00 us | 19890 | 11 | 24303 |
| 13 | 3.07 ms | 67.00 us | 1.00 ms | 1.08 ms | 982.00 us | 100.00 us | 266.00 us | 18.00 us | 16921 | 9 | 35425 |
| 7 | 3.06 ms | 64.00 us | 1.04 ms | 1.10 ms | 927.00 us | 61.00 us | 253.00 us | 73.00 us | 16830 | 10 | 30125 |
| 160 | 3.06 ms | 56.00 us | 992.00 us | 1.17 ms | 889.00 us | 108.00 us | 177.00 us | 111.00 us | 17533 | 8 | 35434 |
| 171 | 3.05 ms | 47.00 us | 1.03 ms | 1.29 ms | 719.00 us | 67.00 us | 57.00 us | 281.00 us | 19474 | 9 | 23900 |
| 116 | 3.04 ms | 37.00 us | 992.00 us | 1.25 ms | 793.00 us | 108.00 us | 99.00 us | 207.00 us | 18987 | 6 | 40701 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 22 | 189.81 | 841 |
| mask_excess_over_stage_target_us | 0 | 34.89 | 358 |
| ccl_excess_over_stage_target_us | 0 | 39.74 | 342 |
| roi_excess_over_stage_target_us | 0 | 19.07 | 409 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 8 |
| ccl | 13 |
| roi | 6 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Prev Advances | Overlap Iters | Root Finds | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 27 | 3.84 ms | mixed | 1.46 ms | 1.47 ms | 914.00 us | -841.00 us | -358.00 us | -118.00 us | 86.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 21427 | 16350 | 16350 | 645 | 592 |
| 38 | 3.72 ms | mixed | 989.00 us | 1.69 ms | 1.03 ms | -717.00 us | 111.00 us | -342.00 us | -34.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 24793 | 17796 | 17796 | 608 | 551 |
| 3 | 3.57 ms | roi_bound | 1.05 ms | 1.11 ms | 1.41 ms | -574.00 us | 49.00 us | 236.00 us | -409.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 17174 | 15313 | 15313 | 558 | 500 |
| 169 | 3.41 ms | ccl_bound | 1.05 ms | 1.47 ms | 888.00 us | -408.00 us | 49.00 us | -117.00 us | 112.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 20039 | 14645 | 14645 | 667 | 580 |
| 49 | 3.27 ms | aggregate_under_stage_targets | 1.01 ms | 1.31 ms | 948.00 us | -272.00 us | 92.00 us | 36.00 us | 52.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 19592 | 15182 | 15182 | 586 | 545 |
| 20 | 3.23 ms | aggregate_under_stage_targets | 989.00 us | 1.24 ms | 996.00 us | -231.00 us | 111.00 us | 106.00 us | 4.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 18878 | 15395 | 15395 | 609 | 543 |
| 121 | 3.23 ms | aggregate_under_stage_targets | 988.00 us | 1.32 ms | 920.00 us | -225.00 us | 112.00 us | 34.00 us | 80.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 19109 | 14456 | 14456 | 649 | 593 |
| 28 | 3.22 ms | ccl_bound | 1.01 ms | 1.53 ms | 680.00 us | -219.00 us | 91.00 us | -180.00 us | 320.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 22632 | 16826 | 16826 | 677 | 617 |
| 161 | 3.19 ms | roi_bound | 992.00 us | 1.16 ms | 1.04 ms | -190.00 us | 108.00 us | 191.00 us | -38.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 16546 | 12634 | 12634 | 639 | 583 |
| 0 | 3.17 ms | mask_bound | 1.26 ms | 1.22 ms | 689.00 us | -170.00 us | -160.00 us | 131.00 us | 311.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 18302 | 15796 | 15796 | 629 | 568 |
| 150 | 3.16 ms | mask_bound | 1.22 ms | 1.09 ms | 853.00 us | -164.00 us | -117.00 us | 258.00 us | 147.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 14258 | 11847 | 11847 | 681 | 612 |
| 168 | 3.16 ms | mask_bound | 1.11 ms | 1.33 ms | 711.00 us | -158.00 us | -12.00 us | 16.00 us | 289.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 19499 | 14277 | 14277 | 578 | 498 |
| 117 | 3.14 ms | aggregate_under_stage_targets | 991.00 us | 1.22 ms | 921.00 us | -136.00 us | 109.00 us | 127.00 us | 79.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 17734 | 13722 | 13722 | 601 | 555 |
| 124 | 3.12 ms | ccl_bound | 985.00 us | 1.36 ms | 769.00 us | -115.00 us | 115.00 us | -11.00 us | 231.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 20059 | 14837 | 14837 | 606 | 533 |
| 34 | 3.08 ms | ccl_bound | 1.00 ms | 1.38 ms | 696.00 us | -78.00 us | 95.00 us | -27.00 us | 304.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 20913 | 16178 | 16178 | 629 | 568 |
| 153 | 3.07 ms | aggregate_under_stage_targets | 1.00 ms | 1.24 ms | 830.00 us | -73.00 us | 95.00 us | 113.00 us | 170.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 17829 | 13606 | 13606 | 678 | 604 |
| 45 | 3.07 ms | aggregate_under_stage_targets | 1.02 ms | 1.30 ms | 755.00 us | -71.00 us | 81.00 us | 54.00 us | 245.00 us | 4728 | 11 | 11 | 24303 | 3 | 1 | 19890 | 19074 | 15215 | 15215 | 575 | 522 |
| 13 | 3.07 ms | aggregate_under_stage_targets | 1.00 ms | 1.08 ms | 982.00 us | -67.00 us | 100.00 us | 266.00 us | 18.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 16093 | 14002 | 14002 | 544 | 493 |
| 199 | 3.07 ms | roi_bound | 987.00 us | 1.04 ms | 1.03 ms | -66.00 us | 113.00 us | 305.00 us | -34.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 15039 | 12533 | 12533 | 619 | 531 |
| 7 | 3.06 ms | aggregate_under_stage_targets | 1.04 ms | 1.10 ms | 927.00 us | -64.00 us | 61.00 us | 253.00 us | 73.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 16000 | 14025 | 14025 | 521 | 472 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Prev Advances | Overlap Iters | Root Finds | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 27 | 3.84 ms | mixed | 1.46 ms | 1.47 ms | 914.00 us | -841.00 us | -358.00 us | -118.00 us | 86.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 21427 | 16350 | 16350 | 645 | 592 |
| 109 | 3.03 ms | mask_bound | 1.40 ms | 1.27 ms | 360.00 us | -27.00 us | -295.00 us | 78.00 us | 640.00 us | 4625 | 5 | 5 | 13762 | 1 | 0 | 18573 | 17743 | 13981 | 13981 | 551 | 518 |
| 0 | 3.17 ms | mask_bound | 1.26 ms | 1.22 ms | 689.00 us | -170.00 us | -160.00 us | 131.00 us | 311.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 18302 | 15796 | 15796 | 629 | 568 |
| 150 | 3.16 ms | mask_bound | 1.22 ms | 1.09 ms | 853.00 us | -164.00 us | -117.00 us | 258.00 us | 147.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 14258 | 11847 | 11847 | 681 | 612 |
| 87 | 2.54 ms | on_target | 1.18 ms | 1.01 ms | 348.00 us | 463.00 us | -78.00 us | 340.00 us | 652.00 us | 3023 | 5 | 5 | 11522 | 1 | 1 | 13505 | 12692 | 10526 | 10526 | 470 | 426 |
| 46 | 2.95 ms | on_target | 1.13 ms | 1.30 ms | 519.00 us | 48.00 us | -33.00 us | 50.00 us | 481.00 us | 4640 | 7 | 7 | 16349 | 2 | 0 | 19906 | 19106 | 15316 | 15316 | 593 | 543 |
| 168 | 3.16 ms | mask_bound | 1.11 ms | 1.33 ms | 711.00 us | -158.00 us | -12.00 us | 16.00 us | 289.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 19499 | 14277 | 14277 | 578 | 498 |
| 6 | 2.58 ms | on_target | 1.08 ms | 1.09 ms | 408.00 us | 416.00 us | 18.00 us | 257.00 us | 592.00 us | 2692 | 5 | 5 | 16160 | 1 | 0 | 16975 | 16154 | 14339 | 14339 | 527 | 471 |
| 107 | 2.42 ms | on_target | 1.08 ms | 1.10 ms | 238.00 us | 578.00 us | 20.00 us | 247.00 us | 762.00 us | 3742 | 3 | 3 | 9519 | 1 | 1 | 15932 | 15082 | 12216 | 12216 | 475 | 449 |
| 190 | 2.58 ms | on_target | 1.07 ms | 1.10 ms | 404.00 us | 423.00 us | 29.00 us | 249.00 us | 596.00 us | 3520 | 5 | 5 | 16176 | 2 | 2 | 15737 | 14912 | 12302 | 12302 | 615 | 530 |
| 127 | 2.50 ms | on_target | 1.07 ms | 1.11 ms | 325.00 us | 500.00 us | 32.00 us | 244.00 us | 675.00 us | 4076 | 5 | 5 | 13080 | 2 | 1 | 16233 | 15398 | 12215 | 12215 | 573 | 515 |
| 149 | 2.61 ms | on_target | 1.07 ms | 1.01 ms | 536.00 us | 386.00 us | 32.00 us | 340.00 us | 464.00 us | 3189 | 7 | 7 | 22281 | 3 | 1 | 14648 | 13838 | 11529 | 11529 | 693 | 623 |
| 64 | 2.45 ms | on_target | 1.07 ms | 1.15 ms | 236.00 us | 547.00 us | 34.00 us | 200.00 us | 764.00 us | 4211 | 4 | 4 | 7817 | 1 | 1 | 16941 | 16109 | 12772 | 12772 | 515 | 473 |
| 2 | 2.57 ms | on_target | 1.06 ms | 1.12 ms | 385.00 us | 430.00 us | 39.00 us | 227.00 us | 615.00 us | 2968 | 6 | 6 | 12247 | 2 | 0 | 18127 | 17313 | 15216 | 15216 | 541 | 484 |
| 85 | 2.28 ms | on_target | 1.06 ms | 969.00 us | 251.00 us | 718.00 us | 39.00 us | 381.00 us | 749.00 us | 3379 | 4 | 4 | 9494 | 2 | 2 | 13842 | 13032 | 10497 | 10497 | 552 | 518 |
| 3 | 3.57 ms | roi_bound | 1.05 ms | 1.11 ms | 1.41 ms | -574.00 us | 49.00 us | 236.00 us | -409.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 17174 | 15313 | 15313 | 558 | 500 |
| 169 | 3.41 ms | ccl_bound | 1.05 ms | 1.47 ms | 888.00 us | -408.00 us | 49.00 us | -117.00 us | 112.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 20039 | 14645 | 14645 | 667 | 580 |
| 24 | 2.87 ms | on_target | 1.05 ms | 1.15 ms | 669.00 us | 133.00 us | 50.00 us | 203.00 us | 331.00 us | 3558 | 10 | 10 | 20976 | 1 | 0 | 17815 | 16993 | 14310 | 14310 | 639 | 586 |
| 70 | 2.97 ms | on_target | 1.04 ms | 1.15 ms | 782.00 us | 28.00 us | 56.00 us | 205.00 us | 218.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 | 16294 | 12493 | 12493 | 486 | 442 |
| 191 | 2.77 ms | on_target | 1.04 ms | 1.04 ms | 693.00 us | 228.00 us | 60.00 us | 311.00 us | 307.00 us | 3270 | 7 | 7 | 26530 | 2 | 2 | 15570 | 14733 | 12383 | 12383 | 648 | 565 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Prev Advances | Overlap Iters | Root Finds | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.72 ms | mixed | 989.00 us | 1.69 ms | 1.03 ms | -717.00 us | 111.00 us | -342.00 us | -34.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 24793 | 17796 | 17796 | 608 | 551 |
| 28 | 3.22 ms | ccl_bound | 1.01 ms | 1.53 ms | 680.00 us | -219.00 us | 91.00 us | -180.00 us | 320.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 22632 | 16826 | 16826 | 677 | 617 |
| 39 | 2.87 ms | on_target | 994.00 us | 1.52 ms | 354.00 us | 132.00 us | 106.00 us | -170.00 us | 646.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 22684 | 16528 | 16528 | 650 | 601 |
| 37 | 3.02 ms | ccl_bound | 996.00 us | 1.49 ms | 540.00 us | -22.00 us | 104.00 us | -135.00 us | 460.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 22361 | 16761 | 16761 | 597 | 533 |
| 29 | 2.90 ms | on_target | 1.00 ms | 1.48 ms | 418.00 us | 99.00 us | 98.00 us | -130.00 us | 582.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 22033 | 16367 | 16367 | 652 | 599 |
| 27 | 3.84 ms | mixed | 1.46 ms | 1.47 ms | 914.00 us | -841.00 us | -358.00 us | -118.00 us | 86.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 21427 | 16350 | 16350 | 645 | 592 |
| 169 | 3.41 ms | ccl_bound | 1.05 ms | 1.47 ms | 888.00 us | -408.00 us | 49.00 us | -117.00 us | 112.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 20039 | 14645 | 14645 | 667 | 580 |
| 31 | 2.92 ms | on_target | 1.01 ms | 1.45 ms | 468.00 us | 79.00 us | 93.00 us | -96.00 us | 532.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 21794 | 16164 | 16164 | 698 | 645 |
| 30 | 3.05 ms | ccl_bound | 995.00 us | 1.43 ms | 619.00 us | -47.00 us | 105.00 us | -82.00 us | 381.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 21499 | 16093 | 16093 | 652 | 611 |
| 36 | 3.05 ms | ccl_bound | 985.00 us | 1.41 ms | 653.00 us | -50.00 us | 115.00 us | -61.00 us | 347.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 21046 | 16140 | 16140 | 595 | 538 |
| 40 | 2.93 ms | on_target | 1.00 ms | 1.41 ms | 516.00 us | 70.00 us | 99.00 us | -61.00 us | 484.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 20831 | 15498 | 15498 | 567 | 522 |
| 32 | 2.69 ms | on_target | 999.00 us | 1.41 ms | 281.00 us | 311.00 us | 101.00 us | -58.00 us | 719.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 21215 | 15996 | 15996 | 657 | 613 |
| 35 | 2.94 ms | on_target | 1.00 ms | 1.40 ms | 537.00 us | 64.00 us | 99.00 us | -47.00 us | 463.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 21422 | 16603 | 16603 | 636 | 578 |
| 33 | 2.83 ms | on_target | 995.00 us | 1.38 ms | 459.00 us | 168.00 us | 105.00 us | -27.00 us | 541.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 20898 | 16082 | 16082 | 627 | 579 |
| 34 | 3.08 ms | ccl_bound | 1.00 ms | 1.38 ms | 696.00 us | -78.00 us | 95.00 us | -27.00 us | 304.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 20913 | 16178 | 16178 | 629 | 568 |
| 124 | 3.12 ms | ccl_bound | 985.00 us | 1.36 ms | 769.00 us | -115.00 us | 115.00 us | -11.00 us | 231.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 20059 | 14837 | 14837 | 606 | 533 |
| 123 | 2.83 ms | on_target | 988.00 us | 1.36 ms | 483.00 us | 172.00 us | 112.00 us | -6.00 us | 517.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 19860 | 14701 | 14701 | 639 | 571 |
| 120 | 2.86 ms | on_target | 1.00 ms | 1.34 ms | 511.00 us | 142.00 us | 95.00 us | 9.00 us | 489.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 19740 | 14925 | 14925 | 684 | 621 |
| 168 | 3.16 ms | mask_bound | 1.11 ms | 1.33 ms | 711.00 us | -158.00 us | -12.00 us | 16.00 us | 289.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 19499 | 14277 | 14277 | 578 | 498 |
| 53 | 2.86 ms | on_target | 1.01 ms | 1.33 ms | 524.00 us | 136.00 us | 88.00 us | 23.00 us | 476.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 | 19497 | 14931 | 14931 | 588 | 543 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Prev Advances | Overlap Iters | Root Finds | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.57 ms | roi_bound | 1.05 ms | 1.11 ms | 1.41 ms | -574.00 us | 49.00 us | 236.00 us | -409.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 17174 | 15313 | 15313 | 558 | 500 |
| 161 | 3.19 ms | roi_bound | 992.00 us | 1.16 ms | 1.04 ms | -190.00 us | 108.00 us | 191.00 us | -38.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 16546 | 12634 | 12634 | 639 | 583 |
| 38 | 3.72 ms | mixed | 989.00 us | 1.69 ms | 1.03 ms | -717.00 us | 111.00 us | -342.00 us | -34.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 24793 | 17796 | 17796 | 608 | 551 |
| 199 | 3.07 ms | roi_bound | 987.00 us | 1.04 ms | 1.03 ms | -66.00 us | 113.00 us | 305.00 us | -34.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 15039 | 12533 | 12533 | 619 | 531 |
| 20 | 3.23 ms | aggregate_under_stage_targets | 989.00 us | 1.24 ms | 996.00 us | -231.00 us | 111.00 us | 106.00 us | 4.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 18878 | 15395 | 15395 | 609 | 543 |
| 13 | 3.07 ms | aggregate_under_stage_targets | 1.00 ms | 1.08 ms | 982.00 us | -67.00 us | 100.00 us | 266.00 us | 18.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 16093 | 14002 | 14002 | 544 | 493 |
| 49 | 3.27 ms | aggregate_under_stage_targets | 1.01 ms | 1.31 ms | 948.00 us | -272.00 us | 92.00 us | 36.00 us | 52.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 19592 | 15182 | 15182 | 586 | 545 |
| 7 | 3.06 ms | aggregate_under_stage_targets | 1.04 ms | 1.10 ms | 927.00 us | -64.00 us | 61.00 us | 253.00 us | 73.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 16000 | 14025 | 14025 | 521 | 472 |
| 117 | 3.14 ms | aggregate_under_stage_targets | 991.00 us | 1.22 ms | 921.00 us | -136.00 us | 109.00 us | 127.00 us | 79.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 17734 | 13722 | 13722 | 601 | 555 |
| 121 | 3.23 ms | aggregate_under_stage_targets | 988.00 us | 1.32 ms | 920.00 us | -225.00 us | 112.00 us | 34.00 us | 80.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 19109 | 14456 | 14456 | 649 | 593 |
| 27 | 3.84 ms | mixed | 1.46 ms | 1.47 ms | 914.00 us | -841.00 us | -358.00 us | -118.00 us | 86.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 21427 | 16350 | 16350 | 645 | 592 |
| 160 | 3.06 ms | aggregate_under_stage_targets | 992.00 us | 1.17 ms | 889.00 us | -56.00 us | 108.00 us | 177.00 us | 111.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 16706 | 12600 | 12600 | 644 | 582 |
| 169 | 3.41 ms | ccl_bound | 1.05 ms | 1.47 ms | 888.00 us | -408.00 us | 49.00 us | -117.00 us | 112.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 20039 | 14645 | 14645 | 667 | 580 |
| 150 | 3.16 ms | mask_bound | 1.22 ms | 1.09 ms | 853.00 us | -164.00 us | -117.00 us | 258.00 us | 147.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 14258 | 11847 | 11847 | 681 | 612 |
| 153 | 3.07 ms | aggregate_under_stage_targets | 1.00 ms | 1.24 ms | 830.00 us | -73.00 us | 95.00 us | 113.00 us | 170.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 17829 | 13606 | 13606 | 678 | 604 |
| 163 | 2.93 ms | on_target | 1.01 ms | 1.11 ms | 808.00 us | 73.00 us | 90.00 us | 242.00 us | 192.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 15516 | 12038 | 12038 | 630 | 564 |
| 77 | 2.78 ms | on_target | 994.00 us | 994.00 us | 794.00 us | 218.00 us | 106.00 us | 356.00 us | 206.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 | 13854 | 11027 | 11027 | 474 | 436 |
| 116 | 3.04 ms | aggregate_under_stage_targets | 992.00 us | 1.25 ms | 793.00 us | -37.00 us | 108.00 us | 99.00 us | 207.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 18162 | 13979 | 13979 | 603 | 566 |
| 9 | 2.91 ms | on_target | 1.01 ms | 1.11 ms | 790.00 us | 90.00 us | 88.00 us | 243.00 us | 210.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 | 16419 | 14290 | 14290 | 606 | 552 |
| 157 | 2.92 ms | on_target | 1.01 ms | 1.12 ms | 786.00 us | 77.00 us | 88.00 us | 225.00 us | 214.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 15897 | 12309 | 12309 | 559 | 491 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Prev Advances | Overlap Iters | Root Finds | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.23 ms | aggregate_under_stage_targets | 988.00 us | 1.32 ms | 920.00 us | -225.00 us | 112.00 us | 34.00 us | 80.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 19109 | 14456 | 14456 | 649 | 593 |
| 3 | 3.57 ms | roi_bound | 1.05 ms | 1.11 ms | 1.41 ms | -574.00 us | 49.00 us | 236.00 us | -409.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 17174 | 15313 | 15313 | 558 | 500 |
| 117 | 3.14 ms | aggregate_under_stage_targets | 991.00 us | 1.22 ms | 921.00 us | -136.00 us | 109.00 us | 127.00 us | 79.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 17734 | 13722 | 13722 | 601 | 555 |
| 124 | 3.12 ms | ccl_bound | 985.00 us | 1.36 ms | 769.00 us | -115.00 us | 115.00 us | -11.00 us | 231.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 20059 | 14837 | 14837 | 606 | 533 |
| 130 | 2.90 ms | on_target | 1.02 ms | 1.11 ms | 764.00 us | 102.00 us | 80.00 us | 236.00 us | 236.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 15174 | 12246 | 12246 | 672 | 610 |
| 126 | 2.88 ms | on_target | 1.03 ms | 1.16 ms | 685.00 us | 124.00 us | 70.00 us | 190.00 us | 315.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 16463 | 12804 | 12804 | 596 | 527 |
| 116 | 3.04 ms | aggregate_under_stage_targets | 992.00 us | 1.25 ms | 793.00 us | -37.00 us | 108.00 us | 99.00 us | 207.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 18162 | 13979 | 13979 | 603 | 566 |
| 161 | 3.19 ms | roi_bound | 992.00 us | 1.16 ms | 1.04 ms | -190.00 us | 108.00 us | 191.00 us | -38.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 16546 | 12634 | 12634 | 639 | 583 |
| 131 | 2.69 ms | on_target | 1.00 ms | 1.03 ms | 649.00 us | 314.00 us | 96.00 us | 318.00 us | 351.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 14317 | 11739 | 11739 | 627 | 556 |
| 199 | 3.07 ms | roi_bound | 987.00 us | 1.04 ms | 1.03 ms | -66.00 us | 113.00 us | 305.00 us | -34.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 15039 | 12533 | 12533 | 619 | 531 |
| 160 | 3.06 ms | aggregate_under_stage_targets | 992.00 us | 1.17 ms | 889.00 us | -56.00 us | 108.00 us | 177.00 us | 111.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 16706 | 12600 | 12600 | 644 | 582 |
| 13 | 3.07 ms | aggregate_under_stage_targets | 1.00 ms | 1.08 ms | 982.00 us | -67.00 us | 100.00 us | 266.00 us | 18.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 16093 | 14002 | 14002 | 544 | 493 |
| 157 | 2.92 ms | on_target | 1.01 ms | 1.12 ms | 786.00 us | 77.00 us | 88.00 us | 225.00 us | 214.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 15897 | 12309 | 12309 | 559 | 491 |
| 20 | 3.23 ms | aggregate_under_stage_targets | 989.00 us | 1.24 ms | 996.00 us | -231.00 us | 111.00 us | 106.00 us | 4.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 18878 | 15395 | 15395 | 609 | 543 |
| 49 | 3.27 ms | aggregate_under_stage_targets | 1.01 ms | 1.31 ms | 948.00 us | -272.00 us | 92.00 us | 36.00 us | 52.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 19592 | 15182 | 15182 | 586 | 545 |
| 38 | 3.72 ms | mixed | 989.00 us | 1.69 ms | 1.03 ms | -717.00 us | 111.00 us | -342.00 us | -34.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 24793 | 17796 | 17796 | 608 | 551 |
| 7 | 3.06 ms | aggregate_under_stage_targets | 1.04 ms | 1.10 ms | 927.00 us | -64.00 us | 61.00 us | 253.00 us | 73.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 16000 | 14025 | 14025 | 521 | 472 |
| 150 | 3.16 ms | mask_bound | 1.22 ms | 1.09 ms | 853.00 us | -164.00 us | -117.00 us | 258.00 us | 147.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 14258 | 11847 | 11847 | 681 | 612 |
| 176 | 2.65 ms | on_target | 995.00 us | 1.05 ms | 607.00 us | 349.00 us | 105.00 us | 302.00 us | 393.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 15016 | 12512 | 12512 | 620 | 531 |
| 169 | 3.41 ms | ccl_bound | 1.05 ms | 1.47 ms | 888.00 us | -408.00 us | 49.00 us | -117.00 us | 112.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 20039 | 14645 | 14645 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Prev Advances | Overlap Iters | Root Finds | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.72 ms | mixed | 989.00 us | 1.69 ms | 1.03 ms | -717.00 us | 111.00 us | -342.00 us | -34.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 24793 | 17796 | 17796 | 608 | 551 |
| 39 | 2.87 ms | on_target | 994.00 us | 1.52 ms | 354.00 us | 132.00 us | 106.00 us | -170.00 us | 646.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 22684 | 16528 | 16528 | 650 | 601 |
| 28 | 3.22 ms | ccl_bound | 1.01 ms | 1.53 ms | 680.00 us | -219.00 us | 91.00 us | -180.00 us | 320.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 22632 | 16826 | 16826 | 677 | 617 |
| 29 | 2.90 ms | on_target | 1.00 ms | 1.48 ms | 418.00 us | 99.00 us | 98.00 us | -130.00 us | 582.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 22033 | 16367 | 16367 | 652 | 599 |
| 37 | 3.02 ms | ccl_bound | 996.00 us | 1.49 ms | 540.00 us | -22.00 us | 104.00 us | -135.00 us | 460.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 22361 | 16761 | 16761 | 597 | 533 |
| 31 | 2.92 ms | on_target | 1.01 ms | 1.45 ms | 468.00 us | 79.00 us | 93.00 us | -96.00 us | 532.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 21794 | 16164 | 16164 | 698 | 645 |
| 169 | 3.41 ms | ccl_bound | 1.05 ms | 1.47 ms | 888.00 us | -408.00 us | 49.00 us | -117.00 us | 112.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 20039 | 14645 | 14645 | 667 | 580 |
| 30 | 3.05 ms | ccl_bound | 995.00 us | 1.43 ms | 619.00 us | -47.00 us | 105.00 us | -82.00 us | 381.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 21499 | 16093 | 16093 | 652 | 611 |
| 40 | 2.93 ms | on_target | 1.00 ms | 1.41 ms | 516.00 us | 70.00 us | 99.00 us | -61.00 us | 484.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 20831 | 15498 | 15498 | 567 | 522 |
| 124 | 3.12 ms | ccl_bound | 985.00 us | 1.36 ms | 769.00 us | -115.00 us | 115.00 us | -11.00 us | 231.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 20059 | 14837 | 14837 | 606 | 533 |
| 168 | 3.16 ms | mask_bound | 1.11 ms | 1.33 ms | 711.00 us | -158.00 us | -12.00 us | 16.00 us | 289.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 19499 | 14277 | 14277 | 578 | 498 |
| 32 | 2.69 ms | on_target | 999.00 us | 1.41 ms | 281.00 us | 311.00 us | 101.00 us | -58.00 us | 719.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 21215 | 15996 | 15996 | 657 | 613 |
| 123 | 2.83 ms | on_target | 988.00 us | 1.36 ms | 483.00 us | 172.00 us | 112.00 us | -6.00 us | 517.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 19860 | 14701 | 14701 | 639 | 571 |
| 170 | 2.85 ms | on_target | 1.01 ms | 1.31 ms | 527.00 us | 148.00 us | 86.00 us | 40.00 us | 473.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 19112 | 13971 | 13971 | 535 | 463 |
| 27 | 3.84 ms | mixed | 1.46 ms | 1.47 ms | 914.00 us | -841.00 us | -358.00 us | -118.00 us | 86.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 21427 | 16350 | 16350 | 645 | 592 |
| 36 | 3.05 ms | ccl_bound | 985.00 us | 1.41 ms | 653.00 us | -50.00 us | 115.00 us | -61.00 us | 347.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 21046 | 16140 | 16140 | 595 | 538 |
| 171 | 3.05 ms | aggregate_under_stage_targets | 1.03 ms | 1.29 ms | 719.00 us | -47.00 us | 67.00 us | 57.00 us | 281.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 18691 | 13792 | 13792 | 548 | 469 |
| 120 | 2.86 ms | on_target | 1.00 ms | 1.34 ms | 511.00 us | 142.00 us | 95.00 us | 9.00 us | 489.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 19740 | 14925 | 14925 | 684 | 621 |
| 35 | 2.94 ms | on_target | 1.00 ms | 1.40 ms | 537.00 us | 64.00 us | 99.00 us | -47.00 us | 463.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 21422 | 16603 | 16603 | 636 | 578 |
| 33 | 2.83 ms | on_target | 995.00 us | 1.38 ms | 459.00 us | 168.00 us | 105.00 us | -27.00 us | 541.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 20898 | 16082 | 16082 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Prev Advances | Overlap Iters | Root Finds | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.72 ms | mixed | 989.00 us | 1.69 ms | 1.03 ms | -717.00 us | 111.00 us | -342.00 us | -34.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 24793 | 17796 | 17796 | 608 | 551 |
| 39 | 2.87 ms | on_target | 994.00 us | 1.52 ms | 354.00 us | 132.00 us | 106.00 us | -170.00 us | 646.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 22684 | 16528 | 16528 | 650 | 601 |
| 28 | 3.22 ms | ccl_bound | 1.01 ms | 1.53 ms | 680.00 us | -219.00 us | 91.00 us | -180.00 us | 320.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 22632 | 16826 | 16826 | 677 | 617 |
| 37 | 3.02 ms | ccl_bound | 996.00 us | 1.49 ms | 540.00 us | -22.00 us | 104.00 us | -135.00 us | 460.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 22361 | 16761 | 16761 | 597 | 533 |
| 29 | 2.90 ms | on_target | 1.00 ms | 1.48 ms | 418.00 us | 99.00 us | 98.00 us | -130.00 us | 582.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 22033 | 16367 | 16367 | 652 | 599 |
| 31 | 2.92 ms | on_target | 1.01 ms | 1.45 ms | 468.00 us | 79.00 us | 93.00 us | -96.00 us | 532.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 21794 | 16164 | 16164 | 698 | 645 |
| 30 | 3.05 ms | ccl_bound | 995.00 us | 1.43 ms | 619.00 us | -47.00 us | 105.00 us | -82.00 us | 381.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 21499 | 16093 | 16093 | 652 | 611 |
| 27 | 3.84 ms | mixed | 1.46 ms | 1.47 ms | 914.00 us | -841.00 us | -358.00 us | -118.00 us | 86.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 21427 | 16350 | 16350 | 645 | 592 |
| 35 | 2.94 ms | on_target | 1.00 ms | 1.40 ms | 537.00 us | 64.00 us | 99.00 us | -47.00 us | 463.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 21422 | 16603 | 16603 | 636 | 578 |
| 32 | 2.69 ms | on_target | 999.00 us | 1.41 ms | 281.00 us | 311.00 us | 101.00 us | -58.00 us | 719.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 21215 | 15996 | 15996 | 657 | 613 |
| 36 | 3.05 ms | ccl_bound | 985.00 us | 1.41 ms | 653.00 us | -50.00 us | 115.00 us | -61.00 us | 347.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 21046 | 16140 | 16140 | 595 | 538 |
| 34 | 3.08 ms | ccl_bound | 1.00 ms | 1.38 ms | 696.00 us | -78.00 us | 95.00 us | -27.00 us | 304.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 20913 | 16178 | 16178 | 629 | 568 |
| 33 | 2.83 ms | on_target | 995.00 us | 1.38 ms | 459.00 us | 168.00 us | 105.00 us | -27.00 us | 541.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 20898 | 16082 | 16082 | 627 | 579 |
| 40 | 2.93 ms | on_target | 1.00 ms | 1.41 ms | 516.00 us | 70.00 us | 99.00 us | -61.00 us | 484.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 20831 | 15498 | 15498 | 567 | 522 |
| 124 | 3.12 ms | ccl_bound | 985.00 us | 1.36 ms | 769.00 us | -115.00 us | 115.00 us | -11.00 us | 231.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 20059 | 14837 | 14837 | 606 | 533 |
| 169 | 3.41 ms | ccl_bound | 1.05 ms | 1.47 ms | 888.00 us | -408.00 us | 49.00 us | -117.00 us | 112.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 20039 | 14645 | 14645 | 667 | 580 |
| 123 | 2.83 ms | on_target | 988.00 us | 1.36 ms | 483.00 us | 172.00 us | 112.00 us | -6.00 us | 517.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 19860 | 14701 | 14701 | 639 | 571 |
| 50 | 2.75 ms | on_target | 990.00 us | 1.32 ms | 430.00 us | 254.00 us | 110.00 us | 25.00 us | 570.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 19812 | 15348 | 15348 | 608 | 560 |
| 120 | 2.86 ms | on_target | 1.00 ms | 1.34 ms | 511.00 us | 142.00 us | 95.00 us | 9.00 us | 489.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 19740 | 14925 | 14925 | 684 | 621 |
| 111 | 2.86 ms | on_target | 1.02 ms | 1.32 ms | 514.00 us | 139.00 us | 77.00 us | 26.00 us | 486.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 19625 | 14949 | 14949 | 580 | 548 |

