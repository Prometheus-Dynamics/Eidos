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
| estimated_total | 2.72 ms | 2.67 ms | 3.20 ms | 6.77 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.01 ms | 978.02 us | 1.05 ms | 4.93 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.15 ms | 1.15 ms | 1.40 ms | 1.71 ms |
| run_length_ccl_scan | 1.12 ms | 1.12 ms | 1.36 ms | 1.66 ms |
| run_length_ccl_finalize | 27.14 us | 26.50 us | 36.91 us | 48.48 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 27.14 us | 26.50 us | 36.91 us | 48.48 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 554.53 us | 544.17 us | 927.30 us | 1.56 ms |
| roi_decode | 10.36 us | 9.37 us | 20.13 us | 34.35 us |
| roi_prefilter_candidate_decode_total | 565.30 us | 554.98 us | 936.70 us | 1.57 ms |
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
| > 2.50 ms | 152 |
| > 3.00 ms | 30 |
| > 3.50 ms | 3 |
| > 4.00 ms | 1 |
| real max | 6.77 ms |
| diagnostic max without single slowest frame | 3.79 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 4 |
| ccl_bound | 10 |
| roi_bound | 3 |
| mixed | 2 |
| aggregate_under_stage_targets | 11 |
| total | 30 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 4 |
| ccl | 10 |
| roi | 3 |
| mask+ccl | 0 |
| mask+roi | 1 |
| ccl+roi | 1 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 11 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 21 | 6.77 ms | 4.93 ms | 1.16 ms | 676.00 us | 18320 | 24.45% | 72.78% | 2.75% | 9 | 20225 | 9 | 20225 | 3834 | 3923 |
| ccl | 38 | 3.77 ms | 972.00 us | 1.71 ms | 1.09 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| roi | 3 | 3.79 ms | 1.12 ms | 1.11 ms | 1.56 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 21 | 6.77 ms | 1.16 ms | 676.00 us | 18320 | 4481 | 13335 | 504 | 24.45% | 72.78% | 2.75% | 9 | 20225 | 9 | 20225 | 3834 | 1 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.77 ms | 1.71 ms | 1.09 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.79 ms | 1.11 ms | 1.56 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.79 ms | 1.12 ms | 1.11 ms | 1.56 ms | 13 | 51782 | 13 | 51782 | 16368 | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 199 | 3.08 ms | 979.00 us | 1.03 ms | 1.07 ms | 12 | 38466 | 12 | 38466 | 7176 | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.56 ms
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
- roi_time: 1.56 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 424.00 us | 16368 | 2 | 130 | 0 | 27.16% | 31.60% |
| 2 | 386.00 us | 13254 | 1 | 93 | 0 | 24.72% | 25.59% |
| 3 | 114.00 us | 3690 | 0 | 82 | 0 | 7.30% | 7.12% |
| 4 | 90.00 us | 2835 | 2 | 79 | 0 | 5.76% | 5.47% |
| 5 | 89.00 us | 2700 | 0 | 50 | 0 | 5.70% | 5.21% |
| 6 | 65.00 us | 2100 | 2 | 33 | 0 | 4.16% | 4.05% |
| 7 | 63.00 us | 2080 | 0 | 40 | 0 | 4.03% | 4.01% |
| 8 | 61.00 us | 2124 | 2 | 34 | 0 | 3.90% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Empty Rows | Non-Empty Rows | Non-Empty % | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 1474 | 58560 | 97.54% | 3045870 | 367 | 87.71 ms | 64.00 us | 28 | 0.27 |
| medium | 4097-16384 | 134 | 166 | 9976 | 98.36% | 759899 | 72 | 15.97 ms | 119.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 18 | 849 | 97.92% | 214713 | 3 | 3.28 ms | 410.00 us | 15 | 0.37 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 49 | 3.24 ms | 238.00 us | 970.00 us | 1.29 ms | 972.00 us | 130.00 us | 55.00 us | 28.00 us | 20388 | 11 | 30573 |
| 121 | 3.23 ms | 234.00 us | 971.00 us | 1.30 ms | 959.00 us | 129.00 us | 48.00 us | 41.00 us | 19949 | 8 | 57681 |
| 117 | 3.10 ms | 105.00 us | 969.00 us | 1.21 ms | 927.00 us | 131.00 us | 142.00 us | 73.00 us | 18552 | 8 | 45267 |
| 160 | 3.05 ms | 53.00 us | 970.00 us | 1.17 ms | 913.00 us | 130.00 us | 181.00 us | 87.00 us | 17533 | 8 | 35434 |
| 45 | 3.04 ms | 41.00 us | 1.01 ms | 1.26 ms | 769.00 us | 88.00 us | 92.00 us | 231.00 us | 19890 | 11 | 24303 |
| 164 | 3.04 ms | 39.00 us | 1.05 ms | 1.17 ms | 817.00 us | 47.00 us | 182.00 us | 183.00 us | 16042 | 11 | 28866 |
| 155 | 3.03 ms | 33.00 us | 1.05 ms | 1.23 ms | 747.00 us | 49.00 us | 116.00 us | 253.00 us | 18632 | 10 | 27279 |
| 116 | 3.03 ms | 27.00 us | 970.00 us | 1.23 ms | 827.00 us | 130.00 us | 120.00 us | 173.00 us | 18987 | 6 | 40701 |
| 153 | 3.03 ms | 27.00 us | 971.00 us | 1.22 ms | 837.00 us | 129.00 us | 132.00 us | 163.00 us | 18634 | 11 | 28666 |
| 168 | 3.02 ms | 22.00 us | 977.00 us | 1.32 ms | 722.00 us | 123.00 us | 29.00 us | 278.00 us | 20310 | 10 | 25278 |
| 13 | 3.01 ms | 11.00 us | 967.00 us | 1.05 ms | 995.00 us | 133.00 us | 302.00 us | 5.00 us | 16921 | 9 | 35425 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 4 | 285.73 | 3766 |
| mask_excess_over_stage_target_us | 0 | 168.97 | 3829 |
| ccl_excess_over_stage_target_us | 0 | 34.27 | 355 |
| roi_excess_over_stage_target_us | 0 | 28.07 | 561 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 8 |
| ccl | 13 |
| roi | 9 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 21 | 6.77 ms | mask_bound | 4.93 ms | 1.16 ms | 676.00 us | -3.77 ms | -3.83 ms | 190.00 us | 324.00 us | 3923 | 9 | 9 | 20225 | 1 | 0 | 18320 | 4481 | 13335 | 504 | 17511 | 14438 | 14438 | 0 | 0 | 599 | 558 |
| 3 | 3.79 ms | mixed | 1.12 ms | 1.11 ms | 1.56 ms | -791.00 us | -23.00 us | 244.00 us | -561.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 38 | 3.77 ms | mixed | 972.00 us | 1.71 ms | 1.09 ms | -770.00 us | 128.00 us | -355.00 us | -93.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 6 | 3.44 ms | mask_bound | 1.80 ms | 1.21 ms | 428.00 us | -441.00 us | -704.00 us | 142.00 us | 572.00 us | 2692 | 5 | 5 | 16160 | 1 | 0 | 16975 | 3163 | 13370 | 442 | 16154 | 14339 | 14339 | 0 | 0 | 527 | 471 |
| 27 | 3.32 ms | ccl_bound | 989.00 us | 1.40 ms | 927.00 us | -319.00 us | 111.00 us | -52.00 us | 73.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 145 | 3.25 ms | mask_bound | 1.46 ms | 1.12 ms | 678.00 us | -252.00 us | -356.00 us | 232.00 us | 322.00 us | 4071 | 10 | 10 | 27124 | 4 | 2 | 15901 | 4608 | 10769 | 524 | 15090 | 11911 | 11911 | 0 | 0 | 618 | 537 |
| 20 | 3.24 ms | roi_bound | 984.00 us | 1.22 ms | 1.04 ms | -244.00 us | 116.00 us | 129.00 us | -37.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.24 ms | aggregate_under_stage_targets | 970.00 us | 1.29 ms | 972.00 us | -238.00 us | 130.00 us | 55.00 us | 28.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 121 | 3.23 ms | aggregate_under_stage_targets | 971.00 us | 1.30 ms | 959.00 us | -234.00 us | 129.00 us | 48.00 us | 41.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 161 | 3.20 ms | roi_bound | 970.00 us | 1.15 ms | 1.08 ms | -201.00 us | 130.00 us | 203.00 us | -83.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 0 | 3.18 ms | mask_bound | 1.26 ms | 1.20 ms | 723.00 us | -180.00 us | -157.00 us | 150.00 us | 277.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 124 | 3.16 ms | ccl_bound | 988.00 us | 1.35 ms | 822.00 us | -162.00 us | 112.00 us | -1.00 us | 178.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.16 ms | ccl_bound | 977.00 us | 1.36 ms | 821.00 us | -156.00 us | 123.00 us | -7.00 us | 179.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 28 | 3.15 ms | ccl_bound | 984.00 us | 1.48 ms | 685.00 us | -146.00 us | 116.00 us | -126.00 us | 315.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 117 | 3.10 ms | aggregate_under_stage_targets | 969.00 us | 1.21 ms | 927.00 us | -105.00 us | 131.00 us | 142.00 us | 73.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 199 | 3.08 ms | roi_bound | 979.00 us | 1.03 ms | 1.07 ms | -81.00 us | 121.00 us | 317.00 us | -68.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 40 | 3.07 ms | ccl_bound | 1.06 ms | 1.49 ms | 522.00 us | -70.00 us | 38.00 us | -136.00 us | 478.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 34 | 3.06 ms | ccl_bound | 974.00 us | 1.36 ms | 715.00 us | -55.00 us | 126.00 us | -15.00 us | 285.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 160 | 3.05 ms | aggregate_under_stage_targets | 970.00 us | 1.17 ms | 913.00 us | -53.00 us | 130.00 us | 181.00 us | 87.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 45 | 3.04 ms | aggregate_under_stage_targets | 1.01 ms | 1.26 ms | 769.00 us | -41.00 us | 88.00 us | 92.00 us | 231.00 us | 4728 | 11 | 11 | 24303 | 3 | 1 | 19890 | 5250 | 14131 | 509 | 19074 | 15215 | 15215 | 0 | 0 | 575 | 522 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 21 | 6.77 ms | mask_bound | 4.93 ms | 1.16 ms | 676.00 us | -3.77 ms | -3.83 ms | 190.00 us | 324.00 us | 3923 | 9 | 9 | 20225 | 1 | 0 | 18320 | 4481 | 13335 | 504 | 17511 | 14438 | 14438 | 0 | 0 | 599 | 558 |
| 6 | 3.44 ms | mask_bound | 1.80 ms | 1.21 ms | 428.00 us | -441.00 us | -704.00 us | 142.00 us | 572.00 us | 2692 | 5 | 5 | 16160 | 1 | 0 | 16975 | 3163 | 13370 | 442 | 16154 | 14339 | 14339 | 0 | 0 | 527 | 471 |
| 145 | 3.25 ms | mask_bound | 1.46 ms | 1.12 ms | 678.00 us | -252.00 us | -356.00 us | 232.00 us | 322.00 us | 4071 | 10 | 10 | 27124 | 4 | 2 | 15901 | 4608 | 10769 | 524 | 15090 | 11911 | 11911 | 0 | 0 | 618 | 537 |
| 0 | 3.18 ms | mask_bound | 1.26 ms | 1.20 ms | 723.00 us | -180.00 us | -157.00 us | 150.00 us | 277.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 60 | 2.97 ms | on_target | 1.19 ms | 1.29 ms | 487.00 us | 32.00 us | -86.00 us | 57.00 us | 513.00 us | 4761 | 6 | 6 | 15492 | 2 | 0 | 18562 | 5319 | 12719 | 524 | 17750 | 13844 | 13844 | 0 | 0 | 601 | 558 |
| 3 | 3.79 ms | mixed | 1.12 ms | 1.11 ms | 1.56 ms | -791.00 us | -23.00 us | 244.00 us | -561.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 2 | 2.65 ms | on_target | 1.11 ms | 1.12 ms | 421.00 us | 346.00 us | -9.00 us | 227.00 us | 579.00 us | 2968 | 6 | 6 | 12247 | 2 | 0 | 18127 | 3452 | 14218 | 457 | 17313 | 15216 | 15216 | 0 | 0 | 541 | 484 |
| 143 | 2.50 ms | on_target | 1.07 ms | 1.10 ms | 327.00 us | 505.00 us | 30.00 us | 253.00 us | 673.00 us | 4167 | 5 | 5 | 15146 | 3 | 2 | 15924 | 4648 | 10788 | 488 | 15121 | 11837 | 11837 | 0 | 0 | 561 | 481 |
| 40 | 3.07 ms | ccl_bound | 1.06 ms | 1.49 ms | 522.00 us | -70.00 us | 38.00 us | -136.00 us | 478.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 164 | 3.04 ms | aggregate_under_stage_targets | 1.05 ms | 1.17 ms | 817.00 us | -39.00 us | 47.00 us | 182.00 us | 183.00 us | 4197 | 11 | 11 | 28866 | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |
| 58 | 2.63 ms | on_target | 1.05 ms | 1.19 ms | 390.00 us | 372.00 us | 49.00 us | 164.00 us | 610.00 us | 4394 | 6 | 6 | 11564 | 2 | 1 | 17710 | 4902 | 12327 | 481 | 16913 | 13370 | 13370 | 0 | 0 | 562 | 508 |
| 155 | 3.03 ms | aggregate_under_stage_targets | 1.05 ms | 1.23 ms | 747.00 us | -33.00 us | 49.00 us | 116.00 us | 253.00 us | 5415 | 10 | 10 | 27279 | 4 | 1 | 18632 | 5995 | 12067 | 570 | 17792 | 13294 | 13294 | 0 | 0 | 657 | 580 |
| 80 | 2.42 ms | on_target | 1.04 ms | 1.11 ms | 267.00 us | 581.00 us | 58.00 us | 242.00 us | 733.00 us | 4750 | 4 | 4 | 10333 | 2 | 1 | 16609 | 5184 | 11019 | 406 | 15796 | 11904 | 11904 | 0 | 0 | 479 | 434 |
| 166 | 2.71 ms | on_target | 1.03 ms | 1.12 ms | 556.00 us | 294.00 us | 68.00 us | 232.00 us | 444.00 us | 4317 | 9 | 8 | 20277 | 4 | 1 | 16937 | 4804 | 11671 | 462 | 16140 | 12686 | 12686 | 0 | 0 | 553 | 487 |
| 102 | 2.19 ms | on_target | 1.03 ms | 960.00 us | 194.00 us | 814.00 us | 69.00 us | 390.00 us | 806.00 us | 3167 | 3 | 3 | 8758 | 2 | 2 | 14286 | 3561 | 10354 | 371 | 13454 | 11150 | 11150 | 0 | 0 | 425 | 394 |
| 163 | 2.97 ms | on_target | 1.02 ms | 1.11 ms | 837.00 us | 31.00 us | 75.00 us | 244.00 us | 163.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 77 | 2.83 ms | on_target | 1.02 ms | 987.00 us | 820.00 us | 170.00 us | 78.00 us | 363.00 us | 180.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 122 | 2.70 ms | on_target | 1.02 ms | 1.31 ms | 362.00 us | 304.00 us | 78.00 us | 39.00 us | 638.00 us | 5562 | 6 | 6 | 15110 | 4 | 1 | 19895 | 6059 | 13343 | 493 | 19077 | 14381 | 14381 | 0 | 0 | 545 | 497 |
| 183 | 2.63 ms | on_target | 1.02 ms | 1.17 ms | 435.00 us | 374.00 us | 79.00 us | 182.00 us | 565.00 us | 4423 | 7 | 7 | 17618 | 3 | 1 | 18055 | 4988 | 12512 | 555 | 17225 | 13716 | 13716 | 0 | 0 | 649 | 565 |
| 1 | 2.74 ms | on_target | 1.02 ms | 1.16 ms | 557.00 us | 261.00 us | 80.00 us | 189.00 us | 443.00 us | 3159 | 8 | 8 | 17073 | 3 | 0 | 18680 | 3730 | 14422 | 528 | 17856 | 15573 | 15573 | 0 | 0 | 623 | 571 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.77 ms | mixed | 972.00 us | 1.71 ms | 1.09 ms | -770.00 us | 128.00 us | -355.00 us | -93.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.92 ms | on_target | 1.02 ms | 1.52 ms | 380.00 us | 81.00 us | 83.00 us | -170.00 us | 620.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 40 | 3.07 ms | ccl_bound | 1.06 ms | 1.49 ms | 522.00 us | -70.00 us | 38.00 us | -136.00 us | 478.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 28 | 3.15 ms | ccl_bound | 984.00 us | 1.48 ms | 685.00 us | -146.00 us | 116.00 us | -126.00 us | 315.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 123 | 3.03 ms | ccl_bound | 1.01 ms | 1.47 ms | 550.00 us | -30.00 us | 92.00 us | -121.00 us | 450.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 37 | 3.00 ms | ccl_bound | 980.00 us | 1.46 ms | 559.00 us | -4.00 us | 120.00 us | -114.00 us | 441.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.88 ms | on_target | 967.00 us | 1.44 ms | 470.00 us | 120.00 us | 133.00 us | -92.00 us | 530.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 2.89 ms | on_target | 1.02 ms | 1.44 ms | 433.00 us | 111.00 us | 83.00 us | -88.00 us | 567.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 30 | 3.04 ms | ccl_bound | 973.00 us | 1.43 ms | 638.00 us | -36.00 us | 127.00 us | -75.00 us | 362.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.32 ms | ccl_bound | 989.00 us | 1.40 ms | 927.00 us | -319.00 us | 111.00 us | -52.00 us | 73.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 32 | 2.67 ms | on_target | 972.00 us | 1.40 ms | 294.00 us | 333.00 us | 128.00 us | -50.00 us | 706.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 35 | 2.93 ms | on_target | 992.00 us | 1.39 ms | 555.00 us | 66.00 us | 108.00 us | -36.00 us | 445.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 36 | 3.04 ms | ccl_bound | 988.00 us | 1.38 ms | 673.00 us | -38.00 us | 112.00 us | -26.00 us | 327.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.06 ms | ccl_bound | 974.00 us | 1.36 ms | 715.00 us | -55.00 us | 126.00 us | -15.00 us | 285.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.81 ms | on_target | 974.00 us | 1.36 ms | 476.00 us | 188.00 us | 126.00 us | -12.00 us | 524.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 169 | 3.16 ms | ccl_bound | 977.00 us | 1.36 ms | 821.00 us | -156.00 us | 123.00 us | -7.00 us | 179.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 124 | 3.16 ms | ccl_bound | 988.00 us | 1.35 ms | 822.00 us | -162.00 us | 112.00 us | -1.00 us | 178.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 120 | 2.84 ms | on_target | 973.00 us | 1.33 ms | 527.00 us | 164.00 us | 127.00 us | 15.00 us | 473.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 168 | 3.02 ms | aggregate_under_stage_targets | 977.00 us | 1.32 ms | 722.00 us | -22.00 us | 123.00 us | 29.00 us | 278.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 41 | 2.60 ms | on_target | 987.00 us | 1.32 ms | 295.00 us | 398.00 us | 113.00 us | 32.00 us | 705.00 us | 5428 | 5 | 5 | 8385 | 0 | 0 | 20105 | 5976 | 13624 | 505 | 19281 | 14713 | 14713 | 0 | 0 | 584 | 548 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.79 ms | mixed | 1.12 ms | 1.11 ms | 1.56 ms | -791.00 us | -23.00 us | 244.00 us | -561.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 38 | 3.77 ms | mixed | 972.00 us | 1.71 ms | 1.09 ms | -770.00 us | 128.00 us | -355.00 us | -93.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 161 | 3.20 ms | roi_bound | 970.00 us | 1.15 ms | 1.08 ms | -201.00 us | 130.00 us | 203.00 us | -83.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.08 ms | roi_bound | 979.00 us | 1.03 ms | 1.07 ms | -81.00 us | 121.00 us | 317.00 us | -68.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 20 | 3.24 ms | roi_bound | 984.00 us | 1.22 ms | 1.04 ms | -244.00 us | 116.00 us | 129.00 us | -37.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 3.01 ms | aggregate_under_stage_targets | 967.00 us | 1.05 ms | 995.00 us | -11.00 us | 133.00 us | 302.00 us | 5.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 49 | 3.24 ms | aggregate_under_stage_targets | 970.00 us | 1.29 ms | 972.00 us | -238.00 us | 130.00 us | 55.00 us | 28.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 121 | 3.23 ms | aggregate_under_stage_targets | 971.00 us | 1.30 ms | 959.00 us | -234.00 us | 129.00 us | 48.00 us | 41.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 27 | 3.32 ms | ccl_bound | 989.00 us | 1.40 ms | 927.00 us | -319.00 us | 111.00 us | -52.00 us | 73.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 117 | 3.10 ms | aggregate_under_stage_targets | 969.00 us | 1.21 ms | 927.00 us | -105.00 us | 131.00 us | 142.00 us | 73.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 3.05 ms | aggregate_under_stage_targets | 970.00 us | 1.17 ms | 913.00 us | -53.00 us | 130.00 us | 181.00 us | 87.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 150 | 2.86 ms | on_target | 970.00 us | 1.02 ms | 870.00 us | 137.00 us | 130.00 us | 328.00 us | 130.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 3.03 ms | aggregate_under_stage_targets | 971.00 us | 1.22 ms | 837.00 us | -27.00 us | 129.00 us | 132.00 us | 163.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 163 | 2.97 ms | on_target | 1.02 ms | 1.11 ms | 837.00 us | 31.00 us | 75.00 us | 244.00 us | 163.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 116 | 3.03 ms | aggregate_under_stage_targets | 970.00 us | 1.23 ms | 827.00 us | -27.00 us | 130.00 us | 120.00 us | 173.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 124 | 3.16 ms | ccl_bound | 988.00 us | 1.35 ms | 822.00 us | -162.00 us | 112.00 us | -1.00 us | 178.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.16 ms | ccl_bound | 977.00 us | 1.36 ms | 821.00 us | -156.00 us | 123.00 us | -7.00 us | 179.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 77 | 2.83 ms | on_target | 1.02 ms | 987.00 us | 820.00 us | 170.00 us | 78.00 us | 363.00 us | 180.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 164 | 3.04 ms | aggregate_under_stage_targets | 1.05 ms | 1.17 ms | 817.00 us | -39.00 us | 47.00 us | 182.00 us | 183.00 us | 4197 | 11 | 11 | 28866 | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |
| 157 | 2.93 ms | on_target | 977.00 us | 1.14 ms | 816.00 us | 68.00 us | 123.00 us | 212.00 us | 184.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.23 ms | aggregate_under_stage_targets | 971.00 us | 1.30 ms | 959.00 us | -234.00 us | 129.00 us | 48.00 us | 41.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.79 ms | mixed | 1.12 ms | 1.11 ms | 1.56 ms | -791.00 us | -23.00 us | 244.00 us | -561.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.10 ms | aggregate_under_stage_targets | 969.00 us | 1.21 ms | 927.00 us | -105.00 us | 131.00 us | 142.00 us | 73.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.16 ms | ccl_bound | 988.00 us | 1.35 ms | 822.00 us | -162.00 us | 112.00 us | -1.00 us | 178.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.83 ms | on_target | 970.00 us | 1.07 ms | 785.00 us | 173.00 us | 130.00 us | 279.00 us | 215.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.82 ms | on_target | 981.00 us | 1.15 ms | 695.00 us | 176.00 us | 119.00 us | 203.00 us | 305.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.03 ms | aggregate_under_stage_targets | 970.00 us | 1.23 ms | 827.00 us | -27.00 us | 130.00 us | 120.00 us | 173.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.20 ms | roi_bound | 970.00 us | 1.15 ms | 1.08 ms | -201.00 us | 130.00 us | 203.00 us | -83.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.64 ms | on_target | 970.00 us | 1.02 ms | 652.00 us | 357.00 us | 130.00 us | 331.00 us | 348.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.08 ms | roi_bound | 979.00 us | 1.03 ms | 1.07 ms | -81.00 us | 121.00 us | 317.00 us | -68.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.05 ms | aggregate_under_stage_targets | 970.00 us | 1.17 ms | 913.00 us | -53.00 us | 130.00 us | 181.00 us | 87.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.01 ms | aggregate_under_stage_targets | 967.00 us | 1.05 ms | 995.00 us | -11.00 us | 133.00 us | 302.00 us | 5.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 2.93 ms | on_target | 977.00 us | 1.14 ms | 816.00 us | 68.00 us | 123.00 us | 212.00 us | 184.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.24 ms | roi_bound | 984.00 us | 1.22 ms | 1.04 ms | -244.00 us | 116.00 us | 129.00 us | -37.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.24 ms | aggregate_under_stage_targets | 970.00 us | 1.29 ms | 972.00 us | -238.00 us | 130.00 us | 55.00 us | 28.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.77 ms | mixed | 972.00 us | 1.71 ms | 1.09 ms | -770.00 us | 128.00 us | -355.00 us | -93.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.84 ms | on_target | 1.01 ms | 1.05 ms | 778.00 us | 161.00 us | 94.00 us | 295.00 us | 222.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.86 ms | on_target | 970.00 us | 1.02 ms | 870.00 us | 137.00 us | 130.00 us | 328.00 us | 130.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.63 ms | on_target | 969.00 us | 1.04 ms | 628.00 us | 366.00 us | 131.00 us | 314.00 us | 372.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.16 ms | ccl_bound | 977.00 us | 1.36 ms | 821.00 us | -156.00 us | 123.00 us | -7.00 us | 179.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.77 ms | mixed | 972.00 us | 1.71 ms | 1.09 ms | -770.00 us | 128.00 us | -355.00 us | -93.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.92 ms | on_target | 1.02 ms | 1.52 ms | 380.00 us | 81.00 us | 83.00 us | -170.00 us | 620.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.15 ms | ccl_bound | 984.00 us | 1.48 ms | 685.00 us | -146.00 us | 116.00 us | -126.00 us | 315.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.89 ms | on_target | 1.02 ms | 1.44 ms | 433.00 us | 111.00 us | 83.00 us | -88.00 us | 567.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.00 ms | ccl_bound | 980.00 us | 1.46 ms | 559.00 us | -4.00 us | 120.00 us | -114.00 us | 441.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.88 ms | on_target | 967.00 us | 1.44 ms | 470.00 us | 120.00 us | 133.00 us | -92.00 us | 530.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.16 ms | ccl_bound | 977.00 us | 1.36 ms | 821.00 us | -156.00 us | 123.00 us | -7.00 us | 179.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.04 ms | ccl_bound | 973.00 us | 1.43 ms | 638.00 us | -36.00 us | 127.00 us | -75.00 us | 362.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 3.07 ms | ccl_bound | 1.06 ms | 1.49 ms | 522.00 us | -70.00 us | 38.00 us | -136.00 us | 478.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.16 ms | ccl_bound | 988.00 us | 1.35 ms | 822.00 us | -162.00 us | 112.00 us | -1.00 us | 178.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.02 ms | aggregate_under_stage_targets | 977.00 us | 1.32 ms | 722.00 us | -22.00 us | 123.00 us | 29.00 us | 278.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.67 ms | on_target | 972.00 us | 1.40 ms | 294.00 us | 333.00 us | 128.00 us | -50.00 us | 706.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 3.03 ms | ccl_bound | 1.01 ms | 1.47 ms | 550.00 us | -30.00 us | 92.00 us | -121.00 us | 450.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.82 ms | on_target | 975.00 us | 1.29 ms | 549.00 us | 181.00 us | 125.00 us | 55.00 us | 451.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.32 ms | ccl_bound | 989.00 us | 1.40 ms | 927.00 us | -319.00 us | 111.00 us | -52.00 us | 73.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.04 ms | ccl_bound | 988.00 us | 1.38 ms | 673.00 us | -38.00 us | 112.00 us | -26.00 us | 327.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 2.96 ms | on_target | 971.00 us | 1.27 ms | 714.00 us | 43.00 us | 129.00 us | 79.00 us | 286.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.84 ms | on_target | 973.00 us | 1.33 ms | 527.00 us | 164.00 us | 127.00 us | 15.00 us | 473.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 2.93 ms | on_target | 992.00 us | 1.39 ms | 555.00 us | 66.00 us | 108.00 us | -36.00 us | 445.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.81 ms | on_target | 974.00 us | 1.36 ms | 476.00 us | 188.00 us | 126.00 us | -12.00 us | 524.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.77 ms | mixed | 972.00 us | 1.71 ms | 1.09 ms | -770.00 us | 128.00 us | -355.00 us | -93.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.92 ms | on_target | 1.02 ms | 1.52 ms | 380.00 us | 81.00 us | 83.00 us | -170.00 us | 620.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.15 ms | ccl_bound | 984.00 us | 1.48 ms | 685.00 us | -146.00 us | 116.00 us | -126.00 us | 315.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.00 ms | ccl_bound | 980.00 us | 1.46 ms | 559.00 us | -4.00 us | 120.00 us | -114.00 us | 441.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.89 ms | on_target | 1.02 ms | 1.44 ms | 433.00 us | 111.00 us | 83.00 us | -88.00 us | 567.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.88 ms | on_target | 967.00 us | 1.44 ms | 470.00 us | 120.00 us | 133.00 us | -92.00 us | 530.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.04 ms | ccl_bound | 973.00 us | 1.43 ms | 638.00 us | -36.00 us | 127.00 us | -75.00 us | 362.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.32 ms | ccl_bound | 989.00 us | 1.40 ms | 927.00 us | -319.00 us | 111.00 us | -52.00 us | 73.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 2.93 ms | on_target | 992.00 us | 1.39 ms | 555.00 us | 66.00 us | 108.00 us | -36.00 us | 445.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.67 ms | on_target | 972.00 us | 1.40 ms | 294.00 us | 333.00 us | 128.00 us | -50.00 us | 706.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.04 ms | ccl_bound | 988.00 us | 1.38 ms | 673.00 us | -38.00 us | 112.00 us | -26.00 us | 327.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.06 ms | ccl_bound | 974.00 us | 1.36 ms | 715.00 us | -55.00 us | 126.00 us | -15.00 us | 285.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.81 ms | on_target | 974.00 us | 1.36 ms | 476.00 us | 188.00 us | 126.00 us | -12.00 us | 524.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 3.07 ms | ccl_bound | 1.06 ms | 1.49 ms | 522.00 us | -70.00 us | 38.00 us | -136.00 us | 478.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.16 ms | ccl_bound | 988.00 us | 1.35 ms | 822.00 us | -162.00 us | 112.00 us | -1.00 us | 178.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.16 ms | ccl_bound | 977.00 us | 1.36 ms | 821.00 us | -156.00 us | 123.00 us | -7.00 us | 179.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 3.03 ms | ccl_bound | 1.01 ms | 1.47 ms | 550.00 us | -30.00 us | 92.00 us | -121.00 us | 450.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.73 ms | on_target | 970.00 us | 1.31 ms | 447.00 us | 274.00 us | 130.00 us | 41.00 us | 553.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.84 ms | on_target | 973.00 us | 1.33 ms | 527.00 us | 164.00 us | 127.00 us | 15.00 us | 473.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.80 ms | on_target | 975.00 us | 1.30 ms | 529.00 us | 197.00 us | 125.00 us | 53.00 us | 471.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

