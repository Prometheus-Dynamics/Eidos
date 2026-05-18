# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `/var/lib/helios/eidos-opencv-neon/eidos/input/recording_7d7ca24f_1280x800_gray.raw`
- size: 1280x800
- frames: 200
- prefilter: roi_ccl=run_length, mask_mode=box_local_high_pass, roi_contour_algorithm=suzuki_external, roi_report_mode=fast_no_report, roi_timing_diagnostics=true, min_width=20, min_height=20, min_area=300, max_area=4294967295, min_extent_percent=15, max_extent_percent=90, min_aspect_x100=0, max_aspect_x100=300, roi_pad=2, roi_pad_max=2, roi_pad_divisor=8, merge_gap=0, max_rois=18446744073709551615, mask_row_bands=1, ccl_bands=4

| Diagnostic Feature | Active |
| --- | ---: |
| ccl-substage-timing | false |
| ccl-root-hit-diagnostics | false |
| threshold-substage-timing | false |

| roi-timing-diagnostics | true |

> Diagnostic features are active; use these timings for attribution, not production gate comparison.

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| estimated_total | 2.72 ms | 2.69 ms | 3.23 ms | 3.80 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 985.48 us | 1.15 ms | 1.61 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.16 ms | 1.14 ms | 1.41 ms | 1.77 ms |
| run_length_ccl_scan | 1.13 ms | 1.11 ms | 1.38 ms | 1.72 ms |
| run_length_ccl_finalize | 25.94 us | 25.39 us | 34.63 us | 44.96 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 25.94 us | 25.39 us | 34.63 us | 44.96 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 544.44 us | 523.24 us | 918.46 us | 1.41 ms |
| roi_decode | 10.25 us | 9.48 us | 21.67 us | 37.13 us |
| roi_prefilter_candidate_decode_total | 554.97 us | 532.04 us | 931.30 us | 1.43 ms |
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
| > 2.50 ms | 150 |
| > 3.00 ms | 27 |
| > 3.50 ms | 4 |
| > 4.00 ms | 0 |
| real max | 3.80 ms |
| diagnostic max without single slowest frame | 3.54 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 4 |
| ccl_bound | 6 |
| roi_bound | 4 |
| mixed | 2 |
| aggregate_under_stage_targets | 11 |
| total | 27 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 4 |
| ccl | 6 |
| roi | 4 |
| mask+ccl | 1 |
| mask+roi | 0 |
| ccl+roi | 1 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 11 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 38 | 3.80 ms | 983.00 us | 1.77 ms | 1.05 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| ccl | 38 | 3.80 ms | 983.00 us | 1.77 ms | 1.05 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| roi | 3 | 3.51 ms | 1.00 ms | 1.10 ms | 1.41 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.80 ms | 1.77 ms | 1.05 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.80 ms | 1.77 ms | 1.05 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.51 ms | 1.10 ms | 1.41 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.51 ms | 1.00 ms | 1.10 ms | 1.41 ms | 13 | 51782 | 13 | 51782 | 16368 | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 176 | 3.52 ms | 1.01 ms | 1.10 ms | 1.41 ms | 9 | 29119 | 9 | 29119 | 10192 | 5 | 3424 | 15847 | 24.95% | 71.79% | 3.24% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.41 ms
- merged_rois: 13
- merged_roi_area: 51782
- largest_roi_area: 16368

| Rank | ROI Area | Share |
| ---: | ---: | ---: |
| 1 | 16368 | 31.60% |
| 2 | 13254 | 25.59% |
| 3 | 3690 | 7.12% |
| 4 | 2835 | 5.47% |
| 5 | 2700 | 5.21% |
| 6 | 2124 | 4.10% |
| 7 | 2100 | 4.05% |
| 8 | 2080 | 4.01% |


## Worst ROI Frame Timing Breakdown

- frame: 3
- roi_time: 1.41 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 391.00 us | 16368 | 0 | 27.71% | 31.60% |
| 2 | 338.00 us | 13254 | 0 | 23.95% | 25.59% |
| 3 | 113.00 us | 3690 | 0 | 8.00% | 7.12% |
| 4 | 89.00 us | 2835 | 0 | 6.30% | 5.47% |
| 5 | 86.00 us | 2700 | 0 | 6.09% | 5.21% |
| 6 | 63.00 us | 2080 | 0 | 4.46% | 4.01% |
| 7 | 60.00 us | 2100 | 0 | 4.25% | 4.05% |
| 8 | 59.00 us | 1974 | 0 | 4.18% | 3.81% |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 20 | 3.34 ms | 341.00 us | 1.08 ms | 1.26 ms | 998.00 us | 20.00 us | 89.00 us | 2.00 us | 19706 | 13 | 34001 |
| 116 | 3.25 ms | 251.00 us | 1.09 ms | 1.26 ms | 899.00 us | 14.00 us | 85.00 us | 101.00 us | 18987 | 6 | 40701 |
| 49 | 3.23 ms | 231.00 us | 993.00 us | 1.30 ms | 934.00 us | 107.00 us | 46.00 us | 66.00 us | 20388 | 11 | 30573 |
| 121 | 3.22 ms | 224.00 us | 983.00 us | 1.30 ms | 943.00 us | 117.00 us | 53.00 us | 57.00 us | 19949 | 8 | 57681 |
| 117 | 3.16 ms | 158.00 us | 1.02 ms | 1.22 ms | 918.00 us | 84.00 us | 127.00 us | 82.00 us | 18552 | 8 | 45267 |
| 169 | 3.12 ms | 122.00 us | 979.00 us | 1.35 ms | 796.00 us | 121.00 us | 3.00 us | 204.00 us | 20835 | 12 | 29067 |
| 124 | 3.10 ms | 99.00 us | 990.00 us | 1.35 ms | 760.00 us | 110.00 us | 2.00 us | 240.00 us | 20882 | 8 | 44015 |
| 160 | 3.08 ms | 75.00 us | 1.02 ms | 1.17 ms | 886.00 us | 83.00 us | 178.00 us | 114.00 us | 17533 | 8 | 35434 |
| 13 | 3.04 ms | 41.00 us | 983.00 us | 1.07 ms | 985.00 us | 117.00 us | 278.00 us | 15.00 us | 16921 | 9 | 35425 |
| 153 | 3.02 ms | 22.00 us | 971.00 us | 1.23 ms | 816.00 us | 129.00 us | 116.00 us | 184.00 us | 18634 | 11 | 28666 |
| 45 | 3.01 ms | 11.00 us | 984.00 us | 1.28 ms | 746.00 us | 116.00 us | 70.00 us | 254.00 us | 19890 | 11 | 24303 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 11 | 208.26 | 802 |
| mask_excess_over_stage_target_us | 0 | 70.52 | 506 |
| ccl_excess_over_stage_target_us | 0 | 39.37 | 417 |
| roi_excess_over_stage_target_us | 0 | 35.93 | 411 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 7 |
| ccl | 13 |
| roi | 7 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.80 ms | mixed | 983.00 us | 1.77 ms | 1.05 ms | -802.00 us | 117.00 us | -417.00 us | -51.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 33 | 3.54 ms | mixed | 1.61 ms | 1.46 ms | 474.00 us | -545.00 us | -506.00 us | -114.00 us | 526.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 176 | 3.52 ms | roi_bound | 1.01 ms | 1.10 ms | 1.41 ms | -524.00 us | 87.00 us | 246.00 us | -406.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 3 | 3.51 ms | roi_bound | 1.00 ms | 1.10 ms | 1.41 ms | -509.00 us | 100.00 us | 253.00 us | -411.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 20 | 3.34 ms | aggregate_under_stage_targets | 1.08 ms | 1.26 ms | 998.00 us | -341.00 us | 20.00 us | 89.00 us | 2.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 27 | 3.31 ms | ccl_bound | 977.00 us | 1.43 ms | 912.00 us | -315.00 us | 123.00 us | -76.00 us | 88.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 94 | 3.27 ms | mask_bound | 1.55 ms | 1.20 ms | 516.00 us | -270.00 us | -450.00 us | 147.00 us | 484.00 us | 5112 | 7 | 7 | 17698 | 2 | 2 | 17680 | 5571 | 11674 | 435 | 16868 | 12616 | 12616 | 0 | 0 | 507 | 459 |
| 116 | 3.25 ms | aggregate_under_stage_targets | 1.09 ms | 1.26 ms | 899.00 us | -251.00 us | 14.00 us | 85.00 us | 101.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 49 | 3.23 ms | aggregate_under_stage_targets | 993.00 us | 1.30 ms | 934.00 us | -231.00 us | 107.00 us | 46.00 us | 66.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 34 | 3.23 ms | ccl_bound | 1.01 ms | 1.42 ms | 792.00 us | -230.00 us | 85.00 us | -72.00 us | 208.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 121 | 3.22 ms | aggregate_under_stage_targets | 983.00 us | 1.30 ms | 943.00 us | -224.00 us | 117.00 us | 53.00 us | 57.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 161 | 3.21 ms | roi_bound | 1.00 ms | 1.15 ms | 1.05 ms | -209.00 us | 95.00 us | 197.00 us | -50.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 117 | 3.16 ms | aggregate_under_stage_targets | 1.02 ms | 1.22 ms | 918.00 us | -158.00 us | 84.00 us | 127.00 us | 82.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 0 | 3.15 ms | mask_bound | 1.24 ms | 1.21 ms | 698.00 us | -151.00 us | -142.00 us | 140.00 us | 302.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 28 | 3.14 ms | ccl_bound | 976.00 us | 1.48 ms | 681.00 us | -142.00 us | 124.00 us | -134.00 us | 319.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 169 | 3.12 ms | aggregate_under_stage_targets | 979.00 us | 1.35 ms | 796.00 us | -122.00 us | 121.00 us | 3.00 us | 204.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 199 | 3.11 ms | roi_bound | 987.00 us | 1.07 ms | 1.05 ms | -106.00 us | 113.00 us | 283.00 us | -52.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 124 | 3.10 ms | aggregate_under_stage_targets | 990.00 us | 1.35 ms | 760.00 us | -99.00 us | 110.00 us | 2.00 us | 240.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 16 | 3.08 ms | mask_bound | 1.47 ms | 1.08 ms | 526.00 us | -81.00 us | -370.00 us | 266.00 us | 474.00 us | 3090 | 8 | 8 | 17698 | 0 | 0 | 16747 | 3600 | 12711 | 436 | 15931 | 13683 | 13683 | 0 | 0 | 536 | 510 |
| 160 | 3.08 ms | aggregate_under_stage_targets | 1.02 ms | 1.17 ms | 886.00 us | -75.00 us | 83.00 us | 178.00 us | 114.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 33 | 3.54 ms | mixed | 1.61 ms | 1.46 ms | 474.00 us | -545.00 us | -506.00 us | -114.00 us | 526.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 94 | 3.27 ms | mask_bound | 1.55 ms | 1.20 ms | 516.00 us | -270.00 us | -450.00 us | 147.00 us | 484.00 us | 5112 | 7 | 7 | 17698 | 2 | 2 | 17680 | 5571 | 11674 | 435 | 16868 | 12616 | 12616 | 0 | 0 | 507 | 459 |
| 72 | 3.06 ms | mask_bound | 1.54 ms | 1.11 ms | 416.00 us | -65.00 us | -436.00 us | 238.00 us | 584.00 us | 3794 | 7 | 7 | 13922 | 2 | 1 | 15065 | 4215 | 10437 | 413 | 14234 | 11316 | 11316 | 0 | 0 | 466 | 421 |
| 16 | 3.08 ms | mask_bound | 1.47 ms | 1.08 ms | 526.00 us | -81.00 us | -370.00 us | 266.00 us | 474.00 us | 3090 | 8 | 8 | 17698 | 0 | 0 | 16747 | 3600 | 12711 | 436 | 15931 | 13683 | 13683 | 0 | 0 | 536 | 510 |
| 96 | 2.68 ms | on_target | 1.31 ms | 1.04 ms | 340.00 us | 316.00 us | -207.00 us | 314.00 us | 660.00 us | 3979 | 6 | 6 | 13733 | 2 | 2 | 15176 | 4444 | 10295 | 437 | 14361 | 11246 | 11246 | 0 | 0 | 514 | 465 |
| 0 | 3.15 ms | mask_bound | 1.24 ms | 1.21 ms | 698.00 us | -151.00 us | -142.00 us | 140.00 us | 302.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 74 | 2.94 ms | on_target | 1.23 ms | 1.03 ms | 680.00 us | 57.00 us | -129.00 us | 317.00 us | 320.00 us | 3538 | 10 | 9 | 22669 | 2 | 0 | 14928 | 4004 | 10487 | 437 | 14112 | 11432 | 11432 | 0 | 0 | 508 | 466 |
| 137 | 2.74 ms | on_target | 1.22 ms | 1.11 ms | 410.00 us | 261.00 us | -118.00 us | 240.00 us | 590.00 us | 3830 | 6 | 6 | 18881 | 2 | 2 | 15809 | 4286 | 11057 | 466 | 14996 | 12042 | 12042 | 0 | 0 | 519 | 456 |
| 162 | 2.89 ms | on_target | 1.18 ms | 1.12 ms | 581.00 us | 110.00 us | -83.00 us | 225.00 us | 419.00 us | 4501 | 7 | 7 | 21590 | 1 | 0 | 16676 | 5072 | 11080 | 524 | 15866 | 12244 | 12244 | 0 | 0 | 640 | 571 |
| 158 | 2.97 ms | on_target | 1.15 ms | 1.15 ms | 675.00 us | 29.00 us | -45.00 us | 200.00 us | 325.00 us | 4705 | 11 | 11 | 24990 | 5 | 0 | 17008 | 5305 | 11136 | 567 | 16191 | 12385 | 12385 | 0 | 0 | 682 | 600 |
| 14 | 2.94 ms | on_target | 1.13 ms | 1.07 ms | 743.00 us | 60.00 us | -26.00 us | 280.00 us | 257.00 us | 2919 | 9 | 9 | 26186 | 1 | 0 | 16538 | 3396 | 12706 | 436 | 15723 | 13676 | 13676 | 0 | 0 | 534 | 477 |
| 95 | 2.79 ms | on_target | 1.12 ms | 1.14 ms | 538.00 us | 206.00 us | -19.00 us | 214.00 us | 462.00 us | 4777 | 9 | 9 | 20419 | 3 | 2 | 16662 | 5227 | 11007 | 428 | 15841 | 11924 | 11924 | 0 | 0 | 489 | 450 |
| 102 | 2.44 ms | on_target | 1.12 ms | 1.13 ms | 193.00 us | 560.00 us | -16.00 us | 220.00 us | 807.00 us | 3167 | 3 | 3 | 8758 | 2 | 2 | 14286 | 3561 | 10354 | 371 | 13454 | 11150 | 11150 | 0 | 0 | 425 | 394 |
| 15 | 2.77 ms | on_target | 1.11 ms | 1.08 ms | 571.00 us | 234.00 us | -12.00 us | 268.00 us | 429.00 us | 3161 | 7 | 7 | 22012 | 2 | 0 | 16978 | 3638 | 12930 | 410 | 16158 | 13859 | 13859 | 0 | 0 | 519 | 477 |
| 115 | 2.93 ms | on_target | 1.09 ms | 1.26 ms | 577.00 us | 70.00 us | 5.00 us | 92.00 us | 423.00 us | 5110 | 6 | 6 | 24125 | 2 | 2 | 19216 | 5677 | 13005 | 534 | 18392 | 14145 | 14145 | 0 | 0 | 606 | 567 |
| 52 | 2.81 ms | on_target | 1.09 ms | 1.39 ms | 331.00 us | 194.00 us | 12.00 us | -36.00 us | 669.00 us | 5111 | 6 | 6 | 10659 | 3 | 0 | 19970 | 5638 | 13860 | 472 | 19176 | 14902 | 14902 | 0 | 0 | 570 | 527 |
| 116 | 3.25 ms | aggregate_under_stage_targets | 1.09 ms | 1.26 ms | 899.00 us | -251.00 us | 14.00 us | 85.00 us | 101.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 20 | 3.34 ms | aggregate_under_stage_targets | 1.08 ms | 1.26 ms | 998.00 us | -341.00 us | 20.00 us | 89.00 us | 2.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 196 | 2.49 ms | on_target | 1.07 ms | 1.15 ms | 271.00 us | 510.00 us | 27.00 us | 205.00 us | 729.00 us | 4200 | 4 | 4 | 13609 | 2 | 2 | 17430 | 4748 | 12139 | 543 | 16596 | 13328 | 13328 | 0 | 0 | 646 | 548 |
| 17 | 2.94 ms | on_target | 1.07 ms | 1.11 ms | 754.00 us | 62.00 us | 31.00 us | 236.00 us | 246.00 us | 3378 | 8 | 8 | 24167 | 2 | 0 | 17587 | 3849 | 13308 | 430 | 16765 | 14253 | 14253 | 0 | 0 | 515 | 471 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.80 ms | mixed | 983.00 us | 1.77 ms | 1.05 ms | -802.00 us | 117.00 us | -417.00 us | -51.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.86 ms | on_target | 984.00 us | 1.51 ms | 359.00 us | 141.00 us | 116.00 us | -165.00 us | 641.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.14 ms | ccl_bound | 976.00 us | 1.48 ms | 681.00 us | -142.00 us | 124.00 us | -134.00 us | 319.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.02 ms | ccl_bound | 987.00 us | 1.48 ms | 549.00 us | -17.00 us | 113.00 us | -130.00 us | 451.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 33 | 3.54 ms | mixed | 1.61 ms | 1.46 ms | 474.00 us | -545.00 us | -506.00 us | -114.00 us | 526.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 29 | 2.84 ms | on_target | 978.00 us | 1.44 ms | 416.00 us | 164.00 us | 122.00 us | -91.00 us | 584.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.95 ms | on_target | 1.01 ms | 1.44 ms | 501.00 us | 46.00 us | 86.00 us | -89.00 us | 499.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 27 | 3.31 ms | ccl_bound | 977.00 us | 1.43 ms | 912.00 us | -315.00 us | 123.00 us | -76.00 us | 88.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 34 | 3.23 ms | ccl_bound | 1.01 ms | 1.42 ms | 792.00 us | -230.00 us | 85.00 us | -72.00 us | 208.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 30 | 3.01 ms | ccl_bound | 980.00 us | 1.41 ms | 617.00 us | -11.00 us | 120.00 us | -63.00 us | 383.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 36 | 3.07 ms | ccl_bound | 1.00 ms | 1.41 ms | 661.00 us | -71.00 us | 98.00 us | -57.00 us | 339.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 32 | 2.69 ms | on_target | 1.01 ms | 1.40 ms | 283.00 us | 306.00 us | 93.00 us | -54.00 us | 717.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 35 | 3.00 ms | on_target | 1.05 ms | 1.40 ms | 546.00 us | 2.00 us | 51.00 us | -51.00 us | 454.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 40 | 2.88 ms | on_target | 984.00 us | 1.40 ms | 500.00 us | 115.00 us | 116.00 us | -50.00 us | 500.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 52 | 2.81 ms | on_target | 1.09 ms | 1.39 ms | 331.00 us | 194.00 us | 12.00 us | -36.00 us | 669.00 us | 5111 | 6 | 6 | 10659 | 3 | 0 | 19970 | 5638 | 13860 | 472 | 19176 | 14902 | 14902 | 0 | 0 | 570 | 527 |
| 50 | 2.80 ms | on_target | 989.00 us | 1.35 ms | 457.00 us | 198.00 us | 111.00 us | -5.00 us | 543.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 53 | 2.98 ms | on_target | 1.02 ms | 1.35 ms | 599.00 us | 25.00 us | 77.00 us | -1.00 us | 401.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 124 | 3.10 ms | aggregate_under_stage_targets | 990.00 us | 1.35 ms | 760.00 us | -99.00 us | 110.00 us | 2.00 us | 240.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.12 ms | aggregate_under_stage_targets | 979.00 us | 1.35 ms | 796.00 us | -122.00 us | 121.00 us | 3.00 us | 204.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.81 ms | on_target | 981.00 us | 1.34 ms | 485.00 us | 195.00 us | 119.00 us | 11.00 us | 515.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.51 ms | roi_bound | 1.00 ms | 1.10 ms | 1.41 ms | -509.00 us | 100.00 us | 253.00 us | -411.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 176 | 3.52 ms | roi_bound | 1.01 ms | 1.10 ms | 1.41 ms | -524.00 us | 87.00 us | 246.00 us | -406.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 199 | 3.11 ms | roi_bound | 987.00 us | 1.07 ms | 1.05 ms | -106.00 us | 113.00 us | 283.00 us | -52.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.80 ms | mixed | 983.00 us | 1.77 ms | 1.05 ms | -802.00 us | 117.00 us | -417.00 us | -51.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 161 | 3.21 ms | roi_bound | 1.00 ms | 1.15 ms | 1.05 ms | -209.00 us | 95.00 us | 197.00 us | -50.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 3.34 ms | aggregate_under_stage_targets | 1.08 ms | 1.26 ms | 998.00 us | -341.00 us | 20.00 us | 89.00 us | 2.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 3.04 ms | aggregate_under_stage_targets | 983.00 us | 1.07 ms | 985.00 us | -41.00 us | 117.00 us | 278.00 us | 15.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 121 | 3.22 ms | aggregate_under_stage_targets | 983.00 us | 1.30 ms | 943.00 us | -224.00 us | 117.00 us | 53.00 us | 57.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 49 | 3.23 ms | aggregate_under_stage_targets | 993.00 us | 1.30 ms | 934.00 us | -231.00 us | 107.00 us | 46.00 us | 66.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 117 | 3.16 ms | aggregate_under_stage_targets | 1.02 ms | 1.22 ms | 918.00 us | -158.00 us | 84.00 us | 127.00 us | 82.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 27 | 3.31 ms | ccl_bound | 977.00 us | 1.43 ms | 912.00 us | -315.00 us | 123.00 us | -76.00 us | 88.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 116 | 3.25 ms | aggregate_under_stage_targets | 1.09 ms | 1.26 ms | 899.00 us | -251.00 us | 14.00 us | 85.00 us | 101.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 160 | 3.08 ms | aggregate_under_stage_targets | 1.02 ms | 1.17 ms | 886.00 us | -75.00 us | 83.00 us | 178.00 us | 114.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 70 | 2.97 ms | on_target | 981.00 us | 1.14 ms | 856.00 us | 27.00 us | 119.00 us | 215.00 us | 144.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 150 | 2.84 ms | on_target | 979.00 us | 1.01 ms | 846.00 us | 161.00 us | 121.00 us | 338.00 us | 154.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 163 | 2.96 ms | on_target | 985.00 us | 1.14 ms | 832.00 us | 43.00 us | 115.00 us | 211.00 us | 168.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 153 | 3.02 ms | aggregate_under_stage_targets | 971.00 us | 1.23 ms | 816.00 us | -22.00 us | 129.00 us | 116.00 us | 184.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 157 | 2.96 ms | on_target | 1.03 ms | 1.13 ms | 802.00 us | 38.00 us | 69.00 us | 222.00 us | 198.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 77 | 2.77 ms | on_target | 979.00 us | 988.00 us | 800.00 us | 233.00 us | 121.00 us | 362.00 us | 200.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 164 | 2.98 ms | on_target | 1.05 ms | 1.12 ms | 800.00 us | 25.00 us | 50.00 us | 226.00 us | 200.00 us | 4197 | 11 | 11 | 28866 | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.22 ms | aggregate_under_stage_targets | 983.00 us | 1.30 ms | 943.00 us | -224.00 us | 117.00 us | 53.00 us | 57.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.51 ms | roi_bound | 1.00 ms | 1.10 ms | 1.41 ms | -509.00 us | 100.00 us | 253.00 us | -411.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.16 ms | aggregate_under_stage_targets | 1.02 ms | 1.22 ms | 918.00 us | -158.00 us | 84.00 us | 127.00 us | 82.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.10 ms | aggregate_under_stage_targets | 990.00 us | 1.35 ms | 760.00 us | -99.00 us | 110.00 us | 2.00 us | 240.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.82 ms | on_target | 979.00 us | 1.09 ms | 751.00 us | 182.00 us | 121.00 us | 262.00 us | 249.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.81 ms | on_target | 981.00 us | 1.15 ms | 677.00 us | 188.00 us | 119.00 us | 197.00 us | 323.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.25 ms | aggregate_under_stage_targets | 1.09 ms | 1.26 ms | 899.00 us | -251.00 us | 14.00 us | 85.00 us | 101.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.21 ms | roi_bound | 1.00 ms | 1.15 ms | 1.05 ms | -209.00 us | 95.00 us | 197.00 us | -50.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.67 ms | on_target | 983.00 us | 1.05 ms | 638.00 us | 330.00 us | 117.00 us | 301.00 us | 362.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.11 ms | roi_bound | 987.00 us | 1.07 ms | 1.05 ms | -106.00 us | 113.00 us | 283.00 us | -52.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.08 ms | aggregate_under_stage_targets | 1.02 ms | 1.17 ms | 886.00 us | -75.00 us | 83.00 us | 178.00 us | 114.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.04 ms | aggregate_under_stage_targets | 983.00 us | 1.07 ms | 985.00 us | -41.00 us | 117.00 us | 278.00 us | 15.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 2.96 ms | on_target | 1.03 ms | 1.13 ms | 802.00 us | 38.00 us | 69.00 us | 222.00 us | 198.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.34 ms | aggregate_under_stage_targets | 1.08 ms | 1.26 ms | 998.00 us | -341.00 us | 20.00 us | 89.00 us | 2.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.23 ms | aggregate_under_stage_targets | 993.00 us | 1.30 ms | 934.00 us | -231.00 us | 107.00 us | 46.00 us | 66.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.80 ms | mixed | 983.00 us | 1.77 ms | 1.05 ms | -802.00 us | 117.00 us | -417.00 us | -51.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.78 ms | on_target | 981.00 us | 1.05 ms | 744.00 us | 224.00 us | 119.00 us | 301.00 us | 256.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.84 ms | on_target | 979.00 us | 1.01 ms | 846.00 us | 161.00 us | 121.00 us | 338.00 us | 154.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 3.52 ms | roi_bound | 1.01 ms | 1.10 ms | 1.41 ms | -524.00 us | 87.00 us | 246.00 us | -406.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.12 ms | aggregate_under_stage_targets | 979.00 us | 1.35 ms | 796.00 us | -122.00 us | 121.00 us | 3.00 us | 204.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.80 ms | mixed | 983.00 us | 1.77 ms | 1.05 ms | -802.00 us | 117.00 us | -417.00 us | -51.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.86 ms | on_target | 984.00 us | 1.51 ms | 359.00 us | 141.00 us | 116.00 us | -165.00 us | 641.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.14 ms | ccl_bound | 976.00 us | 1.48 ms | 681.00 us | -142.00 us | 124.00 us | -134.00 us | 319.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.84 ms | on_target | 978.00 us | 1.44 ms | 416.00 us | 164.00 us | 122.00 us | -91.00 us | 584.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.02 ms | ccl_bound | 987.00 us | 1.48 ms | 549.00 us | -17.00 us | 113.00 us | -130.00 us | 451.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.95 ms | on_target | 1.01 ms | 1.44 ms | 501.00 us | 46.00 us | 86.00 us | -89.00 us | 499.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.12 ms | aggregate_under_stage_targets | 979.00 us | 1.35 ms | 796.00 us | -122.00 us | 121.00 us | 3.00 us | 204.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.01 ms | ccl_bound | 980.00 us | 1.41 ms | 617.00 us | -11.00 us | 120.00 us | -63.00 us | 383.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.88 ms | on_target | 984.00 us | 1.40 ms | 500.00 us | 115.00 us | 116.00 us | -50.00 us | 500.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.10 ms | aggregate_under_stage_targets | 990.00 us | 1.35 ms | 760.00 us | -99.00 us | 110.00 us | 2.00 us | 240.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.00 ms | on_target | 979.00 us | 1.31 ms | 704.00 us | 5.00 us | 121.00 us | 38.00 us | 296.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.69 ms | on_target | 1.01 ms | 1.40 ms | 283.00 us | 306.00 us | 93.00 us | -54.00 us | 717.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.81 ms | on_target | 981.00 us | 1.34 ms | 485.00 us | 195.00 us | 119.00 us | 11.00 us | 515.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.80 ms | on_target | 978.00 us | 1.30 ms | 522.00 us | 203.00 us | 122.00 us | 54.00 us | 478.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.31 ms | ccl_bound | 977.00 us | 1.43 ms | 912.00 us | -315.00 us | 123.00 us | -76.00 us | 88.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.07 ms | ccl_bound | 1.00 ms | 1.41 ms | 661.00 us | -71.00 us | 98.00 us | -57.00 us | 339.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 2.97 ms | on_target | 996.00 us | 1.27 ms | 702.00 us | 27.00 us | 104.00 us | 77.00 us | 298.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.84 ms | on_target | 987.00 us | 1.33 ms | 515.00 us | 162.00 us | 113.00 us | 16.00 us | 485.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.00 ms | on_target | 1.05 ms | 1.40 ms | 546.00 us | 2.00 us | 51.00 us | -51.00 us | 454.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 3.54 ms | mixed | 1.61 ms | 1.46 ms | 474.00 us | -545.00 us | -506.00 us | -114.00 us | 526.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.80 ms | mixed | 983.00 us | 1.77 ms | 1.05 ms | -802.00 us | 117.00 us | -417.00 us | -51.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.86 ms | on_target | 984.00 us | 1.51 ms | 359.00 us | 141.00 us | 116.00 us | -165.00 us | 641.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.14 ms | ccl_bound | 976.00 us | 1.48 ms | 681.00 us | -142.00 us | 124.00 us | -134.00 us | 319.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.02 ms | ccl_bound | 987.00 us | 1.48 ms | 549.00 us | -17.00 us | 113.00 us | -130.00 us | 451.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.84 ms | on_target | 978.00 us | 1.44 ms | 416.00 us | 164.00 us | 122.00 us | -91.00 us | 584.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.95 ms | on_target | 1.01 ms | 1.44 ms | 501.00 us | 46.00 us | 86.00 us | -89.00 us | 499.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.01 ms | ccl_bound | 980.00 us | 1.41 ms | 617.00 us | -11.00 us | 120.00 us | -63.00 us | 383.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.31 ms | ccl_bound | 977.00 us | 1.43 ms | 912.00 us | -315.00 us | 123.00 us | -76.00 us | 88.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.00 ms | on_target | 1.05 ms | 1.40 ms | 546.00 us | 2.00 us | 51.00 us | -51.00 us | 454.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.69 ms | on_target | 1.01 ms | 1.40 ms | 283.00 us | 306.00 us | 93.00 us | -54.00 us | 717.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.07 ms | ccl_bound | 1.00 ms | 1.41 ms | 661.00 us | -71.00 us | 98.00 us | -57.00 us | 339.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.23 ms | ccl_bound | 1.01 ms | 1.42 ms | 792.00 us | -230.00 us | 85.00 us | -72.00 us | 208.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 3.54 ms | mixed | 1.61 ms | 1.46 ms | 474.00 us | -545.00 us | -506.00 us | -114.00 us | 526.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.88 ms | on_target | 984.00 us | 1.40 ms | 500.00 us | 115.00 us | 116.00 us | -50.00 us | 500.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.10 ms | aggregate_under_stage_targets | 990.00 us | 1.35 ms | 760.00 us | -99.00 us | 110.00 us | 2.00 us | 240.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.12 ms | aggregate_under_stage_targets | 979.00 us | 1.35 ms | 796.00 us | -122.00 us | 121.00 us | 3.00 us | 204.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.81 ms | on_target | 981.00 us | 1.34 ms | 485.00 us | 195.00 us | 119.00 us | 11.00 us | 515.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.80 ms | on_target | 989.00 us | 1.35 ms | 457.00 us | 198.00 us | 111.00 us | -5.00 us | 543.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.84 ms | on_target | 987.00 us | 1.33 ms | 515.00 us | 162.00 us | 113.00 us | 16.00 us | 485.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.81 ms | on_target | 977.00 us | 1.31 ms | 518.00 us | 193.00 us | 123.00 us | 38.00 us | 482.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

