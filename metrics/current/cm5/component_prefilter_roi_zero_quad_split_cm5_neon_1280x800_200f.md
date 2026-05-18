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
| estimated_total | 2.81 ms | 2.79 ms | 3.34 ms | 3.85 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.02 ms | 997.68 us | 1.14 ms | 1.48 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.17 ms | 1.14 ms | 1.43 ms | 1.79 ms |
| run_length_ccl_scan | 1.14 ms | 1.11 ms | 1.39 ms | 1.76 ms |
| run_length_ccl_finalize | 27.11 us | 26.67 us | 36.56 us | 44.11 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 27.11 us | 26.67 us | 36.56 us | 44.11 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 628.47 us | 609.07 us | 1.02 ms | 1.60 ms |
| roi_decode | 11.03 us | 10.17 us | 19.82 us | 62.98 us |
| roi_prefilter_candidate_decode_total | 640.03 us | 622.15 us | 1.05 ms | 1.61 ms |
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
| > 2.50 ms | 163 |
| > 3.00 ms | 52 |
| > 3.50 ms | 5 |
| > 4.00 ms | 0 |
| real max | 3.85 ms |
| diagnostic max without single slowest frame | 3.76 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 4 |
| ccl_bound | 11 |
| roi_bound | 8 |
| mixed | 6 |
| aggregate_under_stage_targets | 23 |
| total | 52 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 4 |
| ccl | 11 |
| roi | 8 |
| mask+ccl | 3 |
| mask+roi | 0 |
| ccl+roi | 2 |
| mask+ccl+roi | 1 |
| aggregate_under_stage_targets | 23 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 38 | 3.85 ms | 988.00 us | 1.69 ms | 1.17 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| ccl | 10 | 3.64 ms | 1.00 ms | 1.79 ms | 842.00 us | 17833 | 21.49% | 75.38% | 3.11% | 9 | 24033 | 9 | 24033 | 6804 | 3236 |
| roi | 3 | 3.76 ms | 998.00 us | 1.16 ms | 1.60 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.85 ms | 1.69 ms | 1.17 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 10 | 3.64 ms | 1.79 ms | 842.00 us | 17833 | 3834 | 13444 | 555 | 21.49% | 75.38% | 3.11% | 9 | 24033 | 9 | 24033 | 6804 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.76 ms | 1.16 ms | 1.60 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.76 ms | 998.00 us | 1.16 ms | 1.60 ms | 13 | 51782 | 13 | 51782 | 16368 | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 3.34 ms | 980.00 us | 1.15 ms | 1.21 ms | 10 | 39430 | 10 | 39430 | 19153 | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.22 ms | 982.00 us | 1.04 ms | 1.20 ms | 12 | 38466 | 12 | 38466 | 7176 | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.22 ms | 1.04 ms | 1.06 ms | 1.12 ms | 9 | 35425 | 9 | 35425 | 11934 | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.60 ms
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
- roi_time: 1.60 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 396.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.70% | 31.60% |
| 2 | 344.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.45% | 25.59% |
| 3 | 115.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 7.17% | 7.12% |
| 4 | 90.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.61% | 5.47% |
| 5 | 87.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.42% | 5.21% |
| 6 | 63.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.93% | 4.01% |
| 7 | 60.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.74% | 4.05% |
| 8 | 59.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.68% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad Time | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.28 ms | 367 | 16.08 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 88.36 ms | 65.00 us | 29 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 10.16 ms | 72 | 5.83 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 15.99 ms | 119.00 us | 21 | 0.53 |
| large | 16385+ | 8 | 6 | 2.35 ms | 2 | 944.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.30 ms | 412.00 us | 15 | 0.37 |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2923 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 116 | 3.20 ms | 198.00 us | 1.00 ms | 1.24 ms | 950.00 us | 97.00 us | 106.00 us | 50.00 us | 18987 | 6 | 40701 |
| 168 | 3.18 ms | 181.00 us | 1.01 ms | 1.34 ms | 827.00 us | 88.00 us | 9.00 us | 173.00 us | 20310 | 10 | 25278 |
| 111 | 3.17 ms | 170.00 us | 1.08 ms | 1.35 ms | 748.00 us | 24.00 us | 4.00 us | 252.00 us | 20479 | 5 | 19863 |
| 153 | 3.16 ms | 163.00 us | 995.00 us | 1.22 ms | 944.00 us | 105.00 us | 127.00 us | 56.00 us | 18634 | 11 | 28666 |
| 45 | 3.13 ms | 134.00 us | 981.00 us | 1.30 ms | 853.00 us | 119.00 us | 51.00 us | 147.00 us | 19890 | 11 | 24303 |
| 126 | 3.12 ms | 117.00 us | 1.05 ms | 1.19 ms | 879.00 us | 54.00 us | 159.00 us | 121.00 us | 17284 | 7 | 42000 |
| 171 | 3.10 ms | 102.00 us | 995.00 us | 1.29 ms | 814.00 us | 105.00 us | 58.00 us | 186.00 us | 19474 | 9 | 23900 |
| 113 | 3.08 ms | 77.00 us | 1.02 ms | 1.28 ms | 769.00 us | 78.00 us | 65.00 us | 231.00 us | 19526 | 8 | 23637 |
| 155 | 3.08 ms | 76.00 us | 1.00 ms | 1.23 ms | 842.00 us | 98.00 us | 119.00 us | 158.00 us | 18632 | 10 | 27279 |
| 70 | 3.07 ms | 69.00 us | 1.01 ms | 1.14 ms | 920.00 us | 94.00 us | 208.00 us | 80.00 us | 17116 | 10 | 25338 |
| 47 | 3.04 ms | 44.00 us | 991.00 us | 1.27 ms | 785.00 us | 109.00 us | 84.00 us | 215.00 us | 19770 | 8 | 20622 |
| 157 | 3.04 ms | 42.00 us | 986.00 us | 1.13 ms | 927.00 us | 114.00 us | 222.00 us | 73.00 us | 16723 | 12 | 34474 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 1 | 201.15 | 846 |
| mask_excess_over_stage_target_us | 0 | 25.44 | 384 |
| ccl_excess_over_stage_target_us | 0 | 35.48 | 438 |
| roi_excess_over_stage_target_us | 0 | 34.38 | 603 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 13 |
| ccl | 23 |
| roi | 16 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.85 ms | mixed | 988.00 us | 1.69 ms | 1.17 ms | -846.00 us | 112.00 us | -337.00 us | -170.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 3.76 ms | roi_bound | 998.00 us | 1.16 ms | 1.60 ms | -764.00 us | 102.00 us | 188.00 us | -603.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 49 | 3.71 ms | mixed | 1.25 ms | 1.36 ms | 1.10 ms | -708.00 us | -150.00 us | -6.00 us | -101.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 10 | 3.64 ms | ccl_bound | 1.00 ms | 1.79 ms | 842.00 us | -636.00 us | 95.00 us | -438.00 us | 158.00 us | 3236 | 9 | 9 | 24033 | 2 | 0 | 17833 | 3834 | 13444 | 555 | 17012 | 14665 | 14665 | 0 | 0 | 666 | 598 |
| 169 | 3.63 ms | mixed | 1.31 ms | 1.38 ms | 932.00 us | -627.00 us | -214.00 us | -31.00 us | 68.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 121 | 3.49 ms | roi_bound | 1.05 ms | 1.31 ms | 1.13 ms | -493.00 us | 50.00 us | 41.00 us | -133.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 27 | 3.46 ms | mixed | 1.02 ms | 1.42 ms | 1.02 ms | -465.00 us | 81.00 us | -70.00 us | -24.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 167 | 3.45 ms | mixed | 1.15 ms | 1.45 ms | 848.00 us | -446.00 us | -50.00 us | -97.00 us | 152.00 us | 5054 | 11 | 11 | 23963 | 2 | 1 | 18612 | 5603 | 12495 | 514 | 17806 | 13637 | 13637 | 0 | 0 | 628 | 549 |
| 20 | 3.35 ms | roi_bound | 1.00 ms | 1.22 ms | 1.13 ms | -355.00 us | 95.00 us | 128.00 us | -127.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 161 | 3.34 ms | roi_bound | 980.00 us | 1.15 ms | 1.21 ms | -341.00 us | 120.00 us | 196.00 us | -206.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 124 | 3.32 ms | ccl_bound | 998.00 us | 1.38 ms | 941.00 us | -320.00 us | 102.00 us | -29.00 us | 59.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 117 | 3.31 ms | roi_bound | 1.00 ms | 1.23 ms | 1.08 ms | -313.00 us | 97.00 us | 122.00 us | -81.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 28 | 3.30 ms | ccl_bound | 1.06 ms | 1.49 ms | 749.00 us | -299.00 us | 41.00 us | -140.00 us | 251.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 34 | 3.26 ms | ccl_bound | 1.02 ms | 1.37 ms | 868.00 us | -261.00 us | 80.00 us | -22.00 us | 132.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 0 | 3.23 ms | mask_bound | 1.26 ms | 1.20 ms | 778.00 us | -235.00 us | -157.00 us | 151.00 us | 222.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 69 | 3.23 ms | mask_bound | 1.36 ms | 1.19 ms | 687.00 us | -233.00 us | -258.00 us | 164.00 us | 313.00 us | 4947 | 8 | 8 | 18015 | 2 | 0 | 17774 | 5382 | 11951 | 441 | 16963 | 12884 | 12884 | 0 | 0 | 492 | 435 |
| 90 | 3.23 ms | mask_bound | 1.48 ms | 1.05 ms | 694.00 us | -225.00 us | -384.00 us | 303.00 us | 306.00 us | 3868 | 6 | 6 | 21176 | 2 | 1 | 15696 | 4295 | 10975 | 426 | 14894 | 11883 | 11883 | 0 | 0 | 482 | 427 |
| 199 | 3.22 ms | roi_bound | 982.00 us | 1.04 ms | 1.20 ms | -224.00 us | 118.00 us | 313.00 us | -204.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 13 | 3.22 ms | roi_bound | 1.04 ms | 1.06 ms | 1.12 ms | -219.00 us | 60.00 us | 287.00 us | -116.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 30 | 3.21 ms | ccl_bound | 1.06 ms | 1.43 ms | 720.00 us | -214.00 us | 37.00 us | -79.00 us | 280.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 90 | 3.23 ms | mask_bound | 1.48 ms | 1.05 ms | 694.00 us | -225.00 us | -384.00 us | 303.00 us | 306.00 us | 3868 | 6 | 6 | 21176 | 2 | 1 | 15696 | 4295 | 10975 | 426 | 14894 | 11883 | 11883 | 0 | 0 | 482 | 427 |
| 69 | 3.23 ms | mask_bound | 1.36 ms | 1.19 ms | 687.00 us | -233.00 us | -258.00 us | 164.00 us | 313.00 us | 4947 | 8 | 8 | 18015 | 2 | 0 | 17774 | 5382 | 11951 | 441 | 16963 | 12884 | 12884 | 0 | 0 | 492 | 435 |
| 169 | 3.63 ms | mixed | 1.31 ms | 1.38 ms | 932.00 us | -627.00 us | -214.00 us | -31.00 us | 68.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 0 | 3.23 ms | mask_bound | 1.26 ms | 1.20 ms | 778.00 us | -235.00 us | -157.00 us | 151.00 us | 222.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 49 | 3.71 ms | mixed | 1.25 ms | 1.36 ms | 1.10 ms | -708.00 us | -150.00 us | -6.00 us | -101.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 127 | 2.74 ms | on_target | 1.22 ms | 1.13 ms | 393.00 us | 262.00 us | -117.00 us | 222.00 us | 607.00 us | 4076 | 5 | 5 | 13080 | 2 | 1 | 16233 | 4591 | 11156 | 486 | 15398 | 12215 | 12215 | 0 | 0 | 573 | 515 |
| 11 | 3.13 ms | mask_bound | 1.17 ms | 1.12 ms | 847.00 us | -133.00 us | -68.00 us | 233.00 us | 153.00 us | 3123 | 9 | 9 | 25207 | 2 | 1 | 17709 | 3702 | 13460 | 547 | 16882 | 14653 | 14653 | 0 | 0 | 646 | 579 |
| 185 | 2.73 ms | on_target | 1.17 ms | 1.07 ms | 494.00 us | 265.00 us | -67.00 us | 276.00 us | 506.00 us | 3672 | 6 | 6 | 16321 | 2 | 2 | 16358 | 4218 | 11604 | 536 | 15537 | 12770 | 12770 | 0 | 0 | 630 | 546 |
| 167 | 3.45 ms | mixed | 1.15 ms | 1.45 ms | 848.00 us | -446.00 us | -50.00 us | -97.00 us | 152.00 us | 5054 | 11 | 11 | 23963 | 2 | 1 | 18612 | 5603 | 12495 | 514 | 17806 | 13637 | 13637 | 0 | 0 | 628 | 549 |
| 110 | 3.05 ms | mixed | 1.14 ms | 1.36 ms | 552.00 us | -51.00 us | -42.00 us | -6.00 us | 448.00 us | 5125 | 6 | 6 | 16649 | 2 | 1 | 19721 | 5619 | 13645 | 457 | 18884 | 14634 | 14634 | 0 | 0 | 532 | 494 |
| 8 | 2.46 ms | on_target | 1.11 ms | 1.04 ms | 313.00 us | 538.00 us | -8.00 us | 310.00 us | 687.00 us | 2813 | 5 | 5 | 8815 | 1 | 0 | 16706 | 3285 | 12986 | 435 | 15878 | 13938 | 13938 | 0 | 0 | 517 | 472 |
| 129 | 2.85 ms | on_target | 1.10 ms | 1.12 ms | 626.00 us | 149.00 us | -5.00 us | 231.00 us | 374.00 us | 3975 | 8 | 8 | 19659 | 3 | 2 | 16175 | 4483 | 11198 | 494 | 15348 | 12265 | 12265 | 0 | 0 | 573 | 508 |
| 12 | 2.93 ms | on_target | 1.08 ms | 1.12 ms | 729.00 us | 71.00 us | 23.00 us | 227.00 us | 271.00 us | 2932 | 7 | 7 | 19821 | 2 | 1 | 17044 | 3429 | 13182 | 433 | 16206 | 14158 | 14158 | 0 | 0 | 543 | 497 |
| 73 | 2.44 ms | on_target | 1.08 ms | 1.02 ms | 346.00 us | 561.00 us | 24.00 us | 333.00 us | 654.00 us | 3700 | 5 | 5 | 10203 | 1 | 0 | 15085 | 4136 | 10537 | 412 | 14298 | 11424 | 11424 | 0 | 0 | 475 | 436 |
| 111 | 3.17 ms | aggregate_under_stage_targets | 1.08 ms | 1.35 ms | 748.00 us | -170.00 us | 24.00 us | 4.00 us | 252.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |
| 53 | 3.00 ms | on_target | 1.07 ms | 1.32 ms | 602.00 us | 3.00 us | 26.00 us | 30.00 us | 398.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 | 5964 | 13860 | 483 | 19497 | 14931 | 14931 | 0 | 0 | 588 | 543 |
| 30 | 3.21 ms | ccl_bound | 1.06 ms | 1.43 ms | 720.00 us | -214.00 us | 37.00 us | -79.00 us | 280.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 148 | 2.66 ms | on_target | 1.06 ms | 1.08 ms | 512.00 us | 344.00 us | 39.00 us | 268.00 us | 488.00 us | 3412 | 7 | 7 | 16471 | 2 | 2 | 14768 | 4000 | 10222 | 546 | 13952 | 11421 | 11421 | 0 | 0 | 653 | 588 |
| 186 | 2.85 ms | on_target | 1.06 ms | 1.09 ms | 706.00 us | 146.00 us | 39.00 us | 263.00 us | 294.00 us | 3836 | 7 | 7 | 25638 | 4 | 1 | 16435 | 4382 | 11520 | 533 | 15635 | 12677 | 12677 | 0 | 0 | 624 | 546 |
| 28 | 3.30 ms | ccl_bound | 1.06 ms | 1.49 ms | 749.00 us | -299.00 us | 41.00 us | -140.00 us | 251.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 10 | 3.64 ms | ccl_bound | 1.00 ms | 1.79 ms | 842.00 us | -636.00 us | 95.00 us | -438.00 us | 158.00 us | 3236 | 9 | 9 | 24033 | 2 | 0 | 17833 | 3834 | 13444 | 555 | 17012 | 14665 | 14665 | 0 | 0 | 666 | 598 |
| 38 | 3.85 ms | mixed | 988.00 us | 1.69 ms | 1.17 ms | -846.00 us | 112.00 us | -337.00 us | -170.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 29 | 3.04 ms | ccl_bound | 1.02 ms | 1.53 ms | 486.00 us | -36.00 us | 77.00 us | -176.00 us | 514.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 39 | 2.92 ms | on_target | 987.00 us | 1.52 ms | 409.00 us | 84.00 us | 113.00 us | -169.00 us | 591.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.30 ms | ccl_bound | 1.06 ms | 1.49 ms | 749.00 us | -299.00 us | 41.00 us | -140.00 us | 251.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.08 ms | ccl_bound | 987.00 us | 1.47 ms | 621.00 us | -82.00 us | 113.00 us | -123.00 us | 379.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 3.01 ms | ccl_bound | 1.03 ms | 1.45 ms | 528.00 us | -13.00 us | 65.00 us | -99.00 us | 472.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 22 | 3.03 ms | ccl_bound | 987.00 us | 1.45 ms | 595.00 us | -30.00 us | 113.00 us | -97.00 us | 405.00 us | 3582 | 7 | 7 | 16498 | 0 | 0 | 17497 | 4163 | 12820 | 514 | 16695 | 13967 | 13967 | 0 | 0 | 633 | 581 |
| 167 | 3.45 ms | mixed | 1.15 ms | 1.45 ms | 848.00 us | -446.00 us | -50.00 us | -97.00 us | 152.00 us | 5054 | 11 | 11 | 23963 | 2 | 1 | 18612 | 5603 | 12495 | 514 | 17806 | 13637 | 13637 | 0 | 0 | 628 | 549 |
| 30 | 3.21 ms | ccl_bound | 1.06 ms | 1.43 ms | 720.00 us | -214.00 us | 37.00 us | -79.00 us | 280.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.46 ms | mixed | 1.02 ms | 1.42 ms | 1.02 ms | -465.00 us | 81.00 us | -70.00 us | -24.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 32 | 2.75 ms | on_target | 1.01 ms | 1.41 ms | 330.00 us | 251.00 us | 90.00 us | -58.00 us | 670.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 35 | 3.03 ms | ccl_bound | 998.00 us | 1.41 ms | 620.00 us | -26.00 us | 102.00 us | -57.00 us | 380.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 40 | 2.96 ms | on_target | 990.00 us | 1.40 ms | 568.00 us | 39.00 us | 110.00 us | -52.00 us | 432.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 36 | 3.12 ms | ccl_bound | 987.00 us | 1.39 ms | 743.00 us | -119.00 us | 113.00 us | -38.00 us | 257.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 169 | 3.63 ms | mixed | 1.31 ms | 1.38 ms | 932.00 us | -627.00 us | -214.00 us | -31.00 us | 68.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 124 | 3.32 ms | ccl_bound | 998.00 us | 1.38 ms | 941.00 us | -320.00 us | 102.00 us | -29.00 us | 59.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 34 | 3.26 ms | ccl_bound | 1.02 ms | 1.37 ms | 868.00 us | -261.00 us | 80.00 us | -22.00 us | 132.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.93 ms | on_target | 1.02 ms | 1.37 ms | 537.00 us | 72.00 us | 81.00 us | -20.00 us | 463.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 49 | 3.71 ms | mixed | 1.25 ms | 1.36 ms | 1.10 ms | -708.00 us | -150.00 us | -6.00 us | -101.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 3.76 ms | roi_bound | 998.00 us | 1.16 ms | 1.60 ms | -764.00 us | 102.00 us | 188.00 us | -603.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 161 | 3.34 ms | roi_bound | 980.00 us | 1.15 ms | 1.21 ms | -341.00 us | 120.00 us | 196.00 us | -206.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.22 ms | roi_bound | 982.00 us | 1.04 ms | 1.20 ms | -224.00 us | 118.00 us | 313.00 us | -204.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 3.85 ms | mixed | 988.00 us | 1.69 ms | 1.17 ms | -846.00 us | 112.00 us | -337.00 us | -170.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 3.49 ms | roi_bound | 1.05 ms | 1.31 ms | 1.13 ms | -493.00 us | 50.00 us | 41.00 us | -133.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 20 | 3.35 ms | roi_bound | 1.00 ms | 1.22 ms | 1.13 ms | -355.00 us | 95.00 us | 128.00 us | -127.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 13 | 3.22 ms | roi_bound | 1.04 ms | 1.06 ms | 1.12 ms | -219.00 us | 60.00 us | 287.00 us | -116.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 49 | 3.71 ms | mixed | 1.25 ms | 1.36 ms | 1.10 ms | -708.00 us | -150.00 us | -6.00 us | -101.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 117 | 3.31 ms | roi_bound | 1.00 ms | 1.23 ms | 1.08 ms | -313.00 us | 97.00 us | 122.00 us | -81.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 27 | 3.46 ms | mixed | 1.02 ms | 1.42 ms | 1.02 ms | -465.00 us | 81.00 us | -70.00 us | -24.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 160 | 3.19 ms | roi_bound | 989.00 us | 1.17 ms | 1.02 ms | -185.00 us | 111.00 us | 178.00 us | -23.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 150 | 3.02 ms | aggregate_under_stage_targets | 1.00 ms | 1.02 ms | 995.00 us | -15.00 us | 98.00 us | 334.00 us | 5.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 165 | 3.03 ms | aggregate_under_stage_targets | 984.00 us | 1.09 ms | 961.00 us | -33.00 us | 116.00 us | 264.00 us | 39.00 us | 4035 | 11 | 11 | 27423 | 4 | 2 | 15847 | 4556 | 10787 | 504 | 15028 | 11882 | 11882 | 0 | 0 | 591 | 521 |
| 116 | 3.20 ms | aggregate_under_stage_targets | 1.00 ms | 1.24 ms | 950.00 us | -198.00 us | 97.00 us | 106.00 us | 50.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 3.16 ms | aggregate_under_stage_targets | 995.00 us | 1.22 ms | 944.00 us | -163.00 us | 105.00 us | 127.00 us | 56.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 124 | 3.32 ms | ccl_bound | 998.00 us | 1.38 ms | 941.00 us | -320.00 us | 102.00 us | -29.00 us | 59.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.63 ms | mixed | 1.31 ms | 1.38 ms | 932.00 us | -627.00 us | -214.00 us | -31.00 us | 68.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 986.00 us | 1.13 ms | 927.00 us | -42.00 us | 114.00 us | 222.00 us | 73.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 130 | 3.02 ms | aggregate_under_stage_targets | 1.01 ms | 1.09 ms | 922.00 us | -23.00 us | 92.00 us | 258.00 us | 78.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 163 | 3.02 ms | aggregate_under_stage_targets | 994.00 us | 1.10 ms | 922.00 us | -20.00 us | 106.00 us | 246.00 us | 78.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.49 ms | roi_bound | 1.05 ms | 1.31 ms | 1.13 ms | -493.00 us | 50.00 us | 41.00 us | -133.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 3.76 ms | roi_bound | 998.00 us | 1.16 ms | 1.60 ms | -764.00 us | 102.00 us | 188.00 us | -603.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.31 ms | roi_bound | 1.00 ms | 1.23 ms | 1.08 ms | -313.00 us | 97.00 us | 122.00 us | -81.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.32 ms | ccl_bound | 998.00 us | 1.38 ms | 941.00 us | -320.00 us | 102.00 us | -29.00 us | 59.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 3.02 ms | aggregate_under_stage_targets | 1.01 ms | 1.09 ms | 922.00 us | -23.00 us | 92.00 us | 258.00 us | 78.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 3.12 ms | aggregate_under_stage_targets | 1.05 ms | 1.19 ms | 879.00 us | -117.00 us | 54.00 us | 159.00 us | 121.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.20 ms | aggregate_under_stage_targets | 1.00 ms | 1.24 ms | 950.00 us | -198.00 us | 97.00 us | 106.00 us | 50.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.34 ms | roi_bound | 980.00 us | 1.15 ms | 1.21 ms | -341.00 us | 120.00 us | 196.00 us | -206.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.82 ms | on_target | 998.00 us | 1.02 ms | 795.00 us | 181.00 us | 102.00 us | 325.00 us | 205.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.22 ms | roi_bound | 982.00 us | 1.04 ms | 1.20 ms | -224.00 us | 118.00 us | 313.00 us | -204.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.19 ms | roi_bound | 989.00 us | 1.17 ms | 1.02 ms | -185.00 us | 111.00 us | 178.00 us | -23.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.22 ms | roi_bound | 1.04 ms | 1.06 ms | 1.12 ms | -219.00 us | 60.00 us | 287.00 us | -116.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.04 ms | aggregate_under_stage_targets | 986.00 us | 1.13 ms | 927.00 us | -42.00 us | 114.00 us | 222.00 us | 73.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.35 ms | roi_bound | 1.00 ms | 1.22 ms | 1.13 ms | -355.00 us | 95.00 us | 128.00 us | -127.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.71 ms | mixed | 1.25 ms | 1.36 ms | 1.10 ms | -708.00 us | -150.00 us | -6.00 us | -101.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.85 ms | mixed | 988.00 us | 1.69 ms | 1.17 ms | -846.00 us | 112.00 us | -337.00 us | -170.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.89 ms | on_target | 982.00 us | 1.04 ms | 862.00 us | 112.00 us | 118.00 us | 307.00 us | 138.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 3.02 ms | aggregate_under_stage_targets | 1.00 ms | 1.02 ms | 995.00 us | -15.00 us | 98.00 us | 334.00 us | 5.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.81 ms | on_target | 999.00 us | 1.04 ms | 772.00 us | 187.00 us | 101.00 us | 309.00 us | 228.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.63 ms | mixed | 1.31 ms | 1.38 ms | 932.00 us | -627.00 us | -214.00 us | -31.00 us | 68.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.85 ms | mixed | 988.00 us | 1.69 ms | 1.17 ms | -846.00 us | 112.00 us | -337.00 us | -170.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.92 ms | on_target | 987.00 us | 1.52 ms | 409.00 us | 84.00 us | 113.00 us | -169.00 us | 591.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.30 ms | ccl_bound | 1.06 ms | 1.49 ms | 749.00 us | -299.00 us | 41.00 us | -140.00 us | 251.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 3.04 ms | ccl_bound | 1.02 ms | 1.53 ms | 486.00 us | -36.00 us | 77.00 us | -176.00 us | 514.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.08 ms | ccl_bound | 987.00 us | 1.47 ms | 621.00 us | -82.00 us | 113.00 us | -123.00 us | 379.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 3.01 ms | ccl_bound | 1.03 ms | 1.45 ms | 528.00 us | -13.00 us | 65.00 us | -99.00 us | 472.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.63 ms | mixed | 1.31 ms | 1.38 ms | 932.00 us | -627.00 us | -214.00 us | -31.00 us | 68.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.21 ms | ccl_bound | 1.06 ms | 1.43 ms | 720.00 us | -214.00 us | 37.00 us | -79.00 us | 280.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 2.96 ms | on_target | 990.00 us | 1.40 ms | 568.00 us | 39.00 us | 110.00 us | -52.00 us | 432.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.32 ms | ccl_bound | 998.00 us | 1.38 ms | 941.00 us | -320.00 us | 102.00 us | -29.00 us | 59.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.18 ms | aggregate_under_stage_targets | 1.01 ms | 1.34 ms | 827.00 us | -181.00 us | 88.00 us | 9.00 us | 173.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.75 ms | on_target | 1.01 ms | 1.41 ms | 330.00 us | 251.00 us | 90.00 us | -58.00 us | 670.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.94 ms | on_target | 1.02 ms | 1.35 ms | 569.00 us | 60.00 us | 83.00 us | -2.00 us | 431.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.98 ms | on_target | 993.00 us | 1.31 ms | 680.00 us | 19.00 us | 107.00 us | 42.00 us | 320.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.46 ms | mixed | 1.02 ms | 1.42 ms | 1.02 ms | -465.00 us | 81.00 us | -70.00 us | -24.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.12 ms | ccl_bound | 987.00 us | 1.39 ms | 743.00 us | -119.00 us | 113.00 us | -38.00 us | 257.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.10 ms | aggregate_under_stage_targets | 995.00 us | 1.29 ms | 814.00 us | -102.00 us | 105.00 us | 58.00 us | 186.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 3.00 ms | on_target | 1.03 ms | 1.33 ms | 634.00 us | 2.00 us | 73.00 us | 15.00 us | 366.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.03 ms | ccl_bound | 998.00 us | 1.41 ms | 620.00 us | -26.00 us | 102.00 us | -57.00 us | 380.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.93 ms | on_target | 1.02 ms | 1.37 ms | 537.00 us | 72.00 us | 81.00 us | -20.00 us | 463.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.85 ms | mixed | 988.00 us | 1.69 ms | 1.17 ms | -846.00 us | 112.00 us | -337.00 us | -170.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 2.92 ms | on_target | 987.00 us | 1.52 ms | 409.00 us | 84.00 us | 113.00 us | -169.00 us | 591.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.30 ms | ccl_bound | 1.06 ms | 1.49 ms | 749.00 us | -299.00 us | 41.00 us | -140.00 us | 251.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.08 ms | ccl_bound | 987.00 us | 1.47 ms | 621.00 us | -82.00 us | 113.00 us | -123.00 us | 379.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 3.04 ms | ccl_bound | 1.02 ms | 1.53 ms | 486.00 us | -36.00 us | 77.00 us | -176.00 us | 514.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 3.01 ms | ccl_bound | 1.03 ms | 1.45 ms | 528.00 us | -13.00 us | 65.00 us | -99.00 us | 472.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.21 ms | ccl_bound | 1.06 ms | 1.43 ms | 720.00 us | -214.00 us | 37.00 us | -79.00 us | 280.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.46 ms | mixed | 1.02 ms | 1.42 ms | 1.02 ms | -465.00 us | 81.00 us | -70.00 us | -24.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.03 ms | ccl_bound | 998.00 us | 1.41 ms | 620.00 us | -26.00 us | 102.00 us | -57.00 us | 380.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.75 ms | on_target | 1.01 ms | 1.41 ms | 330.00 us | 251.00 us | 90.00 us | -58.00 us | 670.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.12 ms | ccl_bound | 987.00 us | 1.39 ms | 743.00 us | -119.00 us | 113.00 us | -38.00 us | 257.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.26 ms | ccl_bound | 1.02 ms | 1.37 ms | 868.00 us | -261.00 us | 80.00 us | -22.00 us | 132.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.93 ms | on_target | 1.02 ms | 1.37 ms | 537.00 us | 72.00 us | 81.00 us | -20.00 us | 463.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 2.96 ms | on_target | 990.00 us | 1.40 ms | 568.00 us | 39.00 us | 110.00 us | -52.00 us | 432.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.32 ms | ccl_bound | 998.00 us | 1.38 ms | 941.00 us | -320.00 us | 102.00 us | -29.00 us | 59.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.63 ms | mixed | 1.31 ms | 1.38 ms | 932.00 us | -627.00 us | -214.00 us | -31.00 us | 68.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.94 ms | on_target | 1.02 ms | 1.35 ms | 569.00 us | 60.00 us | 83.00 us | -2.00 us | 431.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.85 ms | on_target | 1.00 ms | 1.32 ms | 524.00 us | 148.00 us | 95.00 us | 28.00 us | 476.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 3.00 ms | on_target | 1.03 ms | 1.33 ms | 634.00 us | 2.00 us | 73.00 us | 15.00 us | 366.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 3.17 ms | aggregate_under_stage_targets | 1.08 ms | 1.35 ms | 748.00 us | -170.00 us | 24.00 us | 4.00 us | 252.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

