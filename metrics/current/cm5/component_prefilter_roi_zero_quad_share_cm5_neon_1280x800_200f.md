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
| estimated_total | 2.84 ms | 2.77 ms | 3.36 ms | 9.06 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 1.07 ms | 993.04 us | 1.18 ms | 7.14 ms |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 1.15 ms | 1.14 ms | 1.40 ms | 1.70 ms |
| run_length_ccl_scan | 1.12 ms | 1.11 ms | 1.36 ms | 1.65 ms |
| run_length_ccl_finalize | 27.24 us | 26.72 us | 36.33 us | 71.48 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 27.24 us | 26.72 us | 36.33 us | 71.48 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 622.26 us | 598.83 us | 1.09 ms | 1.64 ms |
| roi_decode | 10.60 us | 9.70 us | 21.93 us | 36.59 us |
| roi_prefilter_candidate_decode_total | 633.26 us | 603.63 us | 1.10 ms | 1.65 ms |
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
| > 3.00 ms | 43 |
| > 3.50 ms | 4 |
| > 4.00 ms | 2 |
| real max | 9.06 ms |
| diagnostic max without single slowest frame | 7.89 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 6 |
| ccl_bound | 8 |
| roi_bound | 10 |
| mixed | 4 |
| aggregate_under_stage_targets | 15 |
| total | 43 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 6 |
| ccl | 8 |
| roi | 10 |
| mask+ccl | 1 |
| mask+roi | 1 |
| ccl+roi | 2 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 15 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 39 | 9.06 ms | 7.14 ms | 1.50 ms | 412.00 us | 23520 | 32.49% | 65.14% | 2.36% | 6 | 11430 | 6 | 11430 | 2750 | 7041 |
| ccl | 38 | 3.92 ms | 1.01 ms | 1.70 ms | 1.21 ms | 25644 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 7905 |
| roi | 3 | 7.89 ms | 5.06 ms | 1.19 ms | 1.64 ms | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 39 | 9.06 ms | 1.50 ms | 412.00 us | 23520 | 7642 | 15321 | 557 | 32.49% | 65.14% | 2.36% | 6 | 11430 | 6 | 11430 | 2750 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | 1.70 ms | 1.21 ms | 25644 | 8456 | 16653 | 535 | 32.97% | 64.93% | 2.08% | 13 | 30351 | 13 | 30351 | 3306 | 2 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 7.89 ms | 1.19 ms | 1.64 ms | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 10 | 3.30 ms | 980.00 us | 1.11 ms | 1.21 ms | 9 | 24033 | 9 | 24033 | 6804 | 2 | 3236 | 17833 | 21.49% | 75.38% | 3.11% |
| 157 | 3.36 ms | 1.02 ms | 1.14 ms | 1.20 ms | 12 | 34474 | 12 | 34474 | 11520 | 5 | 4482 | 16723 | 29.73% | 67.46% | 2.79% |
| 161 | 3.34 ms | 994.00 us | 1.15 ms | 1.20 ms | 10 | 39430 | 10 | 39430 | 19153 | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 3.27 ms | 1.05 ms | 1.04 ms | 1.19 ms | 12 | 38466 | 12 | 38466 | 7176 | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 13 | 3.15 ms | 1.01 ms | 1.05 ms | 1.09 ms | 9 | 35425 | 9 | 35425 | 11934 | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 1.64 ms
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
- roi_time: 1.64 ms
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 391.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 23.87% | 31.60% |
| 2 | 354.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 21.61% | 25.59% |
| 3 | 113.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.89% | 7.12% |
| 4 | 89.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.43% | 5.47% |
| 5 | 85.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.18% | 5.21% |
| 6 | 63.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.84% | 4.01% |
| 7 | 60.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.66% | 4.05% |
| 8 | 58.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.54% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 71.33 ms | 81.59% | 367 | 16.09 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 87.42 ms | 64.00 us | 28 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 9.88 ms | 63.12% | 72 | 5.77 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 15.65 ms | 116.00 us | 20 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 2.31 ms | 71.26% | 2 | 930.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 3.24 ms | 404.00 us | 15 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 493.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.59% | 0.59% |
| 2 | 439.00 us | 1680 | 478 | 28.45% | 127 | 484 | 2 | 33 | 0.52% | 1.11% |
| 3 | 424.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 1.62% |
| 4 | 413.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.49% | 2.11% |
| 5 | 391.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.46% | 2.58% |
| 6 | 354.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.42% | 3.01% |
| 7 | 352.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.42% | 3.43% |
| 8 | 340.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.40% | 3.83% |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2784 |


## Aggregate Under-Stage-Target Frames

| Frame | Total | Over By | Mask | CCL | ROI | Mask Slack | CCL Slack | ROI Slack | Runs | ROIs | ROI Area |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 124 | 3.25 ms | 255.00 us | 987.00 us | 1.34 ms | 926.00 us | 113.00 us | 9.00 us | 74.00 us | 20882 | 8 | 44015 |
| 112 | 3.25 ms | 248.00 us | 979.00 us | 1.29 ms | 976.00 us | 121.00 us | 57.00 us | 24.00 us | 19952 | 5 | 22176 |
| 169 | 3.25 ms | 247.00 us | 980.00 us | 1.34 ms | 926.00 us | 120.00 us | 9.00 us | 74.00 us | 20835 | 12 | 29067 |
| 116 | 3.17 ms | 172.00 us | 985.00 us | 1.24 ms | 946.00 us | 115.00 us | 110.00 us | 54.00 us | 18987 | 6 | 40701 |
| 153 | 3.13 ms | 133.00 us | 978.00 us | 1.22 ms | 930.00 us | 122.00 us | 126.00 us | 70.00 us | 18634 | 11 | 28666 |
| 168 | 3.12 ms | 118.00 us | 991.00 us | 1.31 ms | 819.00 us | 109.00 us | 42.00 us | 181.00 us | 20310 | 10 | 25278 |
| 155 | 3.09 ms | 87.00 us | 1.02 ms | 1.23 ms | 843.00 us | 84.00 us | 123.00 us | 157.00 us | 18632 | 10 | 27279 |
| 45 | 3.08 ms | 79.00 us | 987.00 us | 1.25 ms | 836.00 us | 113.00 us | 96.00 us | 164.00 us | 19890 | 11 | 24303 |
| 56 | 3.08 ms | 78.00 us | 1.04 ms | 1.30 ms | 743.00 us | 64.00 us | 53.00 us | 257.00 us | 19243 | 10 | 20519 |
| 171 | 3.05 ms | 50.00 us | 982.00 us | 1.27 ms | 798.00 us | 118.00 us | 80.00 us | 202.00 us | 19474 | 9 | 23900 |
| 163 | 3.04 ms | 38.00 us | 1.02 ms | 1.10 ms | 915.00 us | 78.00 us | 250.00 us | 85.00 us | 16354 | 10 | 28709 |
| 167 | 3.02 ms | 24.00 us | 992.00 us | 1.21 ms | 825.00 us | 108.00 us | 143.00 us | 175.00 us | 18612 | 11 | 23963 |


## Required Reduction Summary

| Metric | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| total_over_3ms_us | 3 | 450.88 | 6059 |
| mask_excess_over_stage_target_us | 0 | 270.21 | 6042 |
| ccl_excess_over_stage_target_us | 0 | 27.60 | 352 |
| roi_excess_over_stage_target_us | 0 | 53.86 | 638 |

| Best Single Stage To Reduce | Frames Over 3 ms |
| --- | ---: |
| mask | 14 |
| ccl | 16 |
| roi | 13 |


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 39 | 9.06 ms | mixed | 7.14 ms | 1.50 ms | 412.00 us | -6.06 ms | -6.04 ms | -154.00 us | 588.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 3 | 7.89 ms | mixed | 5.06 ms | 1.19 ms | 1.64 ms | -4.89 ms | -3.96 ms | 164.00 us | -638.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 38 | 3.92 ms | mixed | 1.01 ms | 1.70 ms | 1.21 ms | -925.00 us | 91.00 us | -352.00 us | -212.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 20 | 3.58 ms | roi_bound | 1.00 ms | 1.30 ms | 1.27 ms | -578.00 us | 98.00 us | 47.00 us | -272.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 121 | 3.44 ms | roi_bound | 998.00 us | 1.32 ms | 1.12 ms | -442.00 us | 102.00 us | 29.00 us | -122.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 27 | 3.42 ms | mixed | 987.00 us | 1.41 ms | 1.02 ms | -420.00 us | 113.00 us | -60.00 us | -22.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 117 | 3.41 ms | roi_bound | 1.00 ms | 1.29 ms | 1.12 ms | -410.00 us | 97.00 us | 60.00 us | -116.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 157 | 3.36 ms | roi_bound | 1.02 ms | 1.14 ms | 1.20 ms | -362.00 us | 81.00 us | 207.00 us | -199.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 159 | 3.36 ms | mask_bound | 1.35 ms | 1.16 ms | 853.00 us | -361.00 us | -247.00 us | 191.00 us | 147.00 us | 4643 | 12 | 12 | 26828 | 5 | 0 | 17262 | 5303 | 11355 | 604 | 16456 | 12680 | 12680 | 0 | 0 | 721 | 660 |
| 119 | 3.36 ms | mask_bound | 1.47 ms | 1.31 ms | 577.00 us | -358.00 us | -368.00 us | 38.00 us | 423.00 us | 5449 | 7 | 7 | 18711 | 2 | 0 | 19623 | 6055 | 12995 | 573 | 18787 | 14233 | 14233 | 0 | 0 | 665 | 606 |
| 161 | 3.34 ms | roi_bound | 994.00 us | 1.15 ms | 1.20 ms | -344.00 us | 106.00 us | 196.00 us | -195.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 49 | 3.32 ms | roi_bound | 979.00 us | 1.30 ms | 1.04 ms | -319.00 us | 121.00 us | 47.00 us | -36.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 10 | 3.30 ms | roi_bound | 980.00 us | 1.11 ms | 1.21 ms | -300.00 us | 120.00 us | 239.00 us | -208.00 us | 3236 | 9 | 9 | 24033 | 2 | 0 | 17833 | 3834 | 13444 | 555 | 17012 | 14665 | 14665 | 0 | 0 | 666 | 598 |
| 199 | 3.27 ms | roi_bound | 1.05 ms | 1.04 ms | 1.19 ms | -274.00 us | 54.00 us | 308.00 us | -186.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 987.00 us | 1.34 ms | 926.00 us | -255.00 us | 113.00 us | 9.00 us | 74.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 112 | 3.25 ms | aggregate_under_stage_targets | 979.00 us | 1.29 ms | 976.00 us | -248.00 us | 121.00 us | 57.00 us | 24.00 us | 5611 | 5 | 5 | 22176 | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 113 | 3.25 ms | mask_bound | 1.24 ms | 1.28 ms | 729.00 us | -248.00 us | -142.00 us | 74.00 us | 271.00 us | 5440 | 8 | 8 | 23637 | 3 | 1 | 19526 | 5999 | 13027 | 500 | 18698 | 14124 | 14124 | 0 | 0 | 597 | 559 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 980.00 us | 1.34 ms | 926.00 us | -247.00 us | 120.00 us | 9.00 us | 74.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 22 | 3.23 ms | mask_bound | 1.52 ms | 1.12 ms | 588.00 us | -228.00 us | -417.00 us | 227.00 us | 412.00 us | 3582 | 7 | 7 | 16498 | 0 | 0 | 17497 | 4163 | 12820 | 514 | 16695 | 13967 | 13967 | 0 | 0 | 633 | 581 |
| 28 | 3.22 ms | ccl_bound | 984.00 us | 1.47 ms | 766.00 us | -223.00 us | 116.00 us | -121.00 us | 234.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 39 | 9.06 ms | mixed | 7.14 ms | 1.50 ms | 412.00 us | -6.06 ms | -6.04 ms | -154.00 us | 588.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 3 | 7.89 ms | mixed | 5.06 ms | 1.19 ms | 1.64 ms | -4.89 ms | -3.96 ms | 164.00 us | -638.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 22 | 3.23 ms | mask_bound | 1.52 ms | 1.12 ms | 588.00 us | -228.00 us | -417.00 us | 227.00 us | 412.00 us | 3582 | 7 | 7 | 16498 | 0 | 0 | 17497 | 4163 | 12820 | 514 | 16695 | 13967 | 13967 | 0 | 0 | 633 | 581 |
| 119 | 3.36 ms | mask_bound | 1.47 ms | 1.31 ms | 577.00 us | -358.00 us | -368.00 us | 38.00 us | 423.00 us | 5449 | 7 | 7 | 18711 | 2 | 0 | 19623 | 6055 | 12995 | 573 | 18787 | 14233 | 14233 | 0 | 0 | 665 | 606 |
| 139 | 3.02 ms | mask_bound | 1.39 ms | 1.27 ms | 367.00 us | -23.00 us | -289.00 us | 84.00 us | 633.00 us | 5458 | 5 | 5 | 13406 | 3 | 1 | 18738 | 5967 | 12264 | 507 | 17936 | 13340 | 13340 | 0 | 0 | 569 | 509 |
| 159 | 3.36 ms | mask_bound | 1.35 ms | 1.16 ms | 853.00 us | -361.00 us | -247.00 us | 191.00 us | 147.00 us | 4643 | 12 | 12 | 26828 | 5 | 0 | 17262 | 5303 | 11355 | 604 | 16456 | 12680 | 12680 | 0 | 0 | 721 | 660 |
| 0 | 3.22 ms | mask_bound | 1.25 ms | 1.20 ms | 772.00 us | -222.00 us | -151.00 us | 152.00 us | 228.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 113 | 3.25 ms | mask_bound | 1.24 ms | 1.28 ms | 729.00 us | -248.00 us | -142.00 us | 74.00 us | 271.00 us | 5440 | 8 | 8 | 23637 | 3 | 1 | 19526 | 5999 | 13027 | 500 | 18698 | 14124 | 14124 | 0 | 0 | 597 | 559 |
| 78 | 2.80 ms | on_target | 1.22 ms | 1.08 ms | 503.00 us | 197.00 us | -117.00 us | 269.00 us | 497.00 us | 3990 | 7 | 7 | 16200 | 2 | 1 | 15185 | 4407 | 10383 | 395 | 14372 | 11246 | 11246 | 0 | 0 | 468 | 417 |
| 81 | 2.72 ms | on_target | 1.18 ms | 1.10 ms | 432.00 us | 284.00 us | -82.00 us | 249.00 us | 568.00 us | 4707 | 6 | 6 | 13233 | 2 | 2 | 16405 | 5176 | 10809 | 420 | 15591 | 11741 | 11741 | 0 | 0 | 512 | 469 |
| 26 | 2.81 ms | on_target | 1.16 ms | 1.25 ms | 403.00 us | 186.00 us | -59.00 us | 99.00 us | 597.00 us | 4563 | 5 | 5 | 11035 | 1 | 0 | 19289 | 5125 | 13663 | 501 | 18460 | 14776 | 14776 | 0 | 0 | 612 | 562 |
| 58 | 2.74 ms | on_target | 1.12 ms | 1.19 ms | 425.00 us | 262.00 us | -23.00 us | 162.00 us | 575.00 us | 4394 | 6 | 6 | 11564 | 2 | 1 | 17710 | 4902 | 12327 | 481 | 16913 | 13370 | 13370 | 0 | 0 | 562 | 508 |
| 176 | 2.91 ms | on_target | 1.11 ms | 1.04 ms | 760.00 us | 87.00 us | -9.00 us | 306.00 us | 240.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 21 | 2.96 ms | on_target | 1.07 ms | 1.16 ms | 730.00 us | 37.00 us | 27.00 us | 191.00 us | 270.00 us | 3923 | 9 | 9 | 20225 | 1 | 0 | 18320 | 4481 | 13335 | 504 | 17511 | 14438 | 14438 | 0 | 0 | 599 | 558 |
| 141 | 2.50 ms | on_target | 1.07 ms | 1.16 ms | 261.00 us | 502.00 us | 27.00 us | 187.00 us | 739.00 us | 4923 | 3 | 3 | 10019 | 2 | 2 | 17183 | 5419 | 11274 | 490 | 16391 | 12326 | 12326 | 0 | 0 | 562 | 496 |
| 98 | 2.43 ms | on_target | 1.07 ms | 948.00 us | 409.00 us | 570.00 us | 28.00 us | 402.00 us | 591.00 us | 3295 | 6 | 6 | 14131 | 2 | 2 | 13814 | 3707 | 9708 | 399 | 12999 | 10563 | 10563 | 0 | 0 | 456 | 412 |
| 197 | 2.92 ms | on_target | 1.07 ms | 1.07 ms | 782.00 us | 83.00 us | 34.00 us | 281.00 us | 218.00 us | 3736 | 9 | 9 | 27510 | 2 | 1 | 16301 | 4261 | 11526 | 514 | 15470 | 12653 | 12653 | 0 | 0 | 613 | 525 |
| 23 | 2.71 ms | on_target | 1.05 ms | 1.11 ms | 539.00 us | 295.00 us | 47.00 us | 238.00 us | 461.00 us | 3466 | 8 | 8 | 14866 | 0 | 0 | 17400 | 4059 | 12826 | 515 | 16577 | 13980 | 13980 | 0 | 0 | 639 | 593 |
| 40 | 3.01 ms | ccl_bound | 1.05 ms | 1.40 ms | 569.00 us | -11.00 us | 54.00 us | -46.00 us | 431.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 199 | 3.27 ms | roi_bound | 1.05 ms | 1.04 ms | 1.19 ms | -274.00 us | 54.00 us | 308.00 us | -186.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.01 ms | 1.70 ms | 1.21 ms | -925.00 us | 91.00 us | -352.00 us | -212.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 9.06 ms | mixed | 7.14 ms | 1.50 ms | 412.00 us | -6.06 ms | -6.04 ms | -154.00 us | 588.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 37 | 3.10 ms | ccl_bound | 978.00 us | 1.50 ms | 625.00 us | -99.00 us | 122.00 us | -145.00 us | 375.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 28 | 3.22 ms | ccl_bound | 984.00 us | 1.47 ms | 766.00 us | -223.00 us | 116.00 us | -121.00 us | 234.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 31 | 3.03 ms | ccl_bound | 1.00 ms | 1.47 ms | 559.00 us | -27.00 us | 100.00 us | -117.00 us | 441.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 2.95 ms | on_target | 986.00 us | 1.44 ms | 531.00 us | 47.00 us | 114.00 us | -86.00 us | 469.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 27 | 3.42 ms | mixed | 987.00 us | 1.41 ms | 1.02 ms | -420.00 us | 113.00 us | -60.00 us | -22.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 30 | 3.09 ms | ccl_bound | 990.00 us | 1.41 ms | 688.00 us | -86.00 us | 110.00 us | -58.00 us | 312.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 35 | 3.00 ms | ccl_bound | 983.00 us | 1.41 ms | 613.00 us | -3.00 us | 117.00 us | -56.00 us | 387.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 36 | 3.12 ms | ccl_bound | 981.00 us | 1.40 ms | 746.00 us | -125.00 us | 119.00 us | -47.00 us | 254.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 40 | 3.01 ms | ccl_bound | 1.05 ms | 1.40 ms | 569.00 us | -11.00 us | 54.00 us | -46.00 us | 431.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 32 | 2.72 ms | on_target | 1.01 ms | 1.39 ms | 317.00 us | 279.00 us | 87.00 us | -40.00 us | 683.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 34 | 3.14 ms | ccl_bound | 981.00 us | 1.38 ms | 781.00 us | -144.00 us | 119.00 us | -31.00 us | 219.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.89 ms | on_target | 985.00 us | 1.38 ms | 527.00 us | 112.00 us | 115.00 us | -25.00 us | 473.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 120 | 2.94 ms | on_target | 1.00 ms | 1.35 ms | 594.00 us | 55.00 us | 97.00 us | 4.00 us | 406.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 118 | 2.70 ms | on_target | 1.03 ms | 1.34 ms | 326.00 us | 297.00 us | 68.00 us | 5.00 us | 674.00 us | 5604 | 4 | 4 | 10818 | 1 | 1 | 20165 | 6203 | 13381 | 581 | 19335 | 14619 | 14619 | 0 | 0 | 657 | 599 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 987.00 us | 1.34 ms | 926.00 us | -255.00 us | 113.00 us | 9.00 us | 74.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 980.00 us | 1.34 ms | 926.00 us | -247.00 us | 120.00 us | 9.00 us | 74.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.90 ms | on_target | 991.00 us | 1.33 ms | 576.00 us | 100.00 us | 109.00 us | 18.00 us | 424.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 121 | 3.44 ms | roi_bound | 998.00 us | 1.32 ms | 1.12 ms | -442.00 us | 102.00 us | 29.00 us | -122.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 7.89 ms | mixed | 5.06 ms | 1.19 ms | 1.64 ms | -4.89 ms | -3.96 ms | 164.00 us | -638.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 20 | 3.58 ms | roi_bound | 1.00 ms | 1.30 ms | 1.27 ms | -578.00 us | 98.00 us | 47.00 us | -272.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 38 | 3.92 ms | mixed | 1.01 ms | 1.70 ms | 1.21 ms | -925.00 us | 91.00 us | -352.00 us | -212.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 10 | 3.30 ms | roi_bound | 980.00 us | 1.11 ms | 1.21 ms | -300.00 us | 120.00 us | 239.00 us | -208.00 us | 3236 | 9 | 9 | 24033 | 2 | 0 | 17833 | 3834 | 13444 | 555 | 17012 | 14665 | 14665 | 0 | 0 | 666 | 598 |
| 157 | 3.36 ms | roi_bound | 1.02 ms | 1.14 ms | 1.20 ms | -362.00 us | 81.00 us | 207.00 us | -199.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 161 | 3.34 ms | roi_bound | 994.00 us | 1.15 ms | 1.20 ms | -344.00 us | 106.00 us | 196.00 us | -195.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 3.27 ms | roi_bound | 1.05 ms | 1.04 ms | 1.19 ms | -274.00 us | 54.00 us | 308.00 us | -186.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 121 | 3.44 ms | roi_bound | 998.00 us | 1.32 ms | 1.12 ms | -442.00 us | 102.00 us | 29.00 us | -122.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 117 | 3.41 ms | roi_bound | 1.00 ms | 1.29 ms | 1.12 ms | -410.00 us | 97.00 us | 60.00 us | -116.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 13 | 3.15 ms | roi_bound | 1.01 ms | 1.05 ms | 1.09 ms | -148.00 us | 90.00 us | 299.00 us | -86.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 49 | 3.32 ms | roi_bound | 979.00 us | 1.30 ms | 1.04 ms | -319.00 us | 121.00 us | 47.00 us | -36.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 160 | 3.20 ms | roi_bound | 1.01 ms | 1.17 ms | 1.02 ms | -202.00 us | 94.00 us | 179.00 us | -24.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 27 | 3.42 ms | mixed | 987.00 us | 1.41 ms | 1.02 ms | -420.00 us | 113.00 us | -60.00 us | -22.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 112 | 3.25 ms | aggregate_under_stage_targets | 979.00 us | 1.29 ms | 976.00 us | -248.00 us | 121.00 us | 57.00 us | 24.00 us | 5611 | 5 | 5 | 22176 | 2 | 1 | 19952 | 6148 | 13311 | 493 | 19121 | 14377 | 14377 | 0 | 0 | 573 | 537 |
| 150 | 2.95 ms | on_target | 983.00 us | 1.00 ms | 957.00 us | 54.00 us | 117.00 us | 346.00 us | 43.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 116 | 3.17 ms | aggregate_under_stage_targets | 985.00 us | 1.24 ms | 946.00 us | -172.00 us | 115.00 us | 110.00 us | 54.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 153 | 3.13 ms | aggregate_under_stage_targets | 978.00 us | 1.22 ms | 930.00 us | -133.00 us | 122.00 us | 126.00 us | 70.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 987.00 us | 1.34 ms | 926.00 us | -255.00 us | 113.00 us | 9.00 us | 74.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 980.00 us | 1.34 ms | 926.00 us | -247.00 us | 120.00 us | 9.00 us | 74.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 163 | 3.04 ms | aggregate_under_stage_targets | 1.02 ms | 1.10 ms | 915.00 us | -38.00 us | 78.00 us | 250.00 us | 85.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 | 4946 | 10870 | 538 | 15516 | 12038 | 12038 | 0 | 0 | 630 | 564 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 3.44 ms | roi_bound | 998.00 us | 1.32 ms | 1.12 ms | -442.00 us | 102.00 us | 29.00 us | -122.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 7.89 ms | mixed | 5.06 ms | 1.19 ms | 1.64 ms | -4.89 ms | -3.96 ms | 164.00 us | -638.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 3.41 ms | roi_bound | 1.00 ms | 1.29 ms | 1.12 ms | -410.00 us | 97.00 us | 60.00 us | -116.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 987.00 us | 1.34 ms | 926.00 us | -255.00 us | 113.00 us | 9.00 us | 74.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 2.96 ms | on_target | 985.00 us | 1.07 ms | 902.00 us | 44.00 us | 115.00 us | 282.00 us | 98.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 2.97 ms | on_target | 999.00 us | 1.15 ms | 823.00 us | 30.00 us | 101.00 us | 204.00 us | 177.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 3.17 ms | aggregate_under_stage_targets | 985.00 us | 1.24 ms | 946.00 us | -172.00 us | 115.00 us | 110.00 us | 54.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 3.34 ms | roi_bound | 994.00 us | 1.15 ms | 1.20 ms | -344.00 us | 106.00 us | 196.00 us | -195.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 2.79 ms | on_target | 983.00 us | 1.04 ms | 769.00 us | 211.00 us | 117.00 us | 314.00 us | 231.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 3.27 ms | roi_bound | 1.05 ms | 1.04 ms | 1.19 ms | -274.00 us | 54.00 us | 308.00 us | -186.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 3.20 ms | roi_bound | 1.01 ms | 1.17 ms | 1.02 ms | -202.00 us | 94.00 us | 179.00 us | -24.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 3.15 ms | roi_bound | 1.01 ms | 1.05 ms | 1.09 ms | -148.00 us | 90.00 us | 299.00 us | -86.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 3.36 ms | roi_bound | 1.02 ms | 1.14 ms | 1.20 ms | -362.00 us | 81.00 us | 207.00 us | -199.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 3.58 ms | roi_bound | 1.00 ms | 1.30 ms | 1.27 ms | -578.00 us | 98.00 us | 47.00 us | -272.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 3.32 ms | roi_bound | 979.00 us | 1.30 ms | 1.04 ms | -319.00 us | 121.00 us | 47.00 us | -36.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 3.92 ms | mixed | 1.01 ms | 1.70 ms | 1.21 ms | -925.00 us | 91.00 us | -352.00 us | -212.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 2.91 ms | on_target | 998.00 us | 1.06 ms | 853.00 us | 87.00 us | 102.00 us | 289.00 us | 147.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 2.95 ms | on_target | 983.00 us | 1.00 ms | 957.00 us | 54.00 us | 117.00 us | 346.00 us | 43.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 2.91 ms | on_target | 1.11 ms | 1.04 ms | 760.00 us | 87.00 us | -9.00 us | 306.00 us | 240.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 980.00 us | 1.34 ms | 926.00 us | -247.00 us | 120.00 us | 9.00 us | 74.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.01 ms | 1.70 ms | 1.21 ms | -925.00 us | 91.00 us | -352.00 us | -212.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 9.06 ms | mixed | 7.14 ms | 1.50 ms | 412.00 us | -6.06 ms | -6.04 ms | -154.00 us | 588.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.22 ms | ccl_bound | 984.00 us | 1.47 ms | 766.00 us | -223.00 us | 116.00 us | -121.00 us | 234.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 2.95 ms | on_target | 986.00 us | 1.44 ms | 531.00 us | 47.00 us | 114.00 us | -86.00 us | 469.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 3.10 ms | ccl_bound | 978.00 us | 1.50 ms | 625.00 us | -99.00 us | 122.00 us | -145.00 us | 375.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 3.03 ms | ccl_bound | 1.00 ms | 1.47 ms | 559.00 us | -27.00 us | 100.00 us | -117.00 us | 441.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 980.00 us | 1.34 ms | 926.00 us | -247.00 us | 120.00 us | 9.00 us | 74.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 3.09 ms | ccl_bound | 990.00 us | 1.41 ms | 688.00 us | -86.00 us | 110.00 us | -58.00 us | 312.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 3.01 ms | ccl_bound | 1.05 ms | 1.40 ms | 569.00 us | -11.00 us | 54.00 us | -46.00 us | 431.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 987.00 us | 1.34 ms | 926.00 us | -255.00 us | 113.00 us | 9.00 us | 74.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 3.12 ms | aggregate_under_stage_targets | 991.00 us | 1.31 ms | 819.00 us | -118.00 us | 109.00 us | 42.00 us | 181.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 2.72 ms | on_target | 1.01 ms | 1.39 ms | 317.00 us | 279.00 us | 87.00 us | -40.00 us | 683.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 2.90 ms | on_target | 991.00 us | 1.33 ms | 576.00 us | 100.00 us | 109.00 us | 18.00 us | 424.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 2.88 ms | on_target | 987.00 us | 1.29 ms | 603.00 us | 116.00 us | 113.00 us | 57.00 us | 397.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 3.42 ms | mixed | 987.00 us | 1.41 ms | 1.02 ms | -420.00 us | 113.00 us | -60.00 us | -22.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 3.12 ms | ccl_bound | 981.00 us | 1.40 ms | 746.00 us | -125.00 us | 119.00 us | -47.00 us | 254.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 3.05 ms | aggregate_under_stage_targets | 982.00 us | 1.27 ms | 798.00 us | -50.00 us | 118.00 us | 80.00 us | 202.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 2.94 ms | on_target | 1.00 ms | 1.35 ms | 594.00 us | 55.00 us | 97.00 us | 4.00 us | 406.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 3.00 ms | ccl_bound | 983.00 us | 1.41 ms | 613.00 us | -3.00 us | 117.00 us | -56.00 us | 387.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 2.89 ms | on_target | 985.00 us | 1.38 ms | 527.00 us | 112.00 us | 115.00 us | -25.00 us | 473.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 3.92 ms | mixed | 1.01 ms | 1.70 ms | 1.21 ms | -925.00 us | 91.00 us | -352.00 us | -212.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 9.06 ms | mixed | 7.14 ms | 1.50 ms | 412.00 us | -6.06 ms | -6.04 ms | -154.00 us | 588.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 3.22 ms | ccl_bound | 984.00 us | 1.47 ms | 766.00 us | -223.00 us | 116.00 us | -121.00 us | 234.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 3.10 ms | ccl_bound | 978.00 us | 1.50 ms | 625.00 us | -99.00 us | 122.00 us | -145.00 us | 375.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 2.95 ms | on_target | 986.00 us | 1.44 ms | 531.00 us | 47.00 us | 114.00 us | -86.00 us | 469.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 3.03 ms | ccl_bound | 1.00 ms | 1.47 ms | 559.00 us | -27.00 us | 100.00 us | -117.00 us | 441.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 3.09 ms | ccl_bound | 990.00 us | 1.41 ms | 688.00 us | -86.00 us | 110.00 us | -58.00 us | 312.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 3.42 ms | mixed | 987.00 us | 1.41 ms | 1.02 ms | -420.00 us | 113.00 us | -60.00 us | -22.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 3.00 ms | ccl_bound | 983.00 us | 1.41 ms | 613.00 us | -3.00 us | 117.00 us | -56.00 us | 387.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 2.72 ms | on_target | 1.01 ms | 1.39 ms | 317.00 us | 279.00 us | 87.00 us | -40.00 us | 683.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 3.12 ms | ccl_bound | 981.00 us | 1.40 ms | 746.00 us | -125.00 us | 119.00 us | -47.00 us | 254.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 3.14 ms | ccl_bound | 981.00 us | 1.38 ms | 781.00 us | -144.00 us | 119.00 us | -31.00 us | 219.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 2.89 ms | on_target | 985.00 us | 1.38 ms | 527.00 us | 112.00 us | 115.00 us | -25.00 us | 473.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 3.01 ms | ccl_bound | 1.05 ms | 1.40 ms | 569.00 us | -11.00 us | 54.00 us | -46.00 us | 431.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 3.25 ms | aggregate_under_stage_targets | 987.00 us | 1.34 ms | 926.00 us | -255.00 us | 113.00 us | 9.00 us | 74.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 3.25 ms | aggregate_under_stage_targets | 980.00 us | 1.34 ms | 926.00 us | -247.00 us | 120.00 us | 9.00 us | 74.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 2.90 ms | on_target | 991.00 us | 1.33 ms | 576.00 us | 100.00 us | 109.00 us | 18.00 us | 424.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 2.79 ms | on_target | 982.00 us | 1.32 ms | 486.00 us | 212.00 us | 118.00 us | 32.00 us | 514.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 2.94 ms | on_target | 1.00 ms | 1.35 ms | 594.00 us | 55.00 us | 97.00 us | 4.00 us | 406.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 2.90 ms | on_target | 1.02 ms | 1.30 ms | 587.00 us | 97.00 us | 83.00 us | 52.00 us | 413.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

