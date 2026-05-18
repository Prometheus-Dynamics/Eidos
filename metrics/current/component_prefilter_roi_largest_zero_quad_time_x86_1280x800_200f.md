# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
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
| estimated_total | 916.48 us | 906.27 us | 1.16 ms | 1.42 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 255.72 us | 247.41 us | 305.00 us | 604.75 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 404.84 us | 394.08 us | 517.79 us | 649.63 us |
| run_length_ccl_scan | 389.88 us | 380.05 us | 496.59 us | 621.95 us |
| run_length_ccl_finalize | 14.61 us | 14.18 us | 20.20 us | 27.30 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 14.61 us | 14.18 us | 20.20 us | 27.30 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 255.92 us | 246.18 us | 443.21 us | 659.27 us |
| roi_decode | 3.67 us | 3.30 us | 7.05 us | 10.14 us |
| roi_prefilter_candidate_decode_total | 259.71 us | 250.16 us | 448.11 us | 662.81 us |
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
| > 2.50 ms | 0 |
| > 3.00 ms | 0 |
| > 3.50 ms | 0 |
| > 4.00 ms | 0 |
| real max | 1.42 ms |
| diagnostic max without single slowest frame | 1.36 ms |


## Tail Cause Summary

- targets: total <= 3.00 ms, mask <= 1.10 ms, CCL <= 1.35 ms, ROI <= 1.00 ms

| Cause | Frames Over 3 ms |
| --- | ---: |
| mask_bound | 0 |
| ccl_bound | 0 |
| roi_bound | 0 |
| mixed | 0 |
| aggregate_under_stage_targets | 0 |
| total | 0 |

| Stage Combination | Frames Over 3 ms |
| --- | ---: |
| mask | 0 |
| ccl | 0 |
| roi | 0 |
| mask+ccl | 0 |
| mask+roi | 0 |
| ccl+roi | 0 |
| mask+ccl+roi | 0 |
| aggregate_under_stage_targets | 0 |


## Worst Frame Attribution

| Kind | Frame | Total | Mask | CCL | ROI | Runs | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Components |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| total | 34 | 1.42 ms | 357.00 us | 633.00 us | 426.00 us | 21715 | 28.39% | 69.18% | 2.42% | 8 | 22403 | 8 | 22403 | 4980 | 5598 |
| ccl | 32 | 1.08 ms | 250.00 us | 649.00 us | 180.00 us | 22024 | 30.35% | 67.28% | 2.36% | 3 | 8390 | 3 | 8390 | 4085 | 6072 |
| roi | 3 | 1.30 ms | 254.00 us | 386.00 us | 659.00 us | 18003 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2748 |


## Worst Total Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 34 | 1.42 ms | 633.00 us | 426.00 us | 21715 | 6166 | 15023 | 526 | 28.39% | 69.18% | 2.42% | 8 | 22403 | 8 | 22403 | 4980 | 2 |


## Worst CCL Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 32 | 1.08 ms | 649.00 us | 180.00 us | 22024 | 6685 | 14818 | 521 | 30.35% | 67.28% | 2.36% | 3 | 8390 | 3 | 8390 | 4085 | 0 |


## Worst ROI Frame Overlap Mix

| Frame | Total | CCL | ROI | Runs | Zero | Single | Multi | Zero % | Single % | Multi % | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Max ROI | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.30 ms | 386.00 us | 659.00 us | 18003 | 3248 | 14267 | 488 | 18.04% | 79.24% | 2.71% | 13 | 51782 | 13 | 51782 | 16368 | 2 |


## ROI-Largest Frames

| Frame | Total | Mask | CCL | ROI | Pre ROIs | Pre Area | Merged ROIs | Merged Area | Avg ROI Area | Max ROI | Zero-Quad ROIs | Zero-Quad Area % | Zero-Quad Time % | Quads | Components | Runs | Zero % | Single % | Multi % |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.30 ms | 254.00 us | 386.00 us | 659.00 us | 13 | 51782 | 13 | 51782 | 3983 | 16368 | 11 | 96.59% | 82.09% | 2 | 2748 | 18003 | 18.04% | 79.24% | 2.71% |
| 161 | 1.14 ms | 245.00 us | 404.00 us | 487.00 us | 10 | 39430 | 10 | 39430 | 3943 | 19153 | 7 | 35.78% | 39.83% | 3 | 4787 | 17365 | 30.92% | 65.90% | 3.17% |
| 199 | 1.09 ms | 253.00 us | 355.00 us | 482.00 us | 12 | 38466 | 12 | 38466 | 3205 | 7176 | 10 | 73.60% | 73.44% | 2 | 3426 | 15871 | 24.93% | 71.85% | 3.21% |
| 121 | 1.16 ms | 246.00 us | 454.00 us | 458.00 us | 12 | 62970 | 8 | 57681 | 7210 | 38640 | 6 | 88.21% | 68.77% | 2 | 5549 | 19949 | 30.78% | 66.36% | 2.84% |
| 117 | 1.11 ms | 243.00 us | 415.00 us | 452.00 us | 9 | 46587 | 8 | 45267 | 5658 | 29041 | 6 | 86.12% | 74.11% | 2 | 4876 | 18552 | 29.27% | 67.93% | 2.78% |
| 13 | 1.06 ms | 242.00 us | 369.00 us | 451.00 us | 9 | 35425 | 9 | 35425 | 3936 | 11934 | 7 | 77.38% | 63.85% | 2 | 2970 | 16921 | 20.46% | 76.92% | 2.61% |
| 20 | 1.12 ms | 248.00 us | 422.00 us | 449.00 us | 13 | 34001 | 13 | 34001 | 2615 | 5751 | 10 | 78.57% | 71.26% | 3 | 4377 | 19706 | 24.96% | 72.35% | 2.67% |
| 90 | 1.18 ms | 295.00 us | 437.00 us | 443.00 us | 6 | 21176 | 6 | 21176 | 3529 | 7790 | 4 | 74.22% | 75.39% | 2 | 3868 | 15696 | 27.36% | 69.92% | 2.71% |
| 160 | 1.08 ms | 245.00 us | 406.00 us | 424.00 us | 9 | 36760 | 8 | 35434 | 4429 | 19440 | 3 | 14.62% | 17.68% | 6 | 4995 | 17533 | 31.80% | 65.15% | 3.03% |
| 150 | 1.02 ms | 255.00 us | 362.00 us | 403.00 us | 12 | 29676 | 12 | 29676 | 2473 | 3905 | 10 | 78.34% | 72.95% | 2 | 3281 | 15059 | 25.85% | 70.45% | 3.69% |
| 77 | 958.00 us | 244.00 us | 338.00 us | 376.00 us | 12 | 27260 | 12 | 27260 | 2271 | 3360 | 10 | 82.73% | 75.79% | 2 | 3676 | 14665 | 28.03% | 69.20% | 2.75% |


## Worst ROI Frame Area Breakdown

- frame: 3
- roi_time: 659.00 us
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
- roi_time: 659.00 us
- merged_rois: 13
- merged_roi_area: 51782

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Quads | Time Share | Area Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 161.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0 | 24.43% | 31.60% |
| 2 | 132.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0 | 20.03% | 25.59% |
| 3 | 45.00 us | 3690 | 677 | 18.34% | 232 | 720 | 0 | 82 | 0 | 6.82% | 7.12% |
| 4 | 34.00 us | 2835 | 660 | 23.28% | 162 | 638 | 2 | 79 | 0 | 5.15% | 5.47% |
| 5 | 33.00 us | 2700 | 631 | 23.37% | 152 | 643 | 0 | 50 | 0 | 5.00% | 5.21% |
| 6 | 25.00 us | 2080 | 493 | 23.70% | 92 | 429 | 0 | 40 | 0 | 3.79% | 4.01% |
| 7 | 24.00 us | 2100 | 420 | 20.00% | 69 | 439 | 2 | 33 | 0 | 3.64% | 4.05% |
| 8 | 23.00 us | 2124 | 503 | 23.68% | 90 | 417 | 2 | 34 | 0 | 3.49% | 4.10% |


## ROI Area Band Timing

| Band | Area Range | ROIs | Zero-Quad ROIs | Zero-Quad ROI Share | Zero-Quad Time | Zero-Quad Time Share | Nonzero-Quad ROIs | Nonzero-Quad Time | Empty Rows | Non-Empty Rows | Non-Empty % | Foreground Pixels | Density | Foreground Runs | Runs / ROI | Boundary Edges | Edges / ROI | Total Area | Quads | Total Time | Avg ROI Time | ns / px | Quads / ROI |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| small | 0-4096 | 1357 | 990 | 72.95% | 28.36 ms | 82.04% | 367 | 6.21 ms | 1474 | 58560 | 97.54% | 851757 | 27.96% | 177896 | 131.09 | 764010 | 563.01 | 3045870 | 367 | 34.57 ms | 25.00 us | 11 | 0.27 |
| medium | 4097-16384 | 134 | 62 | 46.26% | 3.91 ms | 64.11% | 72 | 2.19 ms | 166 | 9976 | 98.36% | 213897 | 28.14% | 44225 | 330.03 | 179078 | 1336.40 | 759899 | 72 | 6.10 ms | 45.00 us | 8 | 0.53 |
| large | 16385+ | 8 | 6 | 75.00% | 896.00 us | 70.38% | 2 | 377.00 us | 18 | 849 | 97.92% | 56147 | 26.14% | 11575 | 1446.87 | 54462 | 6807.75 | 214713 | 3 | 1.27 ms | 159.00 us | 5 | 0.37 |


## Top Zero-Quad ROI Timing

- Top zero-quad ROIs by contour time across the whole run. These are regions that were fully scanned but produced no candidate quads.

| Rank | ROI Time | ROI Area | Foreground Pixels | Density | Foreground Runs | Boundary Edges | Empty Rows | Non-Empty Rows | Time Share | Cumulative Share |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 189.00 us | 29041 | 7491 | 25.79% | 1500 | 7173 | 3 | 110 | 0.56% | 0.56% |
| 2 | 167.00 us | 28270 | 7414 | 26.22% | 1510 | 7200 | 3 | 107 | 0.50% | 1.07% |
| 3 | 161.00 us | 16368 | 3650 | 22.29% | 779 | 3411 | 2 | 130 | 0.48% | 1.55% |
| 4 | 160.00 us | 38640 | 10138 | 26.23% | 1931 | 9699 | 2 | 113 | 0.48% | 2.04% |
| 5 | 154.00 us | 7790 | 1659 | 21.29% | 437 | 1758 | 0 | 82 | 0.46% | 2.50% |
| 6 | 138.00 us | 26460 | 7072 | 26.72% | 1409 | 6709 | 2 | 103 | 0.41% | 2.92% |
| 7 | 132.00 us | 13254 | 3532 | 26.64% | 748 | 3353 | 1 | 93 | 0.39% | 3.31% |
| 8 | 132.00 us | 27144 | 7410 | 27.29% | 1579 | 7369 | 2 | 102 | 0.39% | 3.71% |


## Top Frames By Zero-Quad ROI Time

- Frames sorted by time spent in ROIs that produced no candidate quads. No ROIs are dropped; this only measures where contour work is going.

| Rank | Frame | Total | ROI | Zero-Quad Time | Zero-Quad ROI Share | Zero-Quad Area | Zero-Quad Area Share | Zero-Quad ROIs | Merged ROIs | Merged Area | Quads |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 3 | 1.30 ms | 659.00 us | 541.00 us | 82.09% | 50019 | 96.59% | 11 | 13 | 51782 | 2 |
| 2 | 38 | 1.32 ms | 476.00 us | 389.00 us | 81.72% | 28242 | 93.05% | 11 | 13 | 30351 | 2 |
| 3 | 199 | 1.09 ms | 482.00 us | 354.00 us | 73.44% | 28313 | 73.60% | 10 | 12 | 38466 | 2 |
| 4 | 27 | 1.20 ms | 434.00 us | 340.00 us | 78.34% | 26041 | 91.03% | 12 | 14 | 28606 | 2 |
| 5 | 117 | 1.11 ms | 452.00 us | 335.00 us | 74.11% | 38988 | 86.12% | 6 | 8 | 45267 | 2 |
| 6 | 90 | 1.18 ms | 443.00 us | 334.00 us | 75.39% | 15717 | 74.22% | 4 | 6 | 21176 | 2 |
| 7 | 49 | 1.11 ms | 416.00 us | 333.00 us | 80.04% | 27985 | 91.53% | 9 | 11 | 30573 | 2 |
| 8 | 20 | 1.12 ms | 449.00 us | 320.00 us | 71.26% | 26715 | 78.57% | 10 | 13 | 34001 | 3 |
| 9 | 121 | 1.16 ms | 458.00 us | 315.00 us | 68.77% | 50883 | 88.21% | 6 | 8 | 57681 | 2 |
| 10 | 116 | 1.09 ms | 391.00 us | 313.00 us | 80.05% | 40701 | 100.00% | 6 | 6 | 40701 | 0 |
| 11 | 150 | 1.02 ms | 403.00 us | 294.00 us | 72.95% | 23251 | 78.34% | 10 | 12 | 29676 | 2 |
| 12 | 163 | 1.00 ms | 374.00 us | 293.00 us | 78.34% | 26413 | 92.00% | 9 | 10 | 28709 | 1 |


## Worst Zero-Quad Frame ROI Size Mix

- Size mix for frames with the highest zero-quad ROI time. Bands use the same area ranges as the ROI area-band table.

| Rank | Frame | Zero-Quad Time | Zero-Quad ROIs | Zero-Quad Area | Small ROIs | Medium ROIs | Large ROIs | Dominant Band |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| 1 | 3 | 541.00 us | 11 | 50019 | 9 | 2 | 0 | small |
| 2 | 38 | 389.00 us | 11 | 28242 | 11 | 0 | 0 | small |
| 3 | 199 | 354.00 us | 10 | 28313 | 9 | 1 | 0 | small |
| 4 | 27 | 340.00 us | 12 | 26041 | 12 | 0 | 0 | small |
| 5 | 117 | 335.00 us | 6 | 38988 | 5 | 0 | 1 | small |
| 6 | 90 | 334.00 us | 4 | 15717 | 3 | 1 | 0 | small |
| 7 | 49 | 333.00 us | 9 | 27985 | 6 | 3 | 0 | small |
| 8 | 20 | 320.00 us | 10 | 26715 | 9 | 1 | 0 | small |


## Zero-Quad ROI Count Cost

- Frames grouped by number of zero-quad ROIs. Avg time per zero-quad ROI is a coarse setup/repeated-call pressure estimate, not a separated substage timer.

| Zero-Quad ROIs / Frame | Frames | Total Zero-Quad ROIs | Total Area | Total Time | Avg Frame Time | Avg ROI Time | Max Frame Time |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1-3 | 45 | 115 | 329653 | 3.75 ms | 83.00 us | 32.00 us | 189.00 us |
| 4-7 | 125 | 672 | 1751330 | 21.36 ms | 170.00 us | 31.00 us | 335.00 us |
| 8-11 | 29 | 259 | 639834 | 7.72 ms | 266.00 us | 29.00 us | 541.00 us |
| 12+ | 1 | 12 | 26041 | 340.00 us | 340.00 us | 28.00 us | 340.00 us |


## Zero-Quad Contour Substages

- Diagnostic-only timing for zero-quad ROI contour work. Stage names come from the contour finder detailed metrics; setup/reset pressure is represented by label/setup timing plus filter/extraction timing.
- Detailed contour stage IDs: 1=external background total, 2=label setup, 3=raster border follow, 4=background clear, 5=background scan/fill.

| Substage | Avg | P50 | P95 | Max | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| background | 13.78 us | 12.00 us | 26.00 us | 81.00 us | 14.58 ms |
| background_clear | 0 ns | 0 ns | 0 ns | 1.00 us | 1.00 us |
| background_scan | 13.67 us | 12.00 us | 25.00 us | 81.00 us | 14.46 ms |
| label_setup | 0 ns | 0 ns | 0 ns | 0 ns | 0 ns |
| raster_follow | 13.83 us | 12.00 us | 24.00 us | 96.00 us | 14.64 ms |
| quad_filter | 1.75 us | 2.00 us | 3.00 us | 12.00 us | 1.85 ms |


## ROI Quad Correlation

- Pearson correlation against candidate quads per ROI. Use as a directional diagnostic only; most ROIs produce zero quads.

| Signal | Correlation |
| --- | ---: |
| ROI area | 0.0690 |
| Foreground runs | 0.1127 |
| Boundary edges | 0.0508 |
| ROI time | -0.2970 |


## Count Equality Against Baseline CSV

- baseline: `metrics/current/component_prefilter_ccl_direct_index_overlap_x86_1280x800_200f.csv`
- baseline_frames: 200
- compared_frames: 200
- mismatches: 0

Counts match for compared frames.


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 34 | 1.42 ms | on_target | 357.00 us | 633.00 us | 426.00 us | 1.58 ms | 743.00 us | 717.00 us | 574.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 0 | 1.36 ms | on_target | 604.00 us | 438.00 us | 321.00 us | 1.64 ms | 496.00 us | 912.00 us | 679.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 38 | 1.32 ms | on_target | 251.00 us | 593.00 us | 476.00 us | 1.68 ms | 849.00 us | 757.00 us | 524.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 3 | 1.30 ms | on_target | 254.00 us | 386.00 us | 659.00 us | 1.70 ms | 846.00 us | 964.00 us | 341.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 70 | 1.29 ms | on_target | 380.00 us | 525.00 us | 389.00 us | 1.71 ms | 720.00 us | 825.00 us | 611.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 169 | 1.28 ms | on_target | 245.00 us | 547.00 us | 488.00 us | 1.72 ms | 855.00 us | 803.00 us | 512.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 33 | 1.21 ms | on_target | 330.00 us | 597.00 us | 280.00 us | 1.79 ms | 770.00 us | 753.00 us | 720.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 27 | 1.20 ms | on_target | 244.00 us | 515.00 us | 434.00 us | 1.80 ms | 856.00 us | 835.00 us | 566.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 90 | 1.18 ms | on_target | 295.00 us | 437.00 us | 443.00 us | 1.82 ms | 805.00 us | 913.00 us | 557.00 us | 3868 | 6 | 6 | 21176 | 2 | 1 | 15696 | 4295 | 10975 | 426 | 14894 | 11883 | 11883 | 0 | 0 | 482 | 427 |
| 121 | 1.16 ms | on_target | 246.00 us | 454.00 us | 458.00 us | 1.84 ms | 854.00 us | 896.00 us | 542.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 51 | 1.14 ms | on_target | 251.00 us | 517.00 us | 371.00 us | 1.86 ms | 849.00 us | 833.00 us | 629.00 us | 5086 | 8 | 8 | 18143 | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 161 | 1.14 ms | on_target | 245.00 us | 404.00 us | 487.00 us | 1.86 ms | 855.00 us | 946.00 us | 513.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 20 | 1.12 ms | on_target | 248.00 us | 422.00 us | 449.00 us | 1.88 ms | 852.00 us | 928.00 us | 551.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.11 ms | on_target | 245.00 us | 452.00 us | 416.00 us | 1.89 ms | 855.00 us | 898.00 us | 584.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 117 | 1.11 ms | on_target | 243.00 us | 415.00 us | 452.00 us | 1.89 ms | 857.00 us | 935.00 us | 548.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 171 | 1.10 ms | on_target | 305.00 us | 459.00 us | 340.00 us | 1.90 ms | 795.00 us | 891.00 us | 660.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 124 | 1.10 ms | on_target | 250.00 us | 468.00 us | 382.00 us | 1.90 ms | 850.00 us | 882.00 us | 618.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 52 | 1.09 ms | on_target | 335.00 us | 596.00 us | 163.00 us | 1.91 ms | 765.00 us | 754.00 us | 837.00 us | 5111 | 6 | 6 | 10659 | 3 | 0 | 19970 | 5638 | 13860 | 472 | 19176 | 14902 | 14902 | 0 | 0 | 570 | 527 |
| 199 | 1.09 ms | on_target | 253.00 us | 355.00 us | 482.00 us | 1.91 ms | 847.00 us | 995.00 us | 518.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 116 | 1.09 ms | on_target | 258.00 us | 438.00 us | 391.00 us | 1.91 ms | 842.00 us | 912.00 us | 609.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.36 ms | on_target | 604.00 us | 438.00 us | 321.00 us | 1.64 ms | 496.00 us | 912.00 us | 679.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 | 3957 | 14627 | 540 | 18302 | 15796 | 15796 | 0 | 0 | 629 | 568 |
| 70 | 1.29 ms | on_target | 380.00 us | 525.00 us | 389.00 us | 1.71 ms | 720.00 us | 825.00 us | 611.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 34 | 1.42 ms | on_target | 357.00 us | 633.00 us | 426.00 us | 1.58 ms | 743.00 us | 717.00 us | 574.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 110 | 1.06 ms | on_target | 352.00 us | 486.00 us | 217.00 us | 1.94 ms | 748.00 us | 864.00 us | 783.00 us | 5125 | 6 | 6 | 16649 | 2 | 1 | 19721 | 5619 | 13645 | 457 | 18884 | 14634 | 14634 | 0 | 0 | 532 | 494 |
| 97 | 1.03 ms | on_target | 347.00 us | 385.00 us | 293.00 us | 1.97 ms | 753.00 us | 965.00 us | 707.00 us | 3542 | 9 | 9 | 21375 | 2 | 1 | 14285 | 3991 | 9871 | 423 | 13473 | 10786 | 10786 | 0 | 0 | 492 | 449 |
| 52 | 1.09 ms | on_target | 335.00 us | 596.00 us | 163.00 us | 1.91 ms | 765.00 us | 754.00 us | 837.00 us | 5111 | 6 | 6 | 10659 | 3 | 0 | 19970 | 5638 | 13860 | 472 | 19176 | 14902 | 14902 | 0 | 0 | 570 | 527 |
| 98 | 977.00 us | on_target | 331.00 us | 425.00 us | 220.00 us | 2.02 ms | 769.00 us | 925.00 us | 780.00 us | 3295 | 6 | 6 | 14131 | 2 | 2 | 13814 | 3707 | 9708 | 399 | 12999 | 10563 | 10563 | 0 | 0 | 456 | 412 |
| 33 | 1.21 ms | on_target | 330.00 us | 597.00 us | 280.00 us | 1.79 ms | 770.00 us | 753.00 us | 720.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 134 | 762.00 us | on_target | 306.00 us | 334.00 us | 121.00 us | 2.24 ms | 794.00 us | 1.02 ms | 879.00 us | 2775 | 5 | 5 | 11931 | 3 | 2 | 13647 | 3280 | 9872 | 495 | 12845 | 10935 | 10935 | 0 | 0 | 568 | 505 |
| 171 | 1.10 ms | on_target | 305.00 us | 459.00 us | 340.00 us | 1.90 ms | 795.00 us | 891.00 us | 660.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 91 | 824.00 us | on_target | 300.00 us | 407.00 us | 116.00 us | 2.18 ms | 800.00 us | 943.00 us | 884.00 us | 4830 | 4 | 4 | 9908 | 2 | 1 | 17386 | 5258 | 11722 | 406 | 16554 | 12596 | 12596 | 0 | 0 | 468 | 428 |
| 71 | 939.00 us | on_target | 295.00 us | 381.00 us | 262.00 us | 2.06 ms | 805.00 us | 969.00 us | 738.00 us | 4170 | 8 | 8 | 18936 | 1 | 0 | 15944 | 4591 | 10960 | 393 | 15120 | 11809 | 11809 | 0 | 0 | 456 | 421 |
| 90 | 1.18 ms | on_target | 295.00 us | 437.00 us | 443.00 us | 1.82 ms | 805.00 us | 913.00 us | 557.00 us | 3868 | 6 | 6 | 21176 | 2 | 1 | 15696 | 4295 | 10975 | 426 | 14894 | 11883 | 11883 | 0 | 0 | 482 | 427 |
| 89 | 911.00 us | on_target | 291.00 us | 405.00 us | 213.00 us | 2.09 ms | 809.00 us | 945.00 us | 787.00 us | 3515 | 6 | 6 | 15225 | 2 | 2 | 15013 | 3927 | 10704 | 382 | 14207 | 11537 | 11537 | 0 | 0 | 451 | 412 |
| 99 | 844.00 us | on_target | 282.00 us | 322.00 us | 239.00 us | 2.16 ms | 818.00 us | 1.03 ms | 761.00 us | 2946 | 8 | 8 | 17940 | 2 | 2 | 13195 | 3383 | 9398 | 414 | 12393 | 10290 | 10290 | 0 | 0 | 478 | 437 |
| 95 | 916.00 us | on_target | 266.00 us | 396.00 us | 253.00 us | 2.08 ms | 834.00 us | 954.00 us | 747.00 us | 4777 | 9 | 9 | 20419 | 3 | 2 | 16662 | 5227 | 11007 | 428 | 15841 | 11924 | 11924 | 0 | 0 | 489 | 450 |
| 104 | 817.00 us | on_target | 263.00 us | 353.00 us | 200.00 us | 2.18 ms | 837.00 us | 997.00 us | 800.00 us | 3583 | 6 | 6 | 16331 | 3 | 1 | 14762 | 3981 | 10401 | 380 | 13942 | 11217 | 11217 | 0 | 0 | 436 | 398 |
| 108 | 883.00 us | on_target | 263.00 us | 388.00 us | 230.00 us | 2.12 ms | 837.00 us | 962.00 us | 770.00 us | 3930 | 7 | 7 | 18933 | 3 | 2 | 16881 | 4412 | 12018 | 451 | 16047 | 12990 | 12990 | 0 | 0 | 521 | 482 |
| 35 | 999.00 us | on_target | 262.00 us | 482.00 us | 255.00 us | 2.00 ms | 838.00 us | 868.00 us | 745.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 57 | 905.00 us | on_target | 262.00 us | 415.00 us | 226.00 us | 2.10 ms | 838.00 us | 935.00 us | 774.00 us | 4514 | 7 | 7 | 16769 | 2 | 1 | 17871 | 5013 | 12373 | 485 | 17077 | 13419 | 13419 | 0 | 0 | 561 | 499 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 32 | 1.08 ms | on_target | 250.00 us | 649.00 us | 180.00 us | 1.92 ms | 850.00 us | 701.00 us | 820.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 34 | 1.42 ms | on_target | 357.00 us | 633.00 us | 426.00 us | 1.58 ms | 743.00 us | 717.00 us | 574.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 1.21 ms | on_target | 330.00 us | 597.00 us | 280.00 us | 1.79 ms | 770.00 us | 753.00 us | 720.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 52 | 1.09 ms | on_target | 335.00 us | 596.00 us | 163.00 us | 1.91 ms | 765.00 us | 754.00 us | 837.00 us | 5111 | 6 | 6 | 10659 | 3 | 0 | 19970 | 5638 | 13860 | 472 | 19176 | 14902 | 14902 | 0 | 0 | 570 | 527 |
| 38 | 1.32 ms | on_target | 251.00 us | 593.00 us | 476.00 us | 1.68 ms | 849.00 us | 757.00 us | 524.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 169 | 1.28 ms | on_target | 245.00 us | 547.00 us | 488.00 us | 1.72 ms | 855.00 us | 803.00 us | 512.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 70 | 1.29 ms | on_target | 380.00 us | 525.00 us | 389.00 us | 1.71 ms | 720.00 us | 825.00 us | 611.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 28 | 1.07 ms | on_target | 246.00 us | 522.00 us | 301.00 us | 1.93 ms | 854.00 us | 828.00 us | 699.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 39 | 928.00 us | on_target | 244.00 us | 521.00 us | 162.00 us | 2.07 ms | 856.00 us | 829.00 us | 838.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 51 | 1.14 ms | on_target | 251.00 us | 517.00 us | 371.00 us | 1.86 ms | 849.00 us | 833.00 us | 629.00 us | 5086 | 8 | 8 | 18143 | 2 | 0 | 20016 | 5615 | 13919 | 482 | 19224 | 14974 | 14974 | 0 | 0 | 573 | 529 |
| 27 | 1.20 ms | on_target | 244.00 us | 515.00 us | 434.00 us | 1.80 ms | 856.00 us | 835.00 us | 566.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 37 | 997.00 us | on_target | 244.00 us | 506.00 us | 246.00 us | 2.00 ms | 856.00 us | 844.00 us | 754.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 957.00 us | on_target | 245.00 us | 503.00 us | 209.00 us | 2.04 ms | 855.00 us | 847.00 us | 791.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 29 | 941.00 us | on_target | 251.00 us | 500.00 us | 189.00 us | 2.06 ms | 849.00 us | 850.00 us | 811.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 30 | 1.02 ms | on_target | 245.00 us | 490.00 us | 282.00 us | 1.98 ms | 855.00 us | 860.00 us | 718.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 110 | 1.06 ms | on_target | 352.00 us | 486.00 us | 217.00 us | 1.94 ms | 748.00 us | 864.00 us | 783.00 us | 5125 | 6 | 6 | 16649 | 2 | 1 | 19721 | 5619 | 13645 | 457 | 18884 | 14634 | 14634 | 0 | 0 | 532 | 494 |
| 36 | 1.04 ms | on_target | 251.00 us | 483.00 us | 306.00 us | 1.96 ms | 849.00 us | 867.00 us | 694.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 35 | 999.00 us | on_target | 262.00 us | 482.00 us | 255.00 us | 2.00 ms | 838.00 us | 868.00 us | 745.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 40 | 957.00 us | on_target | 251.00 us | 480.00 us | 225.00 us | 2.04 ms | 849.00 us | 870.00 us | 775.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 123 | 946.00 us | on_target | 247.00 us | 468.00 us | 230.00 us | 2.05 ms | 853.00 us | 882.00 us | 770.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.30 ms | on_target | 254.00 us | 386.00 us | 659.00 us | 1.70 ms | 846.00 us | 964.00 us | 341.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 169 | 1.28 ms | on_target | 245.00 us | 547.00 us | 488.00 us | 1.72 ms | 855.00 us | 803.00 us | 512.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 161 | 1.14 ms | on_target | 245.00 us | 404.00 us | 487.00 us | 1.86 ms | 855.00 us | 946.00 us | 513.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 199 | 1.09 ms | on_target | 253.00 us | 355.00 us | 482.00 us | 1.91 ms | 847.00 us | 995.00 us | 518.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 38 | 1.32 ms | on_target | 251.00 us | 593.00 us | 476.00 us | 1.68 ms | 849.00 us | 757.00 us | 524.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 121 | 1.16 ms | on_target | 246.00 us | 454.00 us | 458.00 us | 1.84 ms | 854.00 us | 896.00 us | 542.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 117 | 1.11 ms | on_target | 243.00 us | 415.00 us | 452.00 us | 1.89 ms | 857.00 us | 935.00 us | 548.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 13 | 1.06 ms | on_target | 242.00 us | 369.00 us | 451.00 us | 1.94 ms | 858.00 us | 981.00 us | 549.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 20 | 1.12 ms | on_target | 248.00 us | 422.00 us | 449.00 us | 1.88 ms | 852.00 us | 928.00 us | 551.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 90 | 1.18 ms | on_target | 295.00 us | 437.00 us | 443.00 us | 1.82 ms | 805.00 us | 913.00 us | 557.00 us | 3868 | 6 | 6 | 21176 | 2 | 1 | 15696 | 4295 | 10975 | 426 | 14894 | 11883 | 11883 | 0 | 0 | 482 | 427 |
| 27 | 1.20 ms | on_target | 244.00 us | 515.00 us | 434.00 us | 1.80 ms | 856.00 us | 835.00 us | 566.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 34 | 1.42 ms | on_target | 357.00 us | 633.00 us | 426.00 us | 1.58 ms | 743.00 us | 717.00 us | 574.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 160 | 1.08 ms | on_target | 245.00 us | 406.00 us | 424.00 us | 1.92 ms | 855.00 us | 944.00 us | 576.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 49 | 1.11 ms | on_target | 245.00 us | 452.00 us | 416.00 us | 1.89 ms | 855.00 us | 898.00 us | 584.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 150 | 1.02 ms | on_target | 255.00 us | 362.00 us | 403.00 us | 1.98 ms | 845.00 us | 988.00 us | 597.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 116 | 1.09 ms | on_target | 258.00 us | 438.00 us | 391.00 us | 1.91 ms | 842.00 us | 912.00 us | 609.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 70 | 1.29 ms | on_target | 380.00 us | 525.00 us | 389.00 us | 1.71 ms | 720.00 us | 825.00 us | 611.00 us | 4667 | 10 | 10 | 25338 | 1 | 0 | 17116 | 5109 | 11591 | 416 | 16294 | 12493 | 12493 | 0 | 0 | 486 | 442 |
| 124 | 1.10 ms | on_target | 250.00 us | 468.00 us | 382.00 us | 1.90 ms | 850.00 us | 882.00 us | 618.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 153 | 1.05 ms | on_target | 244.00 us | 423.00 us | 381.00 us | 1.95 ms | 856.00 us | 927.00 us | 619.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 | 5706 | 12366 | 562 | 17829 | 13606 | 13606 | 0 | 0 | 678 | 604 |
| 157 | 1.01 ms | on_target | 243.00 us | 384.00 us | 380.00 us | 1.99 ms | 857.00 us | 966.00 us | 620.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.16 ms | on_target | 246.00 us | 454.00 us | 458.00 us | 1.84 ms | 854.00 us | 896.00 us | 542.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 | 6142 | 13239 | 568 | 19109 | 14456 | 14456 | 0 | 0 | 649 | 593 |
| 3 | 1.30 ms | on_target | 254.00 us | 386.00 us | 659.00 us | 1.70 ms | 846.00 us | 964.00 us | 341.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 | 3248 | 14267 | 488 | 17174 | 15313 | 15313 | 0 | 0 | 558 | 500 |
| 117 | 1.11 ms | on_target | 243.00 us | 415.00 us | 452.00 us | 1.89 ms | 857.00 us | 935.00 us | 548.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 | 5431 | 12604 | 517 | 17734 | 13722 | 13722 | 0 | 0 | 601 | 555 |
| 124 | 1.10 ms | on_target | 250.00 us | 468.00 us | 382.00 us | 1.90 ms | 850.00 us | 882.00 us | 618.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 130 | 996.00 us | on_target | 250.00 us | 376.00 us | 369.00 us | 2.00 ms | 850.00 us | 974.00 us | 631.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 | 4417 | 10996 | 578 | 15174 | 12246 | 12246 | 0 | 0 | 672 | 610 |
| 126 | 1.01 ms | on_target | 254.00 us | 422.00 us | 338.00 us | 1.99 ms | 846.00 us | 928.00 us | 662.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 | 5076 | 11690 | 518 | 16463 | 12804 | 12804 | 0 | 0 | 596 | 527 |
| 116 | 1.09 ms | on_target | 258.00 us | 438.00 us | 391.00 us | 1.91 ms | 842.00 us | 912.00 us | 609.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 | 5611 | 12863 | 513 | 18162 | 13979 | 13979 | 0 | 0 | 603 | 566 |
| 161 | 1.14 ms | on_target | 245.00 us | 404.00 us | 487.00 us | 1.86 ms | 855.00 us | 946.00 us | 513.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 | 5370 | 11444 | 551 | 16546 | 12634 | 12634 | 0 | 0 | 639 | 583 |
| 131 | 918.00 us | on_target | 251.00 us | 351.00 us | 316.00 us | 2.08 ms | 849.00 us | 999.00 us | 684.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 | 4043 | 10555 | 557 | 14317 | 11739 | 11739 | 0 | 0 | 627 | 556 |
| 199 | 1.09 ms | on_target | 253.00 us | 355.00 us | 482.00 us | 1.91 ms | 847.00 us | 995.00 us | 518.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 | 3957 | 11404 | 510 | 15039 | 12533 | 12533 | 0 | 0 | 619 | 531 |
| 160 | 1.08 ms | on_target | 245.00 us | 406.00 us | 424.00 us | 1.92 ms | 855.00 us | 944.00 us | 576.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 | 5577 | 11424 | 532 | 16706 | 12600 | 12600 | 0 | 0 | 644 | 582 |
| 13 | 1.06 ms | on_target | 242.00 us | 369.00 us | 451.00 us | 1.94 ms | 858.00 us | 981.00 us | 549.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 | 3463 | 13016 | 442 | 16093 | 14002 | 14002 | 0 | 0 | 544 | 493 |
| 157 | 1.01 ms | on_target | 243.00 us | 384.00 us | 380.00 us | 1.99 ms | 857.00 us | 966.00 us | 620.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 | 4973 | 11282 | 468 | 15897 | 12309 | 12309 | 0 | 0 | 559 | 491 |
| 20 | 1.12 ms | on_target | 248.00 us | 422.00 us | 449.00 us | 1.88 ms | 852.00 us | 928.00 us | 551.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 | 4920 | 14259 | 527 | 18878 | 15395 | 15395 | 0 | 0 | 609 | 543 |
| 49 | 1.11 ms | on_target | 245.00 us | 452.00 us | 416.00 us | 1.89 ms | 855.00 us | 898.00 us | 584.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 | 5792 | 14098 | 498 | 19592 | 15182 | 15182 | 0 | 0 | 586 | 545 |
| 38 | 1.32 ms | on_target | 251.00 us | 593.00 us | 476.00 us | 1.68 ms | 849.00 us | 757.00 us | 524.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 7 | 935.00 us | on_target | 246.00 us | 350.00 us | 338.00 us | 2.06 ms | 854.00 us | 1.00 ms | 662.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 | 3326 | 13065 | 439 | 16000 | 14025 | 14025 | 0 | 0 | 521 | 472 |
| 150 | 1.02 ms | on_target | 255.00 us | 362.00 us | 403.00 us | 1.98 ms | 845.00 us | 988.00 us | 597.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 | 3893 | 10610 | 556 | 14258 | 11847 | 11847 | 0 | 0 | 681 | 612 |
| 176 | 900.00 us | on_target | 245.00 us | 353.00 us | 301.00 us | 2.10 ms | 855.00 us | 997.00 us | 699.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 | 3955 | 11377 | 515 | 15016 | 12512 | 12512 | 0 | 0 | 620 | 531 |
| 169 | 1.28 ms | on_target | 245.00 us | 547.00 us | 488.00 us | 1.72 ms | 855.00 us | 803.00 us | 512.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 251.00 us | 593.00 us | 476.00 us | 1.68 ms | 849.00 us | 757.00 us | 524.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 928.00 us | on_target | 244.00 us | 521.00 us | 162.00 us | 2.07 ms | 856.00 us | 829.00 us | 838.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.07 ms | on_target | 246.00 us | 522.00 us | 301.00 us | 1.93 ms | 854.00 us | 828.00 us | 699.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 29 | 941.00 us | on_target | 251.00 us | 500.00 us | 189.00 us | 2.06 ms | 849.00 us | 850.00 us | 811.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 37 | 997.00 us | on_target | 244.00 us | 506.00 us | 246.00 us | 2.00 ms | 856.00 us | 844.00 us | 754.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 31 | 957.00 us | on_target | 245.00 us | 503.00 us | 209.00 us | 2.04 ms | 855.00 us | 847.00 us | 791.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 169 | 1.28 ms | on_target | 245.00 us | 547.00 us | 488.00 us | 1.72 ms | 855.00 us | 803.00 us | 512.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 30 | 1.02 ms | on_target | 245.00 us | 490.00 us | 282.00 us | 1.98 ms | 855.00 us | 860.00 us | 718.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 40 | 957.00 us | on_target | 251.00 us | 480.00 us | 225.00 us | 2.04 ms | 849.00 us | 870.00 us | 775.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.10 ms | on_target | 250.00 us | 468.00 us | 382.00 us | 1.90 ms | 850.00 us | 882.00 us | 618.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 168 | 1.04 ms | on_target | 247.00 us | 453.00 us | 345.00 us | 1.96 ms | 853.00 us | 897.00 us | 655.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 | 6611 | 13207 | 492 | 19499 | 14277 | 14277 | 0 | 0 | 578 | 498 |
| 32 | 1.08 ms | on_target | 250.00 us | 649.00 us | 180.00 us | 1.92 ms | 850.00 us | 701.00 us | 820.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 123 | 946.00 us | on_target | 247.00 us | 468.00 us | 230.00 us | 2.05 ms | 853.00 us | 882.00 us | 770.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 170 | 1.01 ms | on_target | 250.00 us | 449.00 us | 314.00 us | 1.99 ms | 850.00 us | 901.00 us | 686.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 | 6486 | 12971 | 465 | 19112 | 13971 | 13971 | 0 | 0 | 535 | 463 |
| 27 | 1.20 ms | on_target | 244.00 us | 515.00 us | 434.00 us | 1.80 ms | 856.00 us | 835.00 us | 566.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 36 | 1.04 ms | on_target | 251.00 us | 483.00 us | 306.00 us | 1.96 ms | 849.00 us | 867.00 us | 694.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 171 | 1.10 ms | on_target | 305.00 us | 459.00 us | 340.00 us | 1.90 ms | 795.00 us | 891.00 us | 660.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 | 6230 | 12759 | 485 | 18691 | 13792 | 13792 | 0 | 0 | 548 | 469 |
| 120 | 950.00 us | on_target | 246.00 us | 463.00 us | 240.00 us | 2.05 ms | 854.00 us | 887.00 us | 760.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 35 | 999.00 us | on_target | 262.00 us | 482.00 us | 255.00 us | 2.00 ms | 838.00 us | 868.00 us | 745.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 33 | 1.21 ms | on_target | 330.00 us | 597.00 us | 280.00 us | 1.79 ms | 770.00 us | 753.00 us | 720.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Total Slack | Mask Slack | CCL Slack | ROI Slack | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs | Zero Overlap | Single Overlap | Multi Overlap | Prev Advances | Overlap Iters | Root Finds | Root Canonical Hits | Root Full Walks | Union Attempts | Parent Rewrites |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 251.00 us | 593.00 us | 476.00 us | 1.68 ms | 849.00 us | 757.00 us | 524.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 | 8456 | 16653 | 535 | 24793 | 17796 | 17796 | 0 | 0 | 608 | 551 |
| 39 | 928.00 us | on_target | 244.00 us | 521.00 us | 162.00 us | 2.07 ms | 856.00 us | 829.00 us | 838.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 | 7642 | 15321 | 557 | 22684 | 16528 | 16528 | 0 | 0 | 650 | 601 |
| 28 | 1.07 ms | on_target | 246.00 us | 522.00 us | 301.00 us | 1.93 ms | 854.00 us | 828.00 us | 699.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 | 7308 | 15582 | 567 | 22632 | 16826 | 16826 | 0 | 0 | 677 | 617 |
| 37 | 997.00 us | on_target | 244.00 us | 506.00 us | 246.00 us | 2.00 ms | 856.00 us | 844.00 us | 754.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 | 7022 | 15655 | 509 | 22361 | 16761 | 16761 | 0 | 0 | 597 | 533 |
| 29 | 941.00 us | on_target | 251.00 us | 500.00 us | 189.00 us | 2.06 ms | 849.00 us | 850.00 us | 811.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 | 7140 | 15181 | 534 | 22033 | 16367 | 16367 | 0 | 0 | 652 | 599 |
| 31 | 957.00 us | on_target | 245.00 us | 503.00 us | 209.00 us | 2.04 ms | 855.00 us | 847.00 us | 791.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 | 7125 | 14899 | 567 | 21794 | 16164 | 16164 | 0 | 0 | 698 | 645 |
| 30 | 1.02 ms | on_target | 245.00 us | 490.00 us | 282.00 us | 1.98 ms | 855.00 us | 860.00 us | 718.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 | 6855 | 14919 | 522 | 21499 | 16093 | 16093 | 0 | 0 | 652 | 611 |
| 27 | 1.20 ms | on_target | 244.00 us | 515.00 us | 434.00 us | 1.80 ms | 856.00 us | 835.00 us | 566.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 | 6550 | 15164 | 541 | 21427 | 16350 | 16350 | 0 | 0 | 645 | 592 |
| 35 | 999.00 us | on_target | 262.00 us | 482.00 us | 255.00 us | 2.00 ms | 838.00 us | 868.00 us | 745.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 | 6269 | 15435 | 532 | 21422 | 16603 | 16603 | 0 | 0 | 636 | 578 |
| 32 | 1.08 ms | on_target | 250.00 us | 649.00 us | 180.00 us | 1.92 ms | 850.00 us | 701.00 us | 820.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 | 6685 | 14818 | 521 | 21215 | 15996 | 15996 | 0 | 0 | 657 | 613 |
| 36 | 1.04 ms | on_target | 251.00 us | 483.00 us | 306.00 us | 1.96 ms | 849.00 us | 867.00 us | 694.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 | 6324 | 15031 | 514 | 21046 | 16140 | 16140 | 0 | 0 | 595 | 538 |
| 34 | 1.42 ms | on_target | 357.00 us | 633.00 us | 426.00 us | 1.58 ms | 743.00 us | 717.00 us | 574.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 | 6166 | 15023 | 526 | 20913 | 16178 | 16178 | 0 | 0 | 629 | 568 |
| 33 | 1.21 ms | on_target | 330.00 us | 597.00 us | 280.00 us | 1.79 ms | 770.00 us | 753.00 us | 720.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 | 6256 | 14932 | 523 | 20898 | 16082 | 16082 | 0 | 0 | 627 | 579 |
| 40 | 957.00 us | on_target | 251.00 us | 480.00 us | 225.00 us | 2.04 ms | 849.00 us | 870.00 us | 775.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 | 6718 | 14436 | 495 | 20831 | 15498 | 15498 | 0 | 0 | 567 | 522 |
| 124 | 1.10 ms | on_target | 250.00 us | 468.00 us | 382.00 us | 1.90 ms | 850.00 us | 882.00 us | 618.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 | 6651 | 13671 | 560 | 20059 | 14837 | 14837 | 0 | 0 | 606 | 533 |
| 169 | 1.28 ms | on_target | 245.00 us | 547.00 us | 488.00 us | 1.72 ms | 855.00 us | 803.00 us | 512.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 | 6857 | 13426 | 552 | 20039 | 14645 | 14645 | 0 | 0 | 667 | 580 |
| 123 | 946.00 us | on_target | 247.00 us | 468.00 us | 230.00 us | 2.05 ms | 853.00 us | 882.00 us | 770.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 | 6607 | 13490 | 572 | 19860 | 14701 | 14701 | 0 | 0 | 639 | 571 |
| 50 | 900.00 us | on_target | 244.00 us | 456.00 us | 199.00 us | 2.10 ms | 856.00 us | 894.00 us | 801.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 | 5872 | 14237 | 503 | 19812 | 15348 | 15348 | 0 | 0 | 608 | 560 |
| 120 | 950.00 us | on_target | 246.00 us | 463.00 us | 240.00 us | 2.05 ms | 854.00 us | 887.00 us | 760.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 | 6347 | 13637 | 604 | 19740 | 14925 | 14925 | 0 | 0 | 684 | 621 |
| 111 | 931.00 us | on_target | 244.00 us | 442.00 us | 243.00 us | 2.07 ms | 856.00 us | 908.00 us | 757.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 | 6110 | 13874 | 495 | 19625 | 14949 | 14949 | 0 | 0 | 580 | 548 |

