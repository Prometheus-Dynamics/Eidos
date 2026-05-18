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
| estimated_total | 2.74 ms | 2.71 ms | 3.20 ms | 5.99 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 983.12 us | 964.46 us | 1.10 ms | 1.43 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.20 ms | 1.19 ms | 1.46 ms | 1.76 ms |
| run_length_ccl_scan | 1.17 ms | 1.16 ms | 1.42 ms | 1.71 ms |
| run_length_ccl_finalize | 27.47 us | 27.24 us | 36.70 us | 46.20 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 27.47 us | 27.24 us | 36.70 us | 46.20 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 558.80 us | 531.32 us | 942.56 us | 3.84 ms |
| roi_decode | 10.64 us | 9.57 us | 18.83 us | 51.13 us |
| roi_prefilter_candidate_decode_total | 569.81 us | 543.02 us | 956.78 us | 3.84 ms |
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
| > 3.00 ms | 31 |
| > 3.50 ms | 3 |
| > 4.00 ms | 1 |
| real max | 5.99 ms |
| diagnostic max without single slowest frame | 3.75 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 5 |
| ccl_bound | 11 |
| roi_bound | 4 |
| mixed | 1 |
| aggregate_under_stage_targets | 10 |
| total | 31 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 5 |
| ccl | 11 |
| roi | 4 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 1 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 10 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Prev Advances | Overlap Iters | Root Finds | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 22 | 5.99 ms | roi_bound | 953.00 us | 1.19 ms | 3.84 ms | 3582 | 7 | 7 | 16498 | 0 | 0 | 17497 | 16695 | 13967 | 13967 | 633 | 581 |
| 38 | 3.75 ms | mixed | 953.00 us | 1.75 ms | 1.04 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 24793 | 17796 | 17796 | 608 | 551 |
| 3 | 3.61 ms | roi_bound | 987.00 us | 1.16 ms | 1.46 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 17174 | 15313 | 15313 | 558 | 500 |
| 27 | 3.37 ms | ccl_bound | 962.00 us | 1.49 ms | 912.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 21427 | 16350 | 16350 | 645 | 592 |
| 121 | 3.27 ms | aggregate_under_stage_targets | 977.00 us | 1.35 ms | 942.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 19109 | 14456 | 14456 | 649 | 593 |
| 49 | 3.26 ms | ccl_bound | 963.00 us | 1.35 ms | 947.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 19592 | 15182 | 15182 | 586 | 545 |
| 5 | 3.23 ms | mask_bound | 1.43 ms | 1.16 ms | 652.00 us | 2901 | 9 | 9 | 23413 | 2 | 0 | 18001 | 17161 | 15154 | 15154 | 571 | 517 |
| 20 | 3.23 ms | aggregate_under_stage_targets | 952.00 us | 1.29 ms | 994.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 18878 | 15395 | 15395 | 609 | 543 |
| 161 | 3.23 ms | roi_bound | 956.00 us | 1.21 ms | 1.06 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 16546 | 12634 | 12634 | 639 | 583 |
| 124 | 3.20 ms | ccl_bound | 986.00 us | 1.43 ms | 780.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 20059 | 14837 | 14837 | 606 | 533 |
| 169 | 3.19 ms | ccl_bound | 990.00 us | 1.40 ms | 801.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 20039 | 14645 | 14645 | 667 | 580 |
| 28 | 3.19 ms | ccl_bound | 963.00 us | 1.55 ms | 671.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 22632 | 16826 | 16826 | 677 | 617 |
| 0 | 3.18 ms | mask_bound | 1.22 ms | 1.26 ms | 695.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 18302 | 15796 | 15796 | 629 | 568 |
| 117 | 3.15 ms | aggregate_under_stage_targets | 956.00 us | 1.26 ms | 926.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 17734 | 13722 | 13722 | 601 | 555 |
| 70 | 3.14 ms | aggregate_under_stage_targets | 992.00 us | 1.19 ms | 954.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 | 16294 | 12493 | 12493 | 486 | 442 |
| 164 | 3.14 ms | mask_bound | 1.14 ms | 1.21 ms | 788.00 us | 4197 | 11 | 11 | 28866 | 2 | 1 | 16042 | 15228 | 11922 | 11922 | 612 | 535 |
| 34 | 3.09 ms | ccl_bound | 966.00 us | 1.42 ms | 703.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 20913 | 16178 | 16178 | 629 | 568 |
| 199 | 3.09 ms | roi_bound | 961.00 us | 1.08 ms | 1.04 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 15039 | 12533 | 12533 | 619 | 531 |
| 42 | 3.08 ms | mask_bound | 1.26 ms | 1.31 ms | 514.00 us | 4747 | 7 | 7 | 14681 | 0 | 0 | 19010 | 18174 | 14301 | 14301 | 553 | 515 |
| 36 | 3.08 ms | ccl_bound | 958.00 us | 1.46 ms | 657.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 21046 | 16140 | 16140 | 595 | 538 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Prev Advances | Overlap Iters | Root Finds | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 5 | 3.23 ms | mask_bound | 1.43 ms | 1.16 ms | 652.00 us | 2901 | 9 | 9 | 23413 | 2 | 0 | 18001 | 17161 | 15154 | 15154 | 571 | 517 |
| 104 | 2.90 ms | on_target | 1.40 ms | 1.07 ms | 423.00 us | 3583 | 6 | 6 | 16331 | 3 | 1 | 14762 | 13942 | 11217 | 11217 | 436 | 398 |
| 184 | 2.89 ms | on_target | 1.36 ms | 1.17 ms | 359.00 us | 4119 | 5 | 5 | 14137 | 2 | 1 | 16974 | 16148 | 12923 | 12923 | 580 | 512 |
| 42 | 3.08 ms | mask_bound | 1.26 ms | 1.31 ms | 514.00 us | 4747 | 7 | 7 | 14681 | 0 | 0 | 19010 | 18174 | 14301 | 14301 | 553 | 515 |
| 0 | 3.18 ms | mask_bound | 1.22 ms | 1.26 ms | 695.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 18302 | 15796 | 15796 | 629 | 568 |
| 164 | 3.14 ms | mask_bound | 1.14 ms | 1.21 ms | 788.00 us | 4197 | 11 | 11 | 28866 | 2 | 1 | 16042 | 15228 | 11922 | 11922 | 612 | 535 |
| 71 | 2.82 ms | on_target | 1.12 ms | 1.12 ms | 572.00 us | 4170 | 8 | 8 | 18936 | 1 | 0 | 15944 | 15120 | 11809 | 11809 | 456 | 421 |
| 7 | 3.01 ms | mask_bound | 1.12 ms | 1.13 ms | 762.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 16000 | 14025 | 14025 | 521 | 472 |
| 6 | 2.68 ms | on_target | 1.11 ms | 1.13 ms | 432.00 us | 2692 | 5 | 5 | 16160 | 1 | 0 | 16975 | 16154 | 14339 | 14339 | 527 | 471 |
| 4 | 2.78 ms | on_target | 1.10 ms | 1.15 ms | 533.00 us | 2664 | 8 | 8 | 15958 | 2 | 0 | 17673 | 16826 | 15081 | 15081 | 582 | 510 |
| 102 | 2.27 ms | on_target | 1.08 ms | 1.00 ms | 193.00 us | 3167 | 3 | 3 | 8758 | 2 | 2 | 14286 | 13454 | 11150 | 11150 | 425 | 394 |
| 122 | 2.77 ms | on_target | 1.07 ms | 1.35 ms | 351.00 us | 5562 | 6 | 6 | 15110 | 4 | 1 | 19895 | 19077 | 14381 | 14381 | 545 | 497 |
| 84 | 2.43 ms | on_target | 1.06 ms | 1.01 ms | 357.00 us | 3447 | 6 | 6 | 12975 | 2 | 2 | 13697 | 12895 | 10305 | 10305 | 499 | 444 |
| 60 | 2.82 ms | on_target | 1.06 ms | 1.28 ms | 483.00 us | 4761 | 6 | 6 | 15492 | 2 | 0 | 18562 | 17750 | 13844 | 13844 | 601 | 558 |
| 9 | 3.02 ms | aggregate_under_stage_targets | 1.05 ms | 1.17 ms | 795.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 | 16419 | 14290 | 14290 | 606 | 552 |
| 123 | 3.06 ms | ccl_bound | 1.03 ms | 1.47 ms | 567.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 19860 | 14701 | 14701 | 639 | 571 |
| 143 | 2.50 ms | on_target | 1.03 ms | 1.13 ms | 336.00 us | 4167 | 5 | 5 | 15146 | 3 | 2 | 15924 | 15121 | 11837 | 11837 | 561 | 481 |
| 86 | 2.60 ms | on_target | 1.03 ms | 967.00 us | 608.00 us | 3141 | 10 | 10 | 21648 | 3 | 1 | 13689 | 12888 | 10598 | 10598 | 552 | 502 |
| 85 | 2.28 ms | on_target | 1.02 ms | 1.00 ms | 259.00 us | 3379 | 4 | 4 | 9494 | 2 | 2 | 13842 | 13032 | 10497 | 10497 | 552 | 518 |
| 45 | 3.08 ms | aggregate_under_stage_targets | 1.01 ms | 1.32 ms | 751.00 us | 4728 | 11 | 11 | 24303 | 3 | 1 | 19890 | 19074 | 15215 | 15215 | 575 | 522 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Prev Advances | Overlap Iters | Root Finds | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.75 ms | mixed | 953.00 us | 1.75 ms | 1.04 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 24793 | 17796 | 17796 | 608 | 551 |
| 39 | 2.88 ms | on_target | 952.00 us | 1.57 ms | 358.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 22684 | 16528 | 16528 | 650 | 601 |
| 28 | 3.19 ms | ccl_bound | 963.00 us | 1.55 ms | 671.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 22632 | 16826 | 16826 | 677 | 617 |
| 37 | 3.03 ms | ccl_bound | 955.00 us | 1.53 ms | 545.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 22361 | 16761 | 16761 | 597 | 533 |
| 29 | 2.89 ms | on_target | 953.00 us | 1.51 ms | 424.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 22033 | 16367 | 16367 | 652 | 599 |
| 31 | 2.93 ms | on_target | 967.00 us | 1.50 ms | 469.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 21794 | 16164 | 16164 | 698 | 645 |
| 27 | 3.37 ms | ccl_bound | 962.00 us | 1.49 ms | 912.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 21427 | 16350 | 16350 | 645 | 592 |
| 30 | 3.06 ms | ccl_bound | 959.00 us | 1.48 ms | 620.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 21499 | 16093 | 16093 | 652 | 611 |
| 123 | 3.06 ms | ccl_bound | 1.03 ms | 1.47 ms | 567.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 19860 | 14701 | 14701 | 639 | 571 |
| 36 | 3.08 ms | ccl_bound | 958.00 us | 1.46 ms | 657.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 21046 | 16140 | 16140 | 595 | 538 |
| 40 | 2.96 ms | on_target | 970.00 us | 1.46 ms | 525.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 20831 | 15498 | 15498 | 567 | 522 |
| 32 | 2.70 ms | on_target | 959.00 us | 1.45 ms | 283.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 21215 | 15996 | 15996 | 657 | 613 |
| 35 | 2.97 ms | on_target | 977.00 us | 1.45 ms | 542.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 21422 | 16603 | 16603 | 636 | 578 |
| 33 | 2.87 ms | on_target | 976.00 us | 1.43 ms | 463.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 20898 | 16082 | 16082 | 627 | 579 |
| 124 | 3.20 ms | ccl_bound | 986.00 us | 1.43 ms | 780.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 20059 | 14837 | 14837 | 606 | 533 |
| 34 | 3.09 ms | ccl_bound | 966.00 us | 1.42 ms | 703.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 20913 | 16178 | 16178 | 629 | 568 |
| 169 | 3.19 ms | ccl_bound | 990.00 us | 1.40 ms | 801.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 20039 | 14645 | 14645 | 667 | 580 |
| 120 | 2.87 ms | on_target | 972.00 us | 1.38 ms | 515.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 19740 | 14925 | 14925 | 684 | 621 |
| 53 | 2.87 ms | on_target | 963.00 us | 1.38 ms | 528.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 | 19497 | 14931 | 14931 | 588 | 543 |
| 50 | 2.76 ms | on_target | 955.00 us | 1.37 ms | 436.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 19812 | 15348 | 15348 | 608 | 560 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Prev Advances | Overlap Iters | Root Finds | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 22 | 5.99 ms | roi_bound | 953.00 us | 1.19 ms | 3.84 ms | 3582 | 7 | 7 | 16498 | 0 | 0 | 17497 | 16695 | 13967 | 13967 | 633 | 581 |
| 3 | 3.61 ms | roi_bound | 987.00 us | 1.16 ms | 1.46 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 17174 | 15313 | 15313 | 558 | 500 |
| 161 | 3.23 ms | roi_bound | 956.00 us | 1.21 ms | 1.06 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 16546 | 12634 | 12634 | 639 | 583 |
| 199 | 3.09 ms | roi_bound | 961.00 us | 1.08 ms | 1.04 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 15039 | 12533 | 12533 | 619 | 531 |
| 38 | 3.75 ms | mixed | 953.00 us | 1.75 ms | 1.04 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 24793 | 17796 | 17796 | 608 | 551 |
| 20 | 3.23 ms | aggregate_under_stage_targets | 952.00 us | 1.29 ms | 994.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 18878 | 15395 | 15395 | 609 | 543 |
| 13 | 3.06 ms | aggregate_under_stage_targets | 963.00 us | 1.10 ms | 991.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 16093 | 14002 | 14002 | 544 | 493 |
| 70 | 3.14 ms | aggregate_under_stage_targets | 992.00 us | 1.19 ms | 954.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 | 16294 | 12493 | 12493 | 486 | 442 |
| 49 | 3.26 ms | ccl_bound | 963.00 us | 1.35 ms | 947.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 19592 | 15182 | 15182 | 586 | 545 |
| 121 | 3.27 ms | aggregate_under_stage_targets | 977.00 us | 1.35 ms | 942.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 19109 | 14456 | 14456 | 649 | 593 |
| 117 | 3.15 ms | aggregate_under_stage_targets | 956.00 us | 1.26 ms | 926.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 17734 | 13722 | 13722 | 601 | 555 |
| 27 | 3.37 ms | ccl_bound | 962.00 us | 1.49 ms | 912.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 21427 | 16350 | 16350 | 645 | 592 |
| 160 | 3.07 ms | aggregate_under_stage_targets | 956.00 us | 1.22 ms | 888.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 16706 | 12600 | 12600 | 644 | 582 |
| 150 | 2.86 ms | on_target | 955.00 us | 1.05 ms | 859.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 14258 | 11847 | 11847 | 681 | 612 |
| 163 | 2.99 ms | on_target | 989.00 us | 1.17 ms | 830.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 15516 | 12038 | 12038 | 630 | 564 |
| 153 | 3.06 ms | aggregate_under_stage_targets | 963.00 us | 1.27 ms | 821.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 17829 | 13606 | 13606 | 678 | 604 |
| 77 | 2.79 ms | on_target | 953.00 us | 1.03 ms | 803.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 | 13854 | 11027 | 11027 | 474 | 436 |
| 116 | 3.05 ms | aggregate_under_stage_targets | 956.00 us | 1.29 ms | 802.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 18162 | 13979 | 13979 | 603 | 566 |
| 169 | 3.19 ms | ccl_bound | 990.00 us | 1.40 ms | 801.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 20039 | 14645 | 14645 | 667 | 580 |
| 9 | 3.02 ms | aggregate_under_stage_targets | 1.05 ms | 1.17 ms | 795.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 | 16419 | 14290 | 14290 | 606 | 552 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Prev Advances | Overlap Iters | Root Finds | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.27 ms | aggregate_under_stage_targets | 977.00 us | 1.35 ms | 942.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 19109 | 14456 | 14456 | 649 | 593 |
| 3 | 3.61 ms | roi_bound | 987.00 us | 1.16 ms | 1.46 ms | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 17174 | 15313 | 15313 | 558 | 500 |
| 117 | 3.15 ms | aggregate_under_stage_targets | 956.00 us | 1.26 ms | 926.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 17734 | 13722 | 13722 | 601 | 555 |
| 124 | 3.20 ms | ccl_bound | 986.00 us | 1.43 ms | 780.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 20059 | 14837 | 14837 | 606 | 533 |
| 130 | 2.85 ms | on_target | 962.00 us | 1.13 ms | 754.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 15174 | 12246 | 12246 | 672 | 610 |
| 126 | 2.87 ms | on_target | 976.00 us | 1.20 ms | 685.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 16463 | 12804 | 12804 | 596 | 527 |
| 116 | 3.05 ms | aggregate_under_stage_targets | 956.00 us | 1.29 ms | 802.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 18162 | 13979 | 13979 | 603 | 566 |
| 161 | 3.23 ms | roi_bound | 956.00 us | 1.21 ms | 1.06 ms | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 16546 | 12634 | 12634 | 639 | 583 |
| 131 | 2.67 ms | on_target | 954.00 us | 1.07 ms | 640.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 14317 | 11739 | 11739 | 627 | 556 |
| 199 | 3.09 ms | roi_bound | 961.00 us | 1.08 ms | 1.04 ms | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 15039 | 12533 | 12533 | 619 | 531 |
| 160 | 3.07 ms | aggregate_under_stage_targets | 956.00 us | 1.22 ms | 888.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 16706 | 12600 | 12600 | 644 | 582 |
| 13 | 3.06 ms | aggregate_under_stage_targets | 963.00 us | 1.10 ms | 991.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 16093 | 14002 | 14002 | 544 | 493 |
| 157 | 2.91 ms | on_target | 957.00 us | 1.16 ms | 789.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 15897 | 12309 | 12309 | 559 | 491 |
| 20 | 3.23 ms | aggregate_under_stage_targets | 952.00 us | 1.29 ms | 994.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 18878 | 15395 | 15395 | 609 | 543 |
| 49 | 3.26 ms | ccl_bound | 963.00 us | 1.35 ms | 947.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 19592 | 15182 | 15182 | 586 | 545 |
| 38 | 3.75 ms | mixed | 953.00 us | 1.75 ms | 1.04 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 24793 | 17796 | 17796 | 608 | 551 |
| 7 | 3.01 ms | mask_bound | 1.12 ms | 1.13 ms | 762.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 16000 | 14025 | 14025 | 521 | 472 |
| 150 | 2.86 ms | on_target | 955.00 us | 1.05 ms | 859.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 14258 | 11847 | 11847 | 681 | 612 |
| 176 | 2.67 ms | on_target | 978.00 us | 1.08 ms | 615.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 15016 | 12512 | 12512 | 620 | 531 |
| 169 | 3.19 ms | ccl_bound | 990.00 us | 1.40 ms | 801.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 20039 | 14645 | 14645 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Prev Advances | Overlap Iters | Root Finds | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.75 ms | mixed | 953.00 us | 1.75 ms | 1.04 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 24793 | 17796 | 17796 | 608 | 551 |
| 39 | 2.88 ms | on_target | 952.00 us | 1.57 ms | 358.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 22684 | 16528 | 16528 | 650 | 601 |
| 28 | 3.19 ms | ccl_bound | 963.00 us | 1.55 ms | 671.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 22632 | 16826 | 16826 | 677 | 617 |
| 29 | 2.89 ms | on_target | 953.00 us | 1.51 ms | 424.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 22033 | 16367 | 16367 | 652 | 599 |
| 37 | 3.03 ms | ccl_bound | 955.00 us | 1.53 ms | 545.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 22361 | 16761 | 16761 | 597 | 533 |
| 31 | 2.93 ms | on_target | 967.00 us | 1.50 ms | 469.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 21794 | 16164 | 16164 | 698 | 645 |
| 169 | 3.19 ms | ccl_bound | 990.00 us | 1.40 ms | 801.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 20039 | 14645 | 14645 | 667 | 580 |
| 30 | 3.06 ms | ccl_bound | 959.00 us | 1.48 ms | 620.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 21499 | 16093 | 16093 | 652 | 611 |
| 40 | 2.96 ms | on_target | 970.00 us | 1.46 ms | 525.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 20831 | 15498 | 15498 | 567 | 522 |
| 124 | 3.20 ms | ccl_bound | 986.00 us | 1.43 ms | 780.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 20059 | 14837 | 14837 | 606 | 533 |
| 168 | 3.04 ms | ccl_bound | 964.00 us | 1.36 ms | 708.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 19499 | 14277 | 14277 | 578 | 498 |
| 32 | 2.70 ms | on_target | 959.00 us | 1.45 ms | 283.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 21215 | 15996 | 15996 | 657 | 613 |
| 123 | 3.06 ms | ccl_bound | 1.03 ms | 1.47 ms | 567.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 19860 | 14701 | 14701 | 639 | 571 |
| 170 | 2.83 ms | on_target | 954.00 us | 1.35 ms | 525.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 19112 | 13971 | 13971 | 535 | 463 |
| 27 | 3.37 ms | ccl_bound | 962.00 us | 1.49 ms | 912.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 21427 | 16350 | 16350 | 645 | 592 |
| 36 | 3.08 ms | ccl_bound | 958.00 us | 1.46 ms | 657.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 21046 | 16140 | 16140 | 595 | 538 |
| 171 | 3.00 ms | on_target | 953.00 us | 1.33 ms | 710.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 18691 | 13792 | 13792 | 548 | 469 |
| 120 | 2.87 ms | on_target | 972.00 us | 1.38 ms | 515.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 19740 | 14925 | 14925 | 684 | 621 |
| 35 | 2.97 ms | on_target | 977.00 us | 1.45 ms | 542.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 21422 | 16603 | 16603 | 636 | 578 |
| 33 | 2.87 ms | on_target | 976.00 us | 1.43 ms | 463.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 20898 | 16082 | 16082 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Prev Advances | Overlap Iters | Root Finds | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.75 ms | mixed | 953.00 us | 1.75 ms | 1.04 ms | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 24793 | 17796 | 17796 | 608 | 551 |
| 39 | 2.88 ms | on_target | 952.00 us | 1.57 ms | 358.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 22684 | 16528 | 16528 | 650 | 601 |
| 28 | 3.19 ms | ccl_bound | 963.00 us | 1.55 ms | 671.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 22632 | 16826 | 16826 | 677 | 617 |
| 37 | 3.03 ms | ccl_bound | 955.00 us | 1.53 ms | 545.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 22361 | 16761 | 16761 | 597 | 533 |
| 29 | 2.89 ms | on_target | 953.00 us | 1.51 ms | 424.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 22033 | 16367 | 16367 | 652 | 599 |
| 31 | 2.93 ms | on_target | 967.00 us | 1.50 ms | 469.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 21794 | 16164 | 16164 | 698 | 645 |
| 30 | 3.06 ms | ccl_bound | 959.00 us | 1.48 ms | 620.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 21499 | 16093 | 16093 | 652 | 611 |
| 27 | 3.37 ms | ccl_bound | 962.00 us | 1.49 ms | 912.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 21427 | 16350 | 16350 | 645 | 592 |
| 35 | 2.97 ms | on_target | 977.00 us | 1.45 ms | 542.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 21422 | 16603 | 16603 | 636 | 578 |
| 32 | 2.70 ms | on_target | 959.00 us | 1.45 ms | 283.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 21215 | 15996 | 15996 | 657 | 613 |
| 36 | 3.08 ms | ccl_bound | 958.00 us | 1.46 ms | 657.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 21046 | 16140 | 16140 | 595 | 538 |
| 34 | 3.09 ms | ccl_bound | 966.00 us | 1.42 ms | 703.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 20913 | 16178 | 16178 | 629 | 568 |
| 33 | 2.87 ms | on_target | 976.00 us | 1.43 ms | 463.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 20898 | 16082 | 16082 | 627 | 579 |
| 40 | 2.96 ms | on_target | 970.00 us | 1.46 ms | 525.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 20831 | 15498 | 15498 | 567 | 522 |
| 124 | 3.20 ms | ccl_bound | 986.00 us | 1.43 ms | 780.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 20059 | 14837 | 14837 | 606 | 533 |
| 169 | 3.19 ms | ccl_bound | 990.00 us | 1.40 ms | 801.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 20039 | 14645 | 14645 | 667 | 580 |
| 123 | 3.06 ms | ccl_bound | 1.03 ms | 1.47 ms | 567.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 19860 | 14701 | 14701 | 639 | 571 |
| 50 | 2.76 ms | on_target | 955.00 us | 1.37 ms | 436.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 19812 | 15348 | 15348 | 608 | 560 |
| 120 | 2.87 ms | on_target | 972.00 us | 1.38 ms | 515.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 19740 | 14925 | 14925 | 684 | 621 |
| 111 | 2.83 ms | on_target | 959.00 us | 1.35 ms | 515.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 19625 | 14949 | 14949 | 580 | 548 |
