# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- size: 1280x800
- frames: 200
- prefilter: roi_ccl=run_length, mask_mode=box_local_high_pass, roi_contour_algorithm=suzuki_external, roi_report_mode=fast_no_report, min_width=20, min_height=20, min_area=300, max_area=4294967295, min_extent_percent=15, max_extent_percent=90, min_aspect_x100=0, max_aspect_x100=300, roi_pad=2, roi_pad_max=2, roi_pad_divisor=8, merge_gap=0, max_rois=18446744073709551615, mask_row_bands=1, ccl_bands=4

| Diagnostic Feature | Active |
| --- | ---: |
| ccl-substage-timing | false |
| threshold-substage-timing | false |

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| estimated_total | 879.06 us | 862.71 us | 1.07 ms | 1.82 ms |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 248.52 us | 242.65 us | 257.77 us | 627.31 us |
| mask_prep_column_init | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_column_update | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_threshold_rows | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_ccl_no_label_image | 424.89 us | 418.25 us | 519.29 us | 661.66 us |
| run_length_ccl_scan | 408.29 us | 401.34 us | 497.41 us | 633.83 us |
| run_length_ccl_finalize | 16.28 us | 15.91 us | 21.89 us | 27.55 us |
| run_length_row_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_run_emit | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_overlap_resolve | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_component_stats | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_filter | 0 ns | 0 ns | 0 ns | 0 ns |
| run_length_final_compact | 16.28 us | 15.91 us | 21.89 us | 27.55 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_external_quad_candidates | 205.65 us | 197.66 us | 344.50 us | 802.91 us |
| roi_decode | 3.52 us | 3.22 us | 6.82 us | 9.36 us |
| roi_prefilter_candidate_decode_total | 209.29 us | 202.19 us | 348.86 us | 807.09 us |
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
| run_length_root_finds | 10768 | 13837.82 | 18404 |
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
| real max | 1.82 ms |
| diagnostic max without single slowest frame | 1.40 ms |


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


## Worst Frames

### Top Frames By `estimated_total`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.82 ms | on_target | 388.00 us | 630.00 us | 802.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 0 | 1.40 ms | on_target | 627.00 us | 478.00 us | 294.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 38 | 1.32 ms | on_target | 246.00 us | 661.00 us | 411.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 5 | 1.20 ms | on_target | 253.00 us | 596.00 us | 346.00 us | 2901 | 9 | 9 | 23413 | 2 | 0 | 18001 |
| 49 | 1.12 ms | on_target | 250.00 us | 502.00 us | 366.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 27 | 1.10 ms | on_target | 247.00 us | 511.00 us | 340.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 10 | 1.09 ms | on_target | 252.00 us | 426.00 us | 414.00 us | 3236 | 9 | 9 | 24033 | 2 | 0 | 17833 |
| 19 | 1.09 ms | on_target | 240.00 us | 503.00 us | 344.00 us | 4210 | 9 | 9 | 26825 | 2 | 1 | 19270 |
| 11 | 1.08 ms | on_target | 322.00 us | 461.00 us | 294.00 us | 3123 | 9 | 9 | 25207 | 2 | 1 | 17709 |
| 41 | 1.07 ms | on_target | 350.00 us | 604.00 us | 117.00 us | 5428 | 5 | 5 | 8385 | 0 | 0 | 20105 |
| 20 | 1.07 ms | on_target | 240.00 us | 448.00 us | 381.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 161 | 1.06 ms | on_target | 241.00 us | 426.00 us | 396.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 121 | 1.06 ms | on_target | 240.00 us | 476.00 us | 342.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 169 | 1.04 ms | on_target | 244.00 us | 491.00 us | 308.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 34 | 1.03 ms | on_target | 251.00 us | 513.00 us | 266.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 28 | 1.03 ms | on_target | 239.00 us | 539.00 us | 249.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 117 | 1.02 ms | on_target | 242.00 us | 444.00 us | 338.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 1.02 ms | on_target | 243.00 us | 495.00 us | 284.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 199 | 1.01 ms | on_target | 239.00 us | 375.00 us | 393.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 160 | 1.01 ms | on_target | 241.00 us | 427.00 us | 337.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |

### Top Frames By `mask_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 1.40 ms | on_target | 627.00 us | 478.00 us | 294.00 us | 3389 | 9 | 9 | 21944 | 2 | 0 | 19124 |
| 3 | 1.82 ms | on_target | 388.00 us | 630.00 us | 802.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 41 | 1.07 ms | on_target | 350.00 us | 604.00 us | 117.00 us | 5428 | 5 | 5 | 8385 | 0 | 0 | 20105 |
| 11 | 1.08 ms | on_target | 322.00 us | 461.00 us | 294.00 us | 3123 | 9 | 9 | 25207 | 2 | 1 | 17709 |
| 102 | 724.00 us | on_target | 310.00 us | 344.00 us | 69.00 us | 3167 | 3 | 3 | 8758 | 2 | 2 | 14286 |
| 63 | 875.00 us | on_target | 268.00 us | 444.00 us | 162.00 us | 4479 | 6 | 6 | 13541 | 2 | 1 | 17805 |
| 8 | 771.00 us | on_target | 263.00 us | 398.00 us | 109.00 us | 2813 | 5 | 5 | 8815 | 1 | 0 | 16706 |
| 9 | 978.00 us | on_target | 260.00 us | 411.00 us | 306.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |
| 2 | 824.00 us | on_target | 258.00 us | 418.00 us | 147.00 us | 2968 | 6 | 6 | 12247 | 2 | 0 | 18127 |
| 50 | 929.00 us | on_target | 257.00 us | 501.00 us | 170.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 56 | 993.00 us | on_target | 257.00 us | 477.00 us | 258.00 us | 5157 | 10 | 10 | 20519 | 1 | 0 | 19243 |
| 13 | 1.00 ms | on_target | 256.00 us | 379.00 us | 364.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 53 | 962.00 us | on_target | 255.00 us | 498.00 us | 208.00 us | 5421 | 8 | 8 | 16169 | 1 | 0 | 20307 |
| 60 | 898.00 us | on_target | 255.00 us | 462.00 us | 180.00 us | 4761 | 6 | 6 | 15492 | 2 | 0 | 18562 |
| 111 | 938.00 us | on_target | 255.00 us | 485.00 us | 197.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
| 7 | 953.00 us | on_target | 254.00 us | 404.00 us | 294.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 |
| 108 | 846.00 us | on_target | 254.00 us | 406.00 us | 185.00 us | 3930 | 7 | 7 | 18933 | 3 | 2 | 16881 |
| 5 | 1.20 ms | on_target | 253.00 us | 596.00 us | 346.00 us | 2901 | 9 | 9 | 23413 | 2 | 0 | 18001 |
| 6 | 814.00 us | on_target | 253.00 us | 397.00 us | 162.00 us | 2692 | 5 | 5 | 16160 | 1 | 0 | 16975 |
| 64 | 770.00 us | on_target | 253.00 us | 425.00 us | 91.00 us | 4211 | 4 | 4 | 7817 | 1 | 1 | 16941 |

### Top Frames By `ccl_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 246.00 us | 661.00 us | 411.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 3 | 1.82 ms | on_target | 388.00 us | 630.00 us | 802.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 41 | 1.07 ms | on_target | 350.00 us | 604.00 us | 117.00 us | 5428 | 5 | 5 | 8385 | 0 | 0 | 20105 |
| 5 | 1.20 ms | on_target | 253.00 us | 596.00 us | 346.00 us | 2901 | 9 | 9 | 23413 | 2 | 0 | 18001 |
| 39 | 936.00 us | on_target | 244.00 us | 558.00 us | 133.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.03 ms | on_target | 239.00 us | 539.00 us | 249.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 987.00 us | on_target | 241.00 us | 537.00 us | 208.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 31 | 943.00 us | on_target | 239.00 us | 530.00 us | 174.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 29 | 922.00 us | on_target | 239.00 us | 526.00 us | 156.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 40 | 950.00 us | on_target | 241.00 us | 519.00 us | 189.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 30 | 995.00 us | on_target | 245.00 us | 515.00 us | 233.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 34 | 1.03 ms | on_target | 251.00 us | 513.00 us | 266.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 27 | 1.10 ms | on_target | 247.00 us | 511.00 us | 340.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 32 | 856.00 us | on_target | 239.00 us | 511.00 us | 105.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 35 | 954.00 us | on_target | 242.00 us | 506.00 us | 205.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 19 | 1.09 ms | on_target | 240.00 us | 503.00 us | 344.00 us | 4210 | 9 | 9 | 26825 | 2 | 1 | 19270 |
| 49 | 1.12 ms | on_target | 250.00 us | 502.00 us | 366.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 50 | 929.00 us | on_target | 257.00 us | 501.00 us | 170.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 36 | 991.00 us | on_target | 243.00 us | 499.00 us | 247.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 55 | 968.00 us | on_target | 252.00 us | 499.00 us | 216.00 us | 5482 | 9 | 9 | 18187 | 2 | 1 | 19908 |

### Top Frames By `roi_time`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 3 | 1.82 ms | on_target | 388.00 us | 630.00 us | 802.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 10 | 1.09 ms | on_target | 252.00 us | 426.00 us | 414.00 us | 3236 | 9 | 9 | 24033 | 2 | 0 | 17833 |
| 38 | 1.32 ms | on_target | 246.00 us | 661.00 us | 411.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 161 | 1.06 ms | on_target | 241.00 us | 426.00 us | 396.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 199 | 1.01 ms | on_target | 239.00 us | 375.00 us | 393.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 20 | 1.07 ms | on_target | 240.00 us | 448.00 us | 381.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 1.12 ms | on_target | 250.00 us | 502.00 us | 366.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 13 | 1.00 ms | on_target | 256.00 us | 379.00 us | 364.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 5 | 1.20 ms | on_target | 253.00 us | 596.00 us | 346.00 us | 2901 | 9 | 9 | 23413 | 2 | 0 | 18001 |
| 19 | 1.09 ms | on_target | 240.00 us | 503.00 us | 344.00 us | 4210 | 9 | 9 | 26825 | 2 | 1 | 19270 |
| 121 | 1.06 ms | on_target | 240.00 us | 476.00 us | 342.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 27 | 1.10 ms | on_target | 247.00 us | 511.00 us | 340.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 117 | 1.02 ms | on_target | 242.00 us | 444.00 us | 338.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 160 | 1.01 ms | on_target | 241.00 us | 427.00 us | 337.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 150 | 935.00 us | on_target | 241.00 us | 368.00 us | 325.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 163 | 961.00 us | on_target | 242.00 us | 401.00 us | 317.00 us | 4382 | 10 | 10 | 28709 | 1 | 0 | 16354 |
| 153 | 1.00 ms | on_target | 243.00 us | 444.00 us | 316.00 us | 5102 | 11 | 11 | 28666 | 3 | 0 | 18634 |
| 169 | 1.04 ms | on_target | 244.00 us | 491.00 us | 308.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 9 | 978.00 us | on_target | 260.00 us | 411.00 us | 306.00 us | 3014 | 10 | 10 | 24264 | 1 | 0 | 17250 |
| 116 | 991.00 us | on_target | 242.00 us | 445.00 us | 303.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |

### Top Frames By `merged_roi_area`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 121 | 1.06 ms | on_target | 240.00 us | 476.00 us | 342.00 us | 5549 | 12 | 8 | 57681 | 2 | 1 | 19949 |
| 3 | 1.82 ms | on_target | 388.00 us | 630.00 us | 802.00 us | 2748 | 13 | 13 | 51782 | 2 | 0 | 18003 |
| 117 | 1.02 ms | on_target | 242.00 us | 444.00 us | 338.00 us | 4876 | 9 | 8 | 45267 | 2 | 1 | 18552 |
| 124 | 1.02 ms | on_target | 243.00 us | 495.00 us | 284.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 130 | 914.00 us | on_target | 240.00 us | 390.00 us | 283.00 us | 3807 | 9 | 9 | 43921 | 3 | 2 | 15991 |
| 126 | 917.00 us | on_target | 241.00 us | 418.00 us | 257.00 us | 4549 | 7 | 7 | 42000 | 4 | 1 | 17284 |
| 116 | 991.00 us | on_target | 242.00 us | 445.00 us | 303.00 us | 5045 | 6 | 6 | 40701 | 0 | 0 | 18987 |
| 161 | 1.06 ms | on_target | 241.00 us | 426.00 us | 396.00 us | 4787 | 10 | 10 | 39430 | 3 | 1 | 17365 |
| 131 | 861.00 us | on_target | 246.00 us | 380.00 us | 234.00 us | 3487 | 7 | 6 | 38832 | 3 | 2 | 15155 |
| 199 | 1.01 ms | on_target | 239.00 us | 375.00 us | 393.00 us | 3426 | 12 | 12 | 38466 | 2 | 1 | 15871 |
| 160 | 1.01 ms | on_target | 241.00 us | 427.00 us | 337.00 us | 4995 | 9 | 8 | 35434 | 6 | 0 | 17533 |
| 13 | 1.00 ms | on_target | 256.00 us | 379.00 us | 364.00 us | 2970 | 9 | 9 | 35425 | 2 | 0 | 16921 |
| 157 | 947.00 us | on_target | 241.00 us | 406.00 us | 300.00 us | 4482 | 12 | 12 | 34474 | 5 | 0 | 16723 |
| 20 | 1.07 ms | on_target | 240.00 us | 448.00 us | 381.00 us | 4377 | 13 | 13 | 34001 | 3 | 1 | 19706 |
| 49 | 1.12 ms | on_target | 250.00 us | 502.00 us | 366.00 us | 5247 | 11 | 11 | 30573 | 2 | 1 | 20388 |
| 38 | 1.32 ms | on_target | 246.00 us | 661.00 us | 411.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 7 | 953.00 us | on_target | 254.00 us | 404.00 us | 294.00 us | 2854 | 10 | 10 | 30125 | 0 | 0 | 16830 |
| 150 | 935.00 us | on_target | 241.00 us | 368.00 us | 325.00 us | 3281 | 12 | 12 | 29676 | 2 | 1 | 15059 |
| 176 | 847.00 us | on_target | 242.00 us | 376.00 us | 228.00 us | 3424 | 9 | 9 | 29119 | 5 | 1 | 15847 |
| 169 | 1.04 ms | on_target | 244.00 us | 491.00 us | 308.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |

### Top Frames By `component_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 246.00 us | 661.00 us | 411.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 936.00 us | on_target | 244.00 us | 558.00 us | 133.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.03 ms | on_target | 239.00 us | 539.00 us | 249.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 29 | 922.00 us | on_target | 239.00 us | 526.00 us | 156.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 37 | 987.00 us | on_target | 241.00 us | 537.00 us | 208.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 31 | 943.00 us | on_target | 239.00 us | 530.00 us | 174.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 169 | 1.04 ms | on_target | 244.00 us | 491.00 us | 308.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 30 | 995.00 us | on_target | 245.00 us | 515.00 us | 233.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 40 | 950.00 us | on_target | 241.00 us | 519.00 us | 189.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 1.02 ms | on_target | 243.00 us | 495.00 us | 284.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 168 | 994.00 us | on_target | 247.00 us | 479.00 us | 267.00 us | 6113 | 10 | 10 | 25278 | 3 | 1 | 20310 |
| 32 | 856.00 us | on_target | 239.00 us | 511.00 us | 105.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 123 | 919.00 us | on_target | 241.00 us | 493.00 us | 184.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 170 | 918.00 us | on_target | 243.00 us | 476.00 us | 198.00 us | 6023 | 7 | 7 | 18873 | 3 | 1 | 19922 |
| 27 | 1.10 ms | on_target | 247.00 us | 511.00 us | 340.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 36 | 991.00 us | on_target | 243.00 us | 499.00 us | 247.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 171 | 977.00 us | on_target | 245.00 us | 463.00 us | 268.00 us | 5761 | 9 | 9 | 23900 | 2 | 2 | 19474 |
| 120 | 923.00 us | on_target | 242.00 us | 488.00 us | 192.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 35 | 954.00 us | on_target | 242.00 us | 506.00 us | 205.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 33 | 916.00 us | on_target | 246.00 us | 495.00 us | 174.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |

### Top Frames By `run_count`

| Frame | Total | Cause | Mask | CCL | ROI | Components | Prefiltered | ROIs | ROI Area | Quads | Detections | Runs |
| ---: | ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 38 | 1.32 ms | on_target | 246.00 us | 661.00 us | 411.00 us | 7905 | 13 | 13 | 30351 | 2 | 1 | 25644 |
| 39 | 936.00 us | on_target | 244.00 us | 558.00 us | 133.00 us | 7041 | 6 | 6 | 11430 | 2 | 0 | 23520 |
| 28 | 1.03 ms | on_target | 239.00 us | 539.00 us | 249.00 us | 6691 | 11 | 11 | 20305 | 2 | 0 | 23457 |
| 37 | 987.00 us | on_target | 241.00 us | 537.00 us | 208.00 us | 6489 | 9 | 9 | 17349 | 2 | 0 | 23186 |
| 29 | 922.00 us | on_target | 239.00 us | 526.00 us | 156.00 us | 6541 | 6 | 6 | 12074 | 1 | 1 | 22855 |
| 31 | 943.00 us | on_target | 239.00 us | 530.00 us | 174.00 us | 6480 | 7 | 7 | 13027 | 1 | 0 | 22591 |
| 30 | 995.00 us | on_target | 245.00 us | 515.00 us | 233.00 us | 6244 | 8 | 8 | 17452 | 0 | 0 | 22296 |
| 27 | 1.10 ms | on_target | 247.00 us | 511.00 us | 340.00 us | 5958 | 14 | 14 | 28606 | 2 | 1 | 22255 |
| 35 | 954.00 us | on_target | 242.00 us | 506.00 us | 205.00 us | 5691 | 10 | 10 | 16879 | 2 | 0 | 22236 |
| 32 | 856.00 us | on_target | 239.00 us | 511.00 us | 105.00 us | 6072 | 3 | 3 | 8390 | 0 | 0 | 22024 |
| 36 | 991.00 us | on_target | 243.00 us | 499.00 us | 247.00 us | 5786 | 11 | 11 | 21632 | 1 | 0 | 21869 |
| 34 | 1.03 ms | on_target | 251.00 us | 513.00 us | 266.00 us | 5598 | 8 | 8 | 22403 | 2 | 0 | 21715 |
| 33 | 916.00 us | on_target | 246.00 us | 495.00 us | 174.00 us | 5677 | 8 | 8 | 15495 | 3 | 0 | 21711 |
| 40 | 950.00 us | on_target | 241.00 us | 519.00 us | 189.00 us | 6196 | 8 | 8 | 16728 | 3 | 0 | 21649 |
| 124 | 1.02 ms | on_target | 243.00 us | 495.00 us | 284.00 us | 6118 | 8 | 8 | 44015 | 6 | 1 | 20882 |
| 169 | 1.04 ms | on_target | 244.00 us | 491.00 us | 308.00 us | 6277 | 12 | 12 | 29067 | 5 | 2 | 20835 |
| 123 | 919.00 us | on_target | 241.00 us | 493.00 us | 184.00 us | 6036 | 8 | 8 | 19225 | 3 | 2 | 20669 |
| 50 | 929.00 us | on_target | 257.00 us | 501.00 us | 170.00 us | 5312 | 7 | 7 | 13156 | 2 | 0 | 20612 |
| 120 | 923.00 us | on_target | 242.00 us | 488.00 us | 192.00 us | 5726 | 8 | 8 | 18190 | 0 | 0 | 20588 |
| 111 | 938.00 us | on_target | 255.00 us | 485.00 us | 197.00 us | 5562 | 5 | 5 | 19863 | 2 | 1 | 20479 |
