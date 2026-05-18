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
| estimated_total | 2.79 ms | 2.76 ms | 3.29 ms | 7.12 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.00 ms | 984.78 us | 1.07 ms | 1.53 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.15 ms | 1.14 ms | 1.41 ms | 1.68 ms |
| run_length_ccl_scan | 1.12 ms | 1.11 ms | 1.37 ms | 1.63 ms |
| run_length_ccl_finalize | 27.29 us | 26.54 us | 36.85 us | 44.85 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 27.29 us | 26.54 us | 36.85 us | 44.85 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 634.74 us | 595.56 us | 1.05 ms | 4.95 ms |
| roi_decode | 10.19 us | 9.24 us | 18.56 us | 29.48 us |
| roi_prefilter_candidate_decode_total | 645.48 us | 603.48 us | 1.08 ms | 4.95 ms |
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
| > 2.50 ms | 161 |
| > 3.00 ms | 32 |
| > 3.50 ms | 3 |
| > 4.00 ms | 1 |
| real max | 7.12 ms |
| diagnostic max without single slowest frame | 3.80 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 2 |
| ccl_bound | 6 |
| roi_bound | 10 |
| mixed | 3 |
| aggregate_under_stage_targets | 11 |
| total | 32 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 2 |
| ccl | 6 |
| roi | 10 |
| mask+ccl | 1 |
| mask+roi | 0 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 11 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 22 | 7.12 ms | 1.04 ms | 1.13 ms | 4.95 ms | 17497 | 23.79% | 73.26% | 2.93% | 7 | 16498 | 7 | 16498 | 4320 | 3582 |
| ccl | 38 | 3.80 ms | 965.00 us | 1.68 ms | 1.15 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| roi | 22 | 7.12 ms | 1.04 ms | 1.13 ms | 4.95 ms | 17497 | 23.79% | 73.26% | 2.93% | 7 | 16498 | 7 | 16498 | 4320 | 3582 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 22 | 7.12 ms | 1.13 ms | 4.95 ms | 17497 | 4163 | 12820 | 514 | 23.79% | 73.26% | 2.93% | 7 | 16498 | 7 | 16498 | 4320 | 0 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.80 ms | 1.68 ms | 1.15 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 22 | 7.12 ms | 1.13 ms | 4.95 ms | 17497 | 4163 | 12820 | 514 | 23.79% | 73.26% | 2.93% | 7 | 16498 | 7 | 16498 | 4320 | 0 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 22 | 7.12 ms | 1.04 ms | 1.13 ms | 4.95 ms | 7 | 16498 | 7 | 16498 | 4320 | 0 | 3582 | 17497 | 23.79% | 73.26% | 2.93% |
| 3 | 3.80 ms | 1.07 ms | 1.11 ms | 1.61 ms | 13 | 51782 | 13 | 51782 | 16368 | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.39 ms | 1.00 ms | 1.16 ms | 1.23 ms | 10 | 39430 | 10 | 39430 | 19153 | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.19 ms | 981.00 us | 1.03 ms | 1.18 ms | 12 | 38466 | 12 | 38466 | 7176 | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.12 ms | 979.00 us | 1.06 ms | 1.08 ms | 9 | 35425 | 9 | 35425 | 11934 | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 22
- roi_time: 4.95 ms
- merged_rois: 7
- merged_roi_area: 16498
- largest_roi_area: 4320

| Rank | ROI Area | Share |
| ---: | ---: | ---: |
| 1 | 4320 | 26.18% |
| 2 | 3960 | 24.00% |
| 3 | 2184 | 13.23% |
| 4 | 1850 | 11.21% |
| 5 | 1610 | 9.75% |
| 6 | 1551 | 9.40% |
| 7 | 1023 | 6.20% |


## Worst ROI Frame Timing Breakdown

- frame: 22
- roi_time: 4.95 ms
- merged_rois: 7
- merged_roi_area: 16498

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 4.45 ms | 3960 | 679 | 17.14% | 134 | 639 | 2 | 53 | 0 | 89.77% | 24.00% |
| 2 | 121.00 us | 4320 | 885 | 20.48% | 229 | 885 | 2 | 94 | 0 | 2.44% | 26.18% |
| 3 | 76.00 us | 1551 | 419 | 27.01% | 115 | 430 | 4 | 29 | 0 | 1.53% | 9.40% |
| 4 | 69.00 us | 2184 | 457 | 20.92% | 111 | 463 | 2 | 50 | 0 | 1.39% | 13.23% |
| 5 | 65.00 us | 1610 | 562 | 34.90% | 114 | 551 | 0 | 35 | 0 | 1.31% | 9.75% |
| 6 | 55.00 us | 1850 | 495 | 26.75% | 128 | 491 | 2 | 48 | 0 | 1.11% | 11.21% |
| 7 | 39.00 us | 1023 | 377 | 36.85% | 70 | 299 | 3 | 30 | 0 | 0.78% | 6.20% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 90.83 ms | 66.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 15.59 ms | 116.00 us | 20 | 0.53 |
| large | 16385+ | 8 | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.27 ms | 409.00 us | 15 | 0.37 |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.1135 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 3.29 ms | 292.00 us | 1.02 ms | 1.35 ms | 920.00 us | 76.00 us | 3.00 us | 80.00 us | 20882 | 8 | 44015 |
| 169 | 3.27 ms | 270.00 us | 1.01 ms | 1.34 ms | 910.00 us | 86.00 us | 5.00 us | 90.00 us | 20835 | 12 | 29067 |
| 116 | 3.15 ms | 148.00 us | 976.00 us | 1.23 ms | 941.00 us | 124.00 us | 120.00 us | 59.00 us | 18987 | 6 | 40701 |
| 153 | 3.13 ms | 128.00 us | 970.00 us | 1.22 ms | 940.00 us | 130.00 us | 134.00 us | 60.00 us | 18634 | 11 | 28666 |
| 168 | 3.11 ms | 106.00 us | 991.00 us | 1.31 ms | 802.00 us | 109.00 us | 39.00 us | 198.00 us | 20310 | 10 | 25278 |
| 45 | 3.07 ms | 68.00 us | 974.00 us | 1.25 ms | 838.00 us | 126.00 us | 95.00 us | 162.00 us | 19890 | 11 | 24303 |
| 171 | 3.06 ms | 58.00 us | 978.00 us | 1.28 ms | 797.00 us | 122.00 us | 68.00 us | 203.00 us | 19474 | 9 | 23900 |
| 163 | 3.04 ms | 44.00 us | 984.00 us | 1.14 ms | 924.00 us | 116.00 us | 215.00 us | 76.00 us | 16354 | 10 | 28709 |
| 155 | 3.03 ms | 27.00 us | 974.00 us | 1.23 ms | 827.00 us | 126.00 us | 125.00 us | 173.00 us | 18632 | 10 | 27279 |
| 157 | 3.01 ms | 10.00 us | 969.00 us | 1.12 ms | 915.00 us | 131.00 us | 225.00 us | 85.00 us | 16723 | 12 | 34474 |
| 113 | 3.00 ms | 1.00 us | 1.02 ms | 1.27 ms | 717.00 us | 83.00 us | 84.00 us | 283.00 us | 19526 | 8 | 23637 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 1 | 336.12 | 4122 |
| mask_excess_over_stage_target_us | 0 | 21.41 | 431 |
| ccl_excess_over_stage_target_us | 0 | 29.44 | 329 |
| roi_excess_over_stage_target_us | 0 | 175.03 | 3951 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 4 |
| ccl | 14 |
| roi | 14 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 22 | 7.12 ms | roi_bound | 1.04 ms | 1.13 ms | 4.95 ms | -4.12 ms | 61.00 us | 218.00 us | -3.95 ms | 3582 | 7 | 7 | 16498 | 0 | 0 | 17497 | 4163 | 12820 | 514 | 16695 | 13967 | 13967 | 0 | 0 | 633 | 581 |
| 3 | 3.80 ms | roi_bound | 1.07 ms | 1.11 ms | 1.61 ms | -798.00 us | 30.00 us | 236.00 us | -612.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 38 | 3.80 ms | mixed | 965.00 us | 1.68 ms | 1.15 ms | -796.00 us | 135.00 us | -329.00 us | -151.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 3.48 ms | roi_bound | 1.06 ms | 1.30 ms | 1.12 ms | -479.00 us | 44.00 us | 48.00 us | -120.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 27 | 3.40 ms | mixed | 986.00 us | 1.41 ms | 1.01 ms | -402.00 us | 114.00 us | -56.00 us | -9.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 59 | 3.40 ms | mixed | 1.53 ms | 1.52 ms | 344.00 us | -395.00 us | -431.00 us | -169.00 us | 656.00 us | 4254 | 5 | 5 | 9566 | 2 | 0 | 17434 | 4738 | 12237 | 459 | 16621 | 13230 | 13230 | 0 | 0 | 534 | 484 |
| 161 | 3.39 ms | roi_bound | 1.00 ms | 1.16 ms | 1.23 ms | -393.00 us | 97.00 us | 190.00 us | -230.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 3.32 ms | roi_bound | 977.00 us | 1.23 ms | 1.11 ms | -316.00 us | 123.00 us | 121.00 us | -109.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.31 ms | roi_bound | 967.00 us | 1.30 ms | 1.03 ms | -306.00 us | 133.00 us | 47.00 us | -34.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 1.02 ms | 1.35 ms | 920.00 us | -292.00 us | 76.00 us | 3.00 us | 80.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 910.00 us | -270.00 us | 86.00 us | 5.00 us | 90.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 117 | 3.25 ms | roi_bound | 970.00 us | 1.21 ms | 1.07 ms | -247.00 us | 130.00 us | 143.00 us | -69.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 28 | 3.22 ms | ccl_bound | 999.00 us | 1.48 ms | 740.00 us | -221.00 us | 101.00 us | -130.00 us | 260.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 160 | 3.22 ms | roi_bound | 980.00 us | 1.19 ms | 1.05 ms | -219.00 us | 120.00 us | 163.00 us | -50.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 0 | 3.21 ms | mask_bound | 1.24 ms | 1.20 ms | 769.00 us | -207.00 us | -135.00 us | 147.00 us | 231.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 199 | 3.19 ms | roi_bound | 981.00 us | 1.03 ms | 1.18 ms | -193.00 us | 119.00 us | 320.00 us | -181.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 116 | 3.15 ms | aggregate_under_stage_targets | 976.00 us | 1.23 ms | 941.00 us | -148.00 us | 124.00 us | 120.00 us | 59.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 3.13 ms | aggregate_under_stage_targets | 970.00 us | 1.22 ms | 940.00 us | -128.00 us | 130.00 us | 134.00 us | 60.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 13 | 3.12 ms | roi_bound | 979.00 us | 1.06 ms | 1.08 ms | -122.00 us | 121.00 us | 293.00 us | -85.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 34 | 3.11 ms | ccl_bound | 976.00 us | 1.36 ms | 777.00 us | -111.00 us | 124.00 us | -8.00 us | 223.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 59 | 3.40 ms | mixed | 1.53 ms | 1.52 ms | 344.00 us | -395.00 us | -431.00 us | -169.00 us | 656.00 us | 4254 | 5 | 5 | 9566 | 2 | 0 | 17434 | 4738 | 12237 | 459 | 16621 | 13230 | 13230 | 0 | 0 | 534 | 484 |
| 181 | 2.92 ms | on_target | 1.42 ms | 1.15 ms | 349.00 us | 84.00 us | -317.00 us | 201.00 us | 651.00 us | 4253 | 5 | 5 | 13534 | 2 | 1 | 17880 | 4799 | 12527 | 554 | 17047 | 13712 | 13712 | 0 | 0 | 631 | 546 |
| 81 | 2.91 ms | on_target | 1.30 ms | 1.19 ms | 422.00 us | 94.00 us | -198.00 us | 165.00 us | 578.00 us | 4707 | 6 | 6 | 13233 | 2 | 2 | 16405 | 5176 | 10809 | 420 | 15591 | 11741 | 11741 | 0 | 0 | 512 | 469 |
| 122 | 2.97 ms | on_target | 1.27 ms | 1.30 ms | 404.00 us | 27.00 us | -173.00 us | 54.00 us | 596.00 us | 5562 | 6 | 6 | 15110 | 4 | 1 | 19895 | 6059 | 13343 | 493 | 19077 | 14381 | 14381 | 0 | 0 | 545 | 497 |
| 0 | 3.21 ms | mask_bound | 1.24 ms | 1.20 ms | 769.00 us | -207.00 us | -135.00 us | 147.00 us | 231.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 162 | 3.04 ms | mask_bound | 1.22 ms | 1.15 ms | 669.00 us | -36.00 us | -119.00 us | 203.00 us | 331.00 us | 4501 | 7 | 7 | 21590 | 1 | 0 | 16676 | 5072 | 11080 | 524 | 15866 | 12244 | 12244 | 0 | 0 | 640 | 571 |
| 79 | 2.57 ms | on_target | 1.12 ms | 1.10 ms | 352.00 us | 427.00 us | -19.00 us | 249.00 us | 648.00 us | 4592 | 5 | 5 | 11854 | 2 | 2 | 16154 | 4989 | 10788 | 377 | 15343 | 11606 | 11606 | 0 | 0 | 441 | 397 |
| 5 | 2.97 ms | on_target | 1.11 ms | 1.11 ms | 744.00 us | 32.00 us | -12.00 us | 239.00 us | 256.00 us | 2901 | 9 | 9 | 23413 | 2 | 0 | 18001 | 3418 | 14083 | 500 | 17161 | 15154 | 15154 | 0 | 0 | 571 | 517 |
| 4 | 2.91 ms | on_target | 1.11 ms | 1.10 ms | 702.00 us | 91.00 us | -10.00 us | 254.00 us | 298.00 us | 2664 | 8 | 8 | 15958 | 2 | 0 | 17673 | 3174 | 14009 | 490 | 16826 | 15081 | 15081 | 0 | 0 | 582 | 510 |
| 3 | 3.80 ms | roi_bound | 1.07 ms | 1.11 ms | 1.61 ms | -798.00 us | 30.00 us | 236.00 us | -612.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 76 | 2.60 ms | on_target | 1.06 ms | 1.01 ms | 534.00 us | 401.00 us | 41.00 us | 344.00 us | 466.00 us | 3682 | 8 | 8 | 17426 | 2 | 2 | 14557 | 4146 | 9972 | 439 | 13754 | 10926 | 10926 | 0 | 0 | 515 | 464 |
| 121 | 3.48 ms | roi_bound | 1.06 ms | 1.30 ms | 1.12 ms | -479.00 us | 44.00 us | 48.00 us | -120.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 77 | 3.00 ms | on_target | 1.05 ms | 1.01 ms | 933.00 us | 2.00 us | 48.00 us | 338.00 us | 67.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 78 | 2.58 ms | on_target | 1.05 ms | 1.03 ms | 499.00 us | 425.00 us | 53.00 us | 322.00 us | 501.00 us | 3990 | 7 | 7 | 16200 | 2 | 1 | 15185 | 4407 | 10383 | 395 | 14372 | 11246 | 11246 | 0 | 0 | 468 | 417 |
| 61 | 2.94 ms | on_target | 1.05 ms | 1.20 ms | 690.00 us | 64.00 us | 54.00 us | 151.00 us | 310.00 us | 4614 | 7 | 7 | 17614 | 2 | 1 | 18053 | 5138 | 12427 | 488 | 17245 | 13484 | 13484 | 0 | 0 | 569 | 524 |
| 101 | 2.25 ms | on_target | 1.04 ms | 908.00 us | 296.00 us | 755.00 us | 60.00 us | 442.00 us | 704.00 us | 2858 | 4 | 4 | 11372 | 3 | 1 | 13334 | 3243 | 9727 | 364 | 12490 | 10511 | 10511 | 0 | 0 | 420 | 385 |
| 22 | 7.12 ms | roi_bound | 1.04 ms | 1.13 ms | 4.95 ms | -4.12 ms | 61.00 us | 218.00 us | -3.95 ms | 3582 | 7 | 7 | 16498 | 0 | 0 | 17497 | 4163 | 12820 | 514 | 16695 | 13967 | 13967 | 0 | 0 | 633 | 581 |
| 84 | 2.37 ms | on_target | 1.03 ms | 935.00 us | 395.00 us | 633.00 us | 65.00 us | 415.00 us | 605.00 us | 3447 | 6 | 6 | 12975 | 2 | 2 | 13697 | 3891 | 9384 | 422 | 12895 | 10305 | 10305 | 0 | 0 | 499 | 444 |
| 6 | 2.56 ms | on_target | 1.03 ms | 1.05 ms | 476.00 us | 439.00 us | 67.00 us | 300.00 us | 524.00 us | 2692 | 5 | 5 | 16160 | 1 | 0 | 16975 | 3163 | 13370 | 442 | 16154 | 14339 | 14339 | 0 | 0 | 527 | 471 |
| 102 | 2.24 ms | on_target | 1.03 ms | 961.00 us | 245.00 us | 761.00 us | 68.00 us | 389.00 us | 755.00 us | 3167 | 3 | 3 | 8758 | 2 | 2 | 14286 | 3561 | 10354 | 371 | 13454 | 11150 | 11150 | 0 | 0 | 425 | 394 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.80 ms | mixed | 965.00 us | 1.68 ms | 1.15 ms | -796.00 us | 135.00 us | -329.00 us | -151.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 59 | 3.40 ms | mixed | 1.53 ms | 1.52 ms | 344.00 us | -395.00 us | -431.00 us | -169.00 us | 656.00 us | 4254 | 5 | 5 | 9566 | 2 | 0 | 17434 | 4738 | 12237 | 459 | 16621 | 13230 | 13230 | 0 | 0 | 534 | 484 |
| 39 | 2.93 ms | on_target | 1.00 ms | 1.50 ms | 419.00 us | 74.00 us | 96.00 us | -152.00 us | 581.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.22 ms | ccl_bound | 999.00 us | 1.48 ms | 740.00 us | -221.00 us | 101.00 us | -130.00 us | 260.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.06 ms | ccl_bound | 998.00 us | 1.45 ms | 608.00 us | -59.00 us | 102.00 us | -102.00 us | 392.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.93 ms | on_target | 969.00 us | 1.45 ms | 512.00 us | 73.00 us | 131.00 us | -96.00 us | 488.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 2.88 ms | on_target | 978.00 us | 1.44 ms | 467.00 us | 117.00 us | 122.00 us | -87.00 us | 533.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 30 | 3.07 ms | ccl_bound | 968.00 us | 1.42 ms | 686.00 us | -72.00 us | 132.00 us | -66.00 us | 314.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 3.01 ms | ccl_bound | 1.03 ms | 1.41 ms | 571.00 us | -13.00 us | 69.00 us | -61.00 us | 429.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 27 | 3.40 ms | mixed | 986.00 us | 1.41 ms | 1.01 ms | -402.00 us | 114.00 us | -56.00 us | -9.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 32 | 2.69 ms | on_target | 973.00 us | 1.40 ms | 319.00 us | 306.00 us | 127.00 us | -50.00 us | 681.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 41 | 2.70 ms | on_target | 997.00 us | 1.38 ms | 325.00 us | 296.00 us | 103.00 us | -31.00 us | 675.00 us | 5428 | 5 | 5 | 8385 | 0 | 0 | 20105 | 5976 | 13624 | 505 | 19281 | 14713 | 14713 | 0 | 0 | 584 | 548 |
| 35 | 2.97 ms | on_target | 982.00 us | 1.38 ms | 609.00 us | 29.00 us | 118.00 us | -30.00 us | 391.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 36 | 3.10 ms | ccl_bound | 992.00 us | 1.37 ms | 733.00 us | -97.00 us | 108.00 us | -21.00 us | 267.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 33 | 2.87 ms | on_target | 983.00 us | 1.36 ms | 523.00 us | 132.00 us | 117.00 us | -10.00 us | 477.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 34 | 3.11 ms | ccl_bound | 976.00 us | 1.36 ms | 777.00 us | -111.00 us | 124.00 us | -8.00 us | 223.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 1.02 ms | 1.35 ms | 920.00 us | -292.00 us | 76.00 us | 3.00 us | 80.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 910.00 us | -270.00 us | 86.00 us | 5.00 us | 90.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.91 ms | on_target | 996.00 us | 1.34 ms | 568.00 us | 93.00 us | 104.00 us | 7.00 us | 432.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 120 | 2.92 ms | on_target | 990.00 us | 1.34 ms | 594.00 us | 79.00 us | 110.00 us | 14.00 us | 406.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 22 | 7.12 ms | roi_bound | 1.04 ms | 1.13 ms | 4.95 ms | -4.12 ms | 61.00 us | 218.00 us | -3.95 ms | 3582 | 7 | 7 | 16498 | 0 | 0 | 17497 | 4163 | 12820 | 514 | 16695 | 13967 | 13967 | 0 | 0 | 633 | 581 |
| 3 | 3.80 ms | roi_bound | 1.07 ms | 1.11 ms | 1.61 ms | -798.00 us | 30.00 us | 236.00 us | -612.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.39 ms | roi_bound | 1.00 ms | 1.16 ms | 1.23 ms | -393.00 us | 97.00 us | 190.00 us | -230.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.19 ms | roi_bound | 981.00 us | 1.03 ms | 1.18 ms | -193.00 us | 119.00 us | 320.00 us | -181.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.80 ms | mixed | 965.00 us | 1.68 ms | 1.15 ms | -796.00 us | 135.00 us | -329.00 us | -151.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 3.48 ms | roi_bound | 1.06 ms | 1.30 ms | 1.12 ms | -479.00 us | 44.00 us | 48.00 us | -120.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 3.32 ms | roi_bound | 977.00 us | 1.23 ms | 1.11 ms | -316.00 us | 123.00 us | 121.00 us | -109.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 3.12 ms | roi_bound | 979.00 us | 1.06 ms | 1.08 ms | -122.00 us | 121.00 us | 293.00 us | -85.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 117 | 3.25 ms | roi_bound | 970.00 us | 1.21 ms | 1.07 ms | -247.00 us | 130.00 us | 143.00 us | -69.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 160 | 3.22 ms | roi_bound | 980.00 us | 1.19 ms | 1.05 ms | -219.00 us | 120.00 us | 163.00 us | -50.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 49 | 3.31 ms | roi_bound | 967.00 us | 1.30 ms | 1.03 ms | -306.00 us | 133.00 us | 47.00 us | -34.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 27 | 3.40 ms | mixed | 986.00 us | 1.41 ms | 1.01 ms | -402.00 us | 114.00 us | -56.00 us | -9.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 150 | 2.97 ms | on_target | 1.00 ms | 1.01 ms | 955.00 us | 33.00 us | 96.00 us | 344.00 us | 45.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 116 | 3.15 ms | aggregate_under_stage_targets | 976.00 us | 1.23 ms | 941.00 us | -148.00 us | 124.00 us | 120.00 us | 59.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 3.13 ms | aggregate_under_stage_targets | 970.00 us | 1.22 ms | 940.00 us | -128.00 us | 130.00 us | 134.00 us | 60.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 77 | 3.00 ms | on_target | 1.05 ms | 1.01 ms | 933.00 us | 2.00 us | 48.00 us | 338.00 us | 67.00 us | 3676 | 12 | 12 | 27260 | 2 | 1 | 14665 | 4112 | 10149 | 404 | 13854 | 11027 | 11027 | 0 | 0 | 474 | 436 |
| 163 | 3.04 ms | aggregate_under_stage_targets | 984.00 us | 1.14 ms | 924.00 us | -44.00 us | 116.00 us | 215.00 us | 76.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 1.02 ms | 1.35 ms | 920.00 us | -292.00 us | 76.00 us | 3.00 us | 80.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 157 | 3.01 ms | aggregate_under_stage_targets | 969.00 us | 1.12 ms | 915.00 us | -10.00 us | 131.00 us | 225.00 us | 85.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 910.00 us | -270.00 us | 86.00 us | 5.00 us | 90.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.48 ms | roi_bound | 1.06 ms | 1.30 ms | 1.12 ms | -479.00 us | 44.00 us | 48.00 us | -120.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.80 ms | roi_bound | 1.07 ms | 1.11 ms | 1.61 ms | -798.00 us | 30.00 us | 236.00 us | -612.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.25 ms | roi_bound | 970.00 us | 1.21 ms | 1.07 ms | -247.00 us | 130.00 us | 143.00 us | -69.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 1.02 ms | 1.35 ms | 920.00 us | -292.00 us | 76.00 us | 3.00 us | 80.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.98 ms | on_target | 1.02 ms | 1.07 ms | 895.00 us | 18.00 us | 84.00 us | 279.00 us | 105.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.96 ms | on_target | 983.00 us | 1.16 ms | 817.00 us | 41.00 us | 117.00 us | 191.00 us | 183.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.15 ms | aggregate_under_stage_targets | 976.00 us | 1.23 ms | 941.00 us | -148.00 us | 124.00 us | 120.00 us | 59.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.39 ms | roi_bound | 1.00 ms | 1.16 ms | 1.23 ms | -393.00 us | 97.00 us | 190.00 us | -230.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.80 ms | on_target | 1.02 ms | 1.02 ms | 761.00 us | 201.00 us | 82.00 us | 331.00 us | 239.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.19 ms | roi_bound | 981.00 us | 1.03 ms | 1.18 ms | -193.00 us | 119.00 us | 320.00 us | -181.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.22 ms | roi_bound | 980.00 us | 1.19 ms | 1.05 ms | -219.00 us | 120.00 us | 163.00 us | -50.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.12 ms | roi_bound | 979.00 us | 1.06 ms | 1.08 ms | -122.00 us | 121.00 us | 293.00 us | -85.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.01 ms | aggregate_under_stage_targets | 969.00 us | 1.12 ms | 915.00 us | -10.00 us | 131.00 us | 225.00 us | 85.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.32 ms | roi_bound | 977.00 us | 1.23 ms | 1.11 ms | -316.00 us | 123.00 us | 121.00 us | -109.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.31 ms | roi_bound | 967.00 us | 1.30 ms | 1.03 ms | -306.00 us | 133.00 us | 47.00 us | -34.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.80 ms | mixed | 965.00 us | 1.68 ms | 1.15 ms | -796.00 us | 135.00 us | -329.00 us | -151.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.89 ms | on_target | 987.00 us | 1.05 ms | 852.00 us | 108.00 us | 113.00 us | 297.00 us | 148.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.97 ms | on_target | 1.00 ms | 1.01 ms | 955.00 us | 33.00 us | 96.00 us | 344.00 us | 45.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.75 ms | on_target | 1.00 ms | 1.04 ms | 719.00 us | 245.00 us | 100.00 us | 314.00 us | 281.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 910.00 us | -270.00 us | 86.00 us | 5.00 us | 90.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.80 ms | mixed | 965.00 us | 1.68 ms | 1.15 ms | -796.00 us | 135.00 us | -329.00 us | -151.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.93 ms | on_target | 1.00 ms | 1.50 ms | 419.00 us | 74.00 us | 96.00 us | -152.00 us | 581.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.22 ms | ccl_bound | 999.00 us | 1.48 ms | 740.00 us | -221.00 us | 101.00 us | -130.00 us | 260.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.88 ms | on_target | 978.00 us | 1.44 ms | 467.00 us | 117.00 us | 122.00 us | -87.00 us | 533.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.06 ms | ccl_bound | 998.00 us | 1.45 ms | 608.00 us | -59.00 us | 102.00 us | -102.00 us | 392.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 2.93 ms | on_target | 969.00 us | 1.45 ms | 512.00 us | 73.00 us | 131.00 us | -96.00 us | 488.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 910.00 us | -270.00 us | 86.00 us | 5.00 us | 90.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.07 ms | ccl_bound | 968.00 us | 1.42 ms | 686.00 us | -72.00 us | 132.00 us | -66.00 us | 314.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 3.01 ms | ccl_bound | 1.03 ms | 1.41 ms | 571.00 us | -13.00 us | 69.00 us | -61.00 us | 429.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 1.02 ms | 1.35 ms | 920.00 us | -292.00 us | 76.00 us | 3.00 us | 80.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.11 ms | aggregate_under_stage_targets | 991.00 us | 1.31 ms | 802.00 us | -106.00 us | 109.00 us | 39.00 us | 198.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.69 ms | on_target | 973.00 us | 1.40 ms | 319.00 us | 306.00 us | 127.00 us | -50.00 us | 681.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.91 ms | on_target | 996.00 us | 1.34 ms | 568.00 us | 93.00 us | 104.00 us | 7.00 us | 432.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.89 ms | on_target | 995.00 us | 1.29 ms | 600.00 us | 112.00 us | 105.00 us | 58.00 us | 400.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.40 ms | mixed | 986.00 us | 1.41 ms | 1.01 ms | -402.00 us | 114.00 us | -56.00 us | -9.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.10 ms | ccl_bound | 992.00 us | 1.37 ms | 733.00 us | -97.00 us | 108.00 us | -21.00 us | 267.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.06 ms | aggregate_under_stage_targets | 978.00 us | 1.28 ms | 797.00 us | -58.00 us | 122.00 us | 68.00 us | 203.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.92 ms | on_target | 990.00 us | 1.34 ms | 594.00 us | 79.00 us | 110.00 us | 14.00 us | 406.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 2.97 ms | on_target | 982.00 us | 1.38 ms | 609.00 us | 29.00 us | 118.00 us | -30.00 us | 391.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.87 ms | on_target | 983.00 us | 1.36 ms | 523.00 us | 132.00 us | 117.00 us | -10.00 us | 477.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.80 ms | mixed | 965.00 us | 1.68 ms | 1.15 ms | -796.00 us | 135.00 us | -329.00 us | -151.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.93 ms | on_target | 1.00 ms | 1.50 ms | 419.00 us | 74.00 us | 96.00 us | -152.00 us | 581.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.22 ms | ccl_bound | 999.00 us | 1.48 ms | 740.00 us | -221.00 us | 101.00 us | -130.00 us | 260.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.06 ms | ccl_bound | 998.00 us | 1.45 ms | 608.00 us | -59.00 us | 102.00 us | -102.00 us | 392.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.88 ms | on_target | 978.00 us | 1.44 ms | 467.00 us | 117.00 us | 122.00 us | -87.00 us | 533.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 2.93 ms | on_target | 969.00 us | 1.45 ms | 512.00 us | 73.00 us | 131.00 us | -96.00 us | 488.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.07 ms | ccl_bound | 968.00 us | 1.42 ms | 686.00 us | -72.00 us | 132.00 us | -66.00 us | 314.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.40 ms | mixed | 986.00 us | 1.41 ms | 1.01 ms | -402.00 us | 114.00 us | -56.00 us | -9.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 2.97 ms | on_target | 982.00 us | 1.38 ms | 609.00 us | 29.00 us | 118.00 us | -30.00 us | 391.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.69 ms | on_target | 973.00 us | 1.40 ms | 319.00 us | 306.00 us | 127.00 us | -50.00 us | 681.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.10 ms | ccl_bound | 992.00 us | 1.37 ms | 733.00 us | -97.00 us | 108.00 us | -21.00 us | 267.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.11 ms | ccl_bound | 976.00 us | 1.36 ms | 777.00 us | -111.00 us | 124.00 us | -8.00 us | 223.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.87 ms | on_target | 983.00 us | 1.36 ms | 523.00 us | 132.00 us | 117.00 us | -10.00 us | 477.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 3.01 ms | ccl_bound | 1.03 ms | 1.41 ms | 571.00 us | -13.00 us | 69.00 us | -61.00 us | 429.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.29 ms | aggregate_under_stage_targets | 1.02 ms | 1.35 ms | 920.00 us | -292.00 us | 76.00 us | 3.00 us | 80.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.27 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 910.00 us | -270.00 us | 86.00 us | 5.00 us | 90.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.91 ms | on_target | 996.00 us | 1.34 ms | 568.00 us | 93.00 us | 104.00 us | 7.00 us | 432.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.78 ms | on_target | 965.00 us | 1.32 ms | 488.00 us | 224.00 us | 135.00 us | 27.00 us | 512.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.92 ms | on_target | 990.00 us | 1.34 ms | 594.00 us | 79.00 us | 110.00 us | 14.00 us | 406.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.86 ms | on_target | 974.00 us | 1.30 ms | 587.00 us | 141.00 us | 126.00 us | 53.00 us | 413.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

