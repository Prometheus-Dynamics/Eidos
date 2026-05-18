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
| estimated_total | 2.71 ms | 2.69 ms | 3.22 ms | 3.79 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 995.79 us | 983.33 us | 1.08 ms | 1.36 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.16 ms | 1.15 ms | 1.42 ms | 1.72 ms |
| run_length_ccl_scan | 1.13 ms | 1.12 ms | 1.38 ms | 1.67 ms |
| run_length_ccl_finalize | 26.30 us | 26.02 us | 34.57 us | 47.15 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 26.30 us | 26.02 us | 34.57 us | 47.15 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 556.43 us | 537.50 us | 942.04 us | 1.45 ms |
| roi_decode | 10.35 us | 9.63 us | 18.61 us | 61.83 us |
| roi_prefilter_candidate_decode_total | 567.09 us | 542.89 us | 952.22 us | 1.46 ms |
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
| > 3.00 ms | 29 |
| > 3.50 ms | 3 |
| > 4.00 ms | 0 |
| real max | 3.79 ms |
| diagnostic max without single slowest frame | 3.65 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 2 |
| ccl_bound | 9 |
| roi_bound | 4 |
| mixed | 2 |
| aggregate_under_stage_targets | 12 |
| total | 29 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 2 |
| ccl | 9 |
| roi | 4 |
| mask+ccl | 0 |
| mask+roi | 1 |
| ccl+roi | 1 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 12 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 38 | 3.79 ms | 994.00 us | 1.72 ms | 1.08 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| ccl | 38 | 3.79 ms | 994.00 us | 1.72 ms | 1.08 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| roi | 3 | 3.53 ms | 986.00 us | 1.10 ms | 1.45 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.79 ms | 1.72 ms | 1.08 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.79 ms | 1.72 ms | 1.08 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.53 ms | 1.10 ms | 1.45 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.53 ms | 986.00 us | 1.10 ms | 1.45 ms | 13 | 51782 | 13 | 51782 | 16368 | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 199 | 3.11 ms | 973.00 us | 1.04 ms | 1.09 ms | 12 | 38466 | 12 | 38466 | 7176 | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.45 ms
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
- roi_time: 1.45 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 387.00 us | 16368 | 3650 | 22.29% | 2 | 130 | 0 | 26.76% | 31.60% |
| 2 | 333.00 us | 13254 | 3532 | 26.64% | 1 | 93 | 0 | 23.02% | 25.59% |
| 3 | 112.00 us | 3690 | 677 | 18.34% | 0 | 82 | 0 | 7.74% | 7.12% |
| 4 | 88.00 us | 2835 | 660 | 23.28% | 2 | 79 | 0 | 6.08% | 5.47% |
| 5 | 84.00 us | 2700 | 631 | 23.37% | 0 | 50 | 0 | 5.80% | 5.21% |
| 6 | 62.00 us | 2080 | 493 | 23.70% | 0 | 40 | 0 | 4.28% | 4.01% |
| 7 | 61.00 us | 2100 | 420 | 20.00% | 2 | 33 | 0 | 4.21% | 4.05% |
| 8 | 58.00 us | 2124 | 503 | 23.68% | 2 | 34 | 0 | 4.01% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 1474 | 58560 | 97.54% | 851757 | 27.96% | 3045870 | 367 | 85.53 ms | 63.00 us | 28 | 0.27 |
| medium | 4097-16384 | 134 | 166 | 9976 | 98.36% | 213897 | 28.14% | 759899 | 72 | 15.55 ms | 116.00 us | 20 | 0.53 |
| large | 16385+ | 8 | 18 | 849 | 97.92% | 56147 | 26.14% | 214713 | 3 | 3.26 ms | 407.00 us | 15 | 0.37 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.29 ms | 294.00 us | 993.00 us | 1.31 ms | 988.00 us | 107.00 us | 38.00 us | 12.00 us | 19949 | 8 | 57681 |
| 49 | 3.26 ms | 258.00 us | 994.00 us | 1.31 ms | 955.00 us | 106.00 us | 42.00 us | 45.00 us | 20388 | 11 | 30573 |
| 160 | 3.18 ms | 177.00 us | 1.01 ms | 1.18 ms | 983.00 us | 91.00 us | 166.00 us | 17.00 us | 17533 | 8 | 35434 |
| 117 | 3.14 ms | 141.00 us | 979.00 us | 1.22 ms | 942.00 us | 121.00 us | 130.00 us | 58.00 us | 18552 | 8 | 45267 |
| 56 | 3.08 ms | 83.00 us | 1.05 ms | 1.28 ms | 755.00 us | 53.00 us | 70.00 us | 245.00 us | 19243 | 10 | 20519 |
| 19 | 3.08 ms | 77.00 us | 996.00 us | 1.32 ms | 763.00 us | 104.00 us | 33.00 us | 237.00 us | 19270 | 9 | 26825 |
| 116 | 3.05 ms | 51.00 us | 973.00 us | 1.24 ms | 836.00 us | 127.00 us | 108.00 us | 164.00 us | 18987 | 6 | 40701 |
| 17 | 3.05 ms | 47.00 us | 1.08 ms | 1.17 ms | 798.00 us | 20.00 us | 183.00 us | 202.00 us | 17587 | 8 | 24167 |
| 153 | 3.04 ms | 44.00 us | 970.00 us | 1.23 ms | 846.00 us | 130.00 us | 122.00 us | 154.00 us | 18634 | 11 | 28666 |
| 168 | 3.03 ms | 34.00 us | 975.00 us | 1.33 ms | 724.00 us | 125.00 us | 16.00 us | 276.00 us | 20310 | 10 | 25278 |
| 45 | 3.01 ms | 14.00 us | 974.00 us | 1.27 ms | 766.00 us | 126.00 us | 76.00 us | 234.00 us | 19890 | 11 | 24303 |
| 55 | 3.00 ms | 1.00 us | 1.09 ms | 1.32 ms | 586.00 us | 7.00 us | 29.00 us | 414.00 us | 19908 | 9 | 18187 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 1 | 191.41 | 794 |
| mask_excess_over_stage_target_us | 0 | 16.48 | 255 |
| ccl_excess_over_stage_target_us | 0 | 38.31 | 368 |
| roi_excess_over_stage_target_us | 0 | 25.59 | 446 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 6 |
| ccl | 16 |
| roi | 7 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.79 ms | mixed | 994.00 us | 1.72 ms | 1.08 ms | -794.00 us | 106.00 us | -368.00 us | -80.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 3.65 ms | mixed | 1.35 ms | 1.27 ms | 1.03 ms | -651.00 us | -255.00 us | 82.00 us | -26.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 3 | 3.53 ms | roi_bound | 986.00 us | 1.10 ms | 1.45 ms | -531.00 us | 114.00 us | 253.00 us | -446.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 27 | 3.34 ms | ccl_bound | 977.00 us | 1.44 ms | 927.00 us | -342.00 us | 123.00 us | -87.00 us | 73.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 121 | 3.29 ms | aggregate_under_stage_targets | 993.00 us | 1.31 ms | 988.00 us | -294.00 us | 107.00 us | 38.00 us | 12.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 18 | 3.28 ms | ccl_bound | 1.03 ms | 1.40 ms | 843.00 us | -277.00 us | 72.00 us | -54.00 us | 157.00 us | 3879 | 9 | 9 | 25843 | 2 | 0 | 18475 | 4370 | 13650 | 455 | 17651 | 14647 | 14647 | 0 | 0 | 542 | 491 |
| 161 | 3.27 ms | roi_bound | 992.00 us | 1.19 ms | 1.08 ms | -268.00 us | 108.00 us | 158.00 us | -83.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 49 | 3.26 ms | aggregate_under_stage_targets | 994.00 us | 1.31 ms | 955.00 us | -258.00 us | 106.00 us | 42.00 us | 45.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 37 | 3.23 ms | ccl_bound | 1.02 ms | 1.60 ms | 609.00 us | -229.00 us | 83.00 us | -252.00 us | 391.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 0 | 3.22 ms | mask_bound | 1.27 ms | 1.24 ms | 713.00 us | -216.00 us | -167.00 us | 115.00 us | 287.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 36 | 3.19 ms | ccl_bound | 1.09 ms | 1.42 ms | 685.00 us | -187.00 us | 14.00 us | -65.00 us | 315.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 160 | 3.18 ms | aggregate_under_stage_targets | 1.01 ms | 1.18 ms | 983.00 us | -177.00 us | 91.00 us | 166.00 us | 17.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 169 | 3.16 ms | ccl_bound | 976.00 us | 1.37 ms | 822.00 us | -164.00 us | 124.00 us | -16.00 us | 178.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 124 | 3.16 ms | ccl_bound | 1.00 ms | 1.36 ms | 797.00 us | -161.00 us | 97.00 us | -9.00 us | 203.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 28 | 3.15 ms | ccl_bound | 969.00 us | 1.50 ms | 681.00 us | -154.00 us | 131.00 us | -153.00 us | 319.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 117 | 3.14 ms | aggregate_under_stage_targets | 979.00 us | 1.22 ms | 942.00 us | -141.00 us | 121.00 us | 130.00 us | 58.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 34 | 3.13 ms | ccl_bound | 969.00 us | 1.38 ms | 780.00 us | -135.00 us | 131.00 us | -34.00 us | 220.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 199 | 3.11 ms | roi_bound | 973.00 us | 1.04 ms | 1.09 ms | -107.00 us | 127.00 us | 310.00 us | -92.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 56 | 3.08 ms | aggregate_under_stage_targets | 1.05 ms | 1.28 ms | 755.00 us | -83.00 us | 53.00 us | 70.00 us | 245.00 us | 5157 | 10 | 10 | 20519 | 1 | 0 | 19243 | 5694 | 13058 | 491 | 18412 | 14135 | 14135 | 0 | 0 | 586 | 537 |
| 19 | 3.08 ms | aggregate_under_stage_targets | 996.00 us | 1.32 ms | 763.00 us | -77.00 us | 104.00 us | 33.00 us | 237.00 us | 4210 | 9 | 9 | 26825 | 2 | 1 | 19270 | 4697 | 14125 | 448 | 18451 | 15118 | 15118 | 0 | 0 | 545 | 487 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 20 | 3.65 ms | mixed | 1.35 ms | 1.27 ms | 1.03 ms | -651.00 us | -255.00 us | 82.00 us | -26.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 180 | 3.00 ms | on_target | 1.32 ms | 1.25 ms | 432.00 us | 4.00 us | -217.00 us | 104.00 us | 568.00 us | 4521 | 7 | 7 | 16894 | 2 | 2 | 18469 | 5159 | 12707 | 603 | 17646 | 14023 | 14023 | 0 | 0 | 713 | 638 |
| 0 | 3.22 ms | mask_bound | 1.27 ms | 1.24 ms | 713.00 us | -216.00 us | -167.00 us | 115.00 us | 287.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 120 | 3.04 ms | mask_bound | 1.16 ms | 1.34 ms | 536.00 us | -36.00 us | -56.00 us | 7.00 us | 464.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 100 | 2.73 ms | on_target | 1.14 ms | 949.00 us | 637.00 us | 268.00 us | -44.00 us | 401.00 us | 363.00 us | 2943 | 9 | 9 | 21929 | 2 | 2 | 13495 | 3361 | 9750 | 384 | 12675 | 10599 | 10599 | 0 | 0 | 465 | 418 |
| 55 | 3.00 ms | aggregate_under_stage_targets | 1.09 ms | 1.32 ms | 586.00 us | -1.00 us | 7.00 us | 29.00 us | 414.00 us | 5482 | 9 | 9 | 18187 | 2 | 1 | 19908 | 6051 | 13352 | 505 | 19083 | 14469 | 14469 | 0 | 0 | 612 | 569 |
| 98 | 2.41 ms | on_target | 1.09 ms | 957.00 us | 355.00 us | 594.00 us | 7.00 us | 393.00 us | 645.00 us | 3295 | 6 | 6 | 14131 | 2 | 2 | 13814 | 3707 | 9708 | 399 | 12999 | 10563 | 10563 | 0 | 0 | 456 | 412 |
| 76 | 2.57 ms | on_target | 1.09 ms | 1.00 ms | 480.00 us | 427.00 us | 9.00 us | 348.00 us | 520.00 us | 3682 | 8 | 8 | 17426 | 2 | 2 | 14557 | 4146 | 9972 | 439 | 13754 | 10926 | 10926 | 0 | 0 | 515 | 464 |
| 36 | 3.19 ms | ccl_bound | 1.09 ms | 1.42 ms | 685.00 us | -187.00 us | 14.00 us | -65.00 us | 315.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 17 | 3.05 ms | aggregate_under_stage_targets | 1.08 ms | 1.17 ms | 798.00 us | -47.00 us | 20.00 us | 183.00 us | 202.00 us | 3378 | 8 | 8 | 24167 | 2 | 0 | 17587 | 3849 | 13308 | 430 | 16765 | 14253 | 14253 | 0 | 0 | 515 | 471 |
| 118 | 2.70 ms | on_target | 1.08 ms | 1.33 ms | 290.00 us | 303.00 us | 23.00 us | 21.00 us | 710.00 us | 5604 | 4 | 4 | 10818 | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 173 | 2.99 ms | on_target | 1.06 ms | 1.17 ms | 759.00 us | 6.00 us | 35.00 us | 182.00 us | 241.00 us | 4671 | 12 | 12 | 27959 | 5 | 1 | 17435 | 5184 | 11748 | 503 | 16626 | 12855 | 12855 | 0 | 0 | 604 | 513 |
| 56 | 3.08 ms | aggregate_under_stage_targets | 1.05 ms | 1.28 ms | 755.00 us | -83.00 us | 53.00 us | 70.00 us | 245.00 us | 5157 | 10 | 10 | 20519 | 1 | 0 | 19243 | 5694 | 13058 | 491 | 18412 | 14135 | 14135 | 0 | 0 | 586 | 537 |
| 5 | 2.80 ms | on_target | 1.03 ms | 1.10 ms | 661.00 us | 204.00 us | 66.00 us | 250.00 us | 339.00 us | 2901 | 9 | 9 | 23413 | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 57 | 2.74 ms | on_target | 1.03 ms | 1.19 ms | 519.00 us | 264.00 us | 69.00 us | 165.00 us | 481.00 us | 4514 | 7 | 7 | 16769 | 2 | 1 | 17871 | 5013 | 12373 | 485 | 17077 | 13419 | 13419 | 0 | 0 | 561 | 499 |
| 179 | 2.81 ms | on_target | 1.03 ms | 1.15 ms | 637.00 us | 188.00 us | 71.00 us | 205.00 us | 363.00 us | 4054 | 9 | 9 | 23237 | 3 | 2 | 17531 | 4647 | 12306 | 578 | 16691 | 13556 | 13556 | 0 | 0 | 672 | 593 |
| 18 | 3.28 ms | ccl_bound | 1.03 ms | 1.40 ms | 843.00 us | -277.00 us | 72.00 us | -54.00 us | 157.00 us | 3879 | 9 | 9 | 25843 | 2 | 0 | 18475 | 4370 | 13650 | 455 | 17651 | 14647 | 14647 | 0 | 0 | 542 | 491 |
| 140 | 2.68 ms | on_target | 1.02 ms | 1.33 ms | 326.00 us | 318.00 us | 75.00 us | 20.00 us | 674.00 us | 5605 | 4 | 4 | 11681 | 1 | 1 | 18954 | 6177 | 12229 | 548 | 18182 | 13405 | 13405 | 0 | 0 | 628 | 572 |
| 58 | 2.59 ms | on_target | 1.02 ms | 1.18 ms | 389.00 us | 409.00 us | 80.00 us | 170.00 us | 611.00 us | 4394 | 6 | 6 | 11564 | 2 | 1 | 17710 | 4902 | 12327 | 481 | 16913 | 13370 | 13370 | 0 | 0 | 562 | 508 |
| 119 | 2.85 ms | on_target | 1.02 ms | 1.30 ms | 531.00 us | 153.00 us | 82.00 us | 53.00 us | 469.00 us | 5449 | 7 | 7 | 18711 | 2 | 0 | 19623 | 6055 | 12995 | 573 | 18787 | 14233 | 14233 | 0 | 0 | 665 | 606 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.79 ms | mixed | 994.00 us | 1.72 ms | 1.08 ms | -794.00 us | 106.00 us | -368.00 us | -80.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 37 | 3.23 ms | ccl_bound | 1.02 ms | 1.60 ms | 609.00 us | -229.00 us | 83.00 us | -252.00 us | 391.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 39 | 2.91 ms | on_target | 1.00 ms | 1.53 ms | 373.00 us | 91.00 us | 97.00 us | -182.00 us | 627.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.15 ms | ccl_bound | 969.00 us | 1.50 ms | 681.00 us | -154.00 us | 131.00 us | -153.00 us | 319.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.87 ms | on_target | 976.00 us | 1.45 ms | 439.00 us | 135.00 us | 124.00 us | -98.00 us | 561.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.88 ms | on_target | 969.00 us | 1.45 ms | 465.00 us | 118.00 us | 131.00 us | -96.00 us | 535.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 27 | 3.34 ms | ccl_bound | 977.00 us | 1.44 ms | 927.00 us | -342.00 us | 123.00 us | -87.00 us | 73.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 30 | 3.03 ms | ccl_bound | 979.00 us | 1.42 ms | 629.00 us | -33.00 us | 121.00 us | -73.00 us | 371.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 35 | 2.96 ms | on_target | 982.00 us | 1.42 ms | 565.00 us | 36.00 us | 118.00 us | -66.00 us | 435.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 36 | 3.19 ms | ccl_bound | 1.09 ms | 1.42 ms | 685.00 us | -187.00 us | 14.00 us | -65.00 us | 315.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 40 | 2.91 ms | on_target | 984.00 us | 1.41 ms | 516.00 us | 87.00 us | 116.00 us | -62.00 us | 484.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 32 | 2.68 ms | on_target | 985.00 us | 1.41 ms | 288.00 us | 321.00 us | 115.00 us | -55.00 us | 712.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 18 | 3.28 ms | ccl_bound | 1.03 ms | 1.40 ms | 843.00 us | -277.00 us | 72.00 us | -54.00 us | 157.00 us | 3879 | 9 | 9 | 25843 | 2 | 0 | 18475 | 4370 | 13650 | 455 | 17651 | 14647 | 14647 | 0 | 0 | 542 | 491 |
| 33 | 2.84 ms | on_target | 972.00 us | 1.39 ms | 477.00 us | 162.00 us | 128.00 us | -39.00 us | 523.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 34 | 3.13 ms | ccl_bound | 969.00 us | 1.38 ms | 780.00 us | -135.00 us | 131.00 us | -34.00 us | 220.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 169 | 3.16 ms | ccl_bound | 976.00 us | 1.37 ms | 822.00 us | -164.00 us | 124.00 us | -16.00 us | 178.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 124 | 3.16 ms | ccl_bound | 1.00 ms | 1.36 ms | 797.00 us | -161.00 us | 97.00 us | -9.00 us | 203.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 123 | 2.86 ms | on_target | 1.00 ms | 1.35 ms | 505.00 us | 140.00 us | 99.00 us | -2.00 us | 495.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 120 | 3.04 ms | mask_bound | 1.16 ms | 1.34 ms | 536.00 us | -36.00 us | -56.00 us | 7.00 us | 464.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 96 | 2.68 ms | on_target | 979.00 us | 1.34 ms | 362.00 us | 322.00 us | 121.00 us | 14.00 us | 638.00 us | 3979 | 6 | 6 | 13733 | 2 | 2 | 15176 | 4444 | 10295 | 437 | 14361 | 11246 | 11246 | 0 | 0 | 514 | 465 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.53 ms | roi_bound | 986.00 us | 1.10 ms | 1.45 ms | -531.00 us | 114.00 us | 253.00 us | -446.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 199 | 3.11 ms | roi_bound | 973.00 us | 1.04 ms | 1.09 ms | -107.00 us | 127.00 us | 310.00 us | -92.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 161 | 3.27 ms | roi_bound | 992.00 us | 1.19 ms | 1.08 ms | -268.00 us | 108.00 us | 158.00 us | -83.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 38 | 3.79 ms | mixed | 994.00 us | 1.72 ms | 1.08 ms | -794.00 us | 106.00 us | -368.00 us | -80.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 3.65 ms | mixed | 1.35 ms | 1.27 ms | 1.03 ms | -651.00 us | -255.00 us | 82.00 us | -26.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 3.04 ms | roi_bound | 976.00 us | 1.05 ms | 1.01 ms | -45.00 us | 124.00 us | 297.00 us | -15.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 121 | 3.29 ms | aggregate_under_stage_targets | 993.00 us | 1.31 ms | 988.00 us | -294.00 us | 107.00 us | 38.00 us | 12.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 160 | 3.18 ms | aggregate_under_stage_targets | 1.01 ms | 1.18 ms | 983.00 us | -177.00 us | 91.00 us | 166.00 us | 17.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 49 | 3.26 ms | aggregate_under_stage_targets | 994.00 us | 1.31 ms | 955.00 us | -258.00 us | 106.00 us | 42.00 us | 45.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 117 | 3.14 ms | aggregate_under_stage_targets | 979.00 us | 1.22 ms | 942.00 us | -141.00 us | 121.00 us | 130.00 us | 58.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 27 | 3.34 ms | ccl_bound | 977.00 us | 1.44 ms | 927.00 us | -342.00 us | 123.00 us | -87.00 us | 73.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 77 | 2.95 ms | on_target | 1.01 ms | 1.03 ms | 910.00 us | 48.00 us | 87.00 us | 322.00 us | 90.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 163 | 3.00 ms | on_target | 985.00 us | 1.11 ms | 901.00 us | 3.00 us | 115.00 us | 241.00 us | 99.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 150 | 2.87 ms | on_target | 985.00 us | 1.01 ms | 869.00 us | 130.00 us | 115.00 us | 335.00 us | 131.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 153 | 3.04 ms | aggregate_under_stage_targets | 970.00 us | 1.23 ms | 846.00 us | -44.00 us | 130.00 us | 122.00 us | 154.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 18 | 3.28 ms | ccl_bound | 1.03 ms | 1.40 ms | 843.00 us | -277.00 us | 72.00 us | -54.00 us | 157.00 us | 3879 | 9 | 9 | 25843 | 2 | 0 | 18475 | 4370 | 13650 | 455 | 17651 | 14647 | 14647 | 0 | 0 | 542 | 491 |
| 116 | 3.05 ms | aggregate_under_stage_targets | 973.00 us | 1.24 ms | 836.00 us | -51.00 us | 127.00 us | 108.00 us | 164.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 169 | 3.16 ms | ccl_bound | 976.00 us | 1.37 ms | 822.00 us | -164.00 us | 124.00 us | -16.00 us | 178.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 157 | 2.92 ms | on_target | 972.00 us | 1.13 ms | 816.00 us | 77.00 us | 128.00 us | 216.00 us | 184.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 164 | 2.88 ms | on_target | 983.00 us | 1.09 ms | 811.00 us | 119.00 us | 117.00 us | 264.00 us | 189.00 us | 4197 | 11 | 11 | 28866 | 2 | 1 | 16042 | 4732 | 10794 | 516 | 15228 | 11922 | 11922 | 0 | 0 | 612 | 535 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.29 ms | aggregate_under_stage_targets | 993.00 us | 1.31 ms | 988.00 us | -294.00 us | 107.00 us | 38.00 us | 12.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.53 ms | roi_bound | 986.00 us | 1.10 ms | 1.45 ms | -531.00 us | 114.00 us | 253.00 us | -446.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.14 ms | aggregate_under_stage_targets | 979.00 us | 1.22 ms | 942.00 us | -141.00 us | 121.00 us | 130.00 us | 58.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.16 ms | ccl_bound | 1.00 ms | 1.36 ms | 797.00 us | -161.00 us | 97.00 us | -9.00 us | 203.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.87 ms | on_target | 986.00 us | 1.09 ms | 787.00 us | 135.00 us | 114.00 us | 258.00 us | 213.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.86 ms | on_target | 982.00 us | 1.15 ms | 722.00 us | 142.00 us | 118.00 us | 197.00 us | 278.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.05 ms | aggregate_under_stage_targets | 973.00 us | 1.24 ms | 836.00 us | -51.00 us | 127.00 us | 108.00 us | 164.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.27 ms | roi_bound | 992.00 us | 1.19 ms | 1.08 ms | -268.00 us | 108.00 us | 158.00 us | -83.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.68 ms | on_target | 978.00 us | 1.02 ms | 677.00 us | 320.00 us | 122.00 us | 325.00 us | 323.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.11 ms | roi_bound | 973.00 us | 1.04 ms | 1.09 ms | -107.00 us | 127.00 us | 310.00 us | -92.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.18 ms | aggregate_under_stage_targets | 1.01 ms | 1.18 ms | 983.00 us | -177.00 us | 91.00 us | 166.00 us | 17.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.04 ms | roi_bound | 976.00 us | 1.05 ms | 1.01 ms | -45.00 us | 124.00 us | 297.00 us | -15.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 2.92 ms | on_target | 972.00 us | 1.13 ms | 816.00 us | 77.00 us | 128.00 us | 216.00 us | 184.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.65 ms | mixed | 1.35 ms | 1.27 ms | 1.03 ms | -651.00 us | -255.00 us | 82.00 us | -26.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.26 ms | aggregate_under_stage_targets | 994.00 us | 1.31 ms | 955.00 us | -258.00 us | 106.00 us | 42.00 us | 45.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.79 ms | mixed | 994.00 us | 1.72 ms | 1.08 ms | -794.00 us | 106.00 us | -368.00 us | -80.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.81 ms | on_target | 982.00 us | 1.05 ms | 782.00 us | 188.00 us | 118.00 us | 304.00 us | 218.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.87 ms | on_target | 985.00 us | 1.01 ms | 869.00 us | 130.00 us | 115.00 us | 335.00 us | 131.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.66 ms | on_target | 972.00 us | 1.04 ms | 646.00 us | 342.00 us | 128.00 us | 310.00 us | 354.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.16 ms | ccl_bound | 976.00 us | 1.37 ms | 822.00 us | -164.00 us | 124.00 us | -16.00 us | 178.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.79 ms | mixed | 994.00 us | 1.72 ms | 1.08 ms | -794.00 us | 106.00 us | -368.00 us | -80.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.91 ms | on_target | 1.00 ms | 1.53 ms | 373.00 us | 91.00 us | 97.00 us | -182.00 us | 627.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.15 ms | ccl_bound | 969.00 us | 1.50 ms | 681.00 us | -154.00 us | 131.00 us | -153.00 us | 319.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.87 ms | on_target | 976.00 us | 1.45 ms | 439.00 us | 135.00 us | 124.00 us | -98.00 us | 561.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.23 ms | ccl_bound | 1.02 ms | 1.60 ms | 609.00 us | -229.00 us | 83.00 us | -252.00 us | 391.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.88 ms | on_target | 969.00 us | 1.45 ms | 465.00 us | 118.00 us | 131.00 us | -96.00 us | 535.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.16 ms | ccl_bound | 976.00 us | 1.37 ms | 822.00 us | -164.00 us | 124.00 us | -16.00 us | 178.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.03 ms | ccl_bound | 979.00 us | 1.42 ms | 629.00 us | -33.00 us | 121.00 us | -73.00 us | 371.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.91 ms | on_target | 984.00 us | 1.41 ms | 516.00 us | 87.00 us | 116.00 us | -62.00 us | 484.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.16 ms | ccl_bound | 1.00 ms | 1.36 ms | 797.00 us | -161.00 us | 97.00 us | -9.00 us | 203.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.03 ms | aggregate_under_stage_targets | 975.00 us | 1.33 ms | 724.00 us | -34.00 us | 125.00 us | 16.00 us | 276.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.68 ms | on_target | 985.00 us | 1.41 ms | 288.00 us | 321.00 us | 115.00 us | -55.00 us | 712.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.86 ms | on_target | 1.00 ms | 1.35 ms | 505.00 us | 140.00 us | 99.00 us | -2.00 us | 495.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.83 ms | on_target | 977.00 us | 1.30 ms | 546.00 us | 172.00 us | 123.00 us | 47.00 us | 454.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.34 ms | ccl_bound | 977.00 us | 1.44 ms | 927.00 us | -342.00 us | 123.00 us | -87.00 us | 73.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.19 ms | ccl_bound | 1.09 ms | 1.42 ms | 685.00 us | -187.00 us | 14.00 us | -65.00 us | 315.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 2.96 ms | on_target | 971.00 us | 1.28 ms | 714.00 us | 37.00 us | 129.00 us | 72.00 us | 286.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 3.04 ms | mask_bound | 1.16 ms | 1.34 ms | 536.00 us | -36.00 us | -56.00 us | 7.00 us | 464.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 2.96 ms | on_target | 982.00 us | 1.42 ms | 565.00 us | 36.00 us | 118.00 us | -66.00 us | 435.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.84 ms | on_target | 972.00 us | 1.39 ms | 477.00 us | 162.00 us | 128.00 us | -39.00 us | 523.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.79 ms | mixed | 994.00 us | 1.72 ms | 1.08 ms | -794.00 us | 106.00 us | -368.00 us | -80.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.91 ms | on_target | 1.00 ms | 1.53 ms | 373.00 us | 91.00 us | 97.00 us | -182.00 us | 627.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.15 ms | ccl_bound | 969.00 us | 1.50 ms | 681.00 us | -154.00 us | 131.00 us | -153.00 us | 319.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.23 ms | ccl_bound | 1.02 ms | 1.60 ms | 609.00 us | -229.00 us | 83.00 us | -252.00 us | 391.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.87 ms | on_target | 976.00 us | 1.45 ms | 439.00 us | 135.00 us | 124.00 us | -98.00 us | 561.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.88 ms | on_target | 969.00 us | 1.45 ms | 465.00 us | 118.00 us | 131.00 us | -96.00 us | 535.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.03 ms | ccl_bound | 979.00 us | 1.42 ms | 629.00 us | -33.00 us | 121.00 us | -73.00 us | 371.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.34 ms | ccl_bound | 977.00 us | 1.44 ms | 927.00 us | -342.00 us | 123.00 us | -87.00 us | 73.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 2.96 ms | on_target | 982.00 us | 1.42 ms | 565.00 us | 36.00 us | 118.00 us | -66.00 us | 435.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.68 ms | on_target | 985.00 us | 1.41 ms | 288.00 us | 321.00 us | 115.00 us | -55.00 us | 712.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.19 ms | ccl_bound | 1.09 ms | 1.42 ms | 685.00 us | -187.00 us | 14.00 us | -65.00 us | 315.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.13 ms | ccl_bound | 969.00 us | 1.38 ms | 780.00 us | -135.00 us | 131.00 us | -34.00 us | 220.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.84 ms | on_target | 972.00 us | 1.39 ms | 477.00 us | 162.00 us | 128.00 us | -39.00 us | 523.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.91 ms | on_target | 984.00 us | 1.41 ms | 516.00 us | 87.00 us | 116.00 us | -62.00 us | 484.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.16 ms | ccl_bound | 1.00 ms | 1.36 ms | 797.00 us | -161.00 us | 97.00 us | -9.00 us | 203.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.16 ms | ccl_bound | 976.00 us | 1.37 ms | 822.00 us | -164.00 us | 124.00 us | -16.00 us | 178.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.86 ms | on_target | 1.00 ms | 1.35 ms | 505.00 us | 140.00 us | 99.00 us | -2.00 us | 495.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.75 ms | on_target | 980.00 us | 1.32 ms | 444.00 us | 254.00 us | 120.00 us | 29.00 us | 556.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 3.04 ms | mask_bound | 1.16 ms | 1.34 ms | 536.00 us | -36.00 us | -56.00 us | 7.00 us | 464.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.82 ms | on_target | 976.00 us | 1.31 ms | 531.00 us | 182.00 us | 124.00 us | 40.00 us | 469.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

