# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- size: 1280x800
- frames: 200
- prefilter: roi_ccl=run_length_banded, mask_mode=box_local_high_pass, min_width=20, min_height=20, min_area=200, max_area=4294967295, min_extent_percent=0, max_extent_percent=100, min_aspect_x100=0, max_aspect_x100=4294967295, roi_pad=2, roi_pad_max=2, roi_pad_divisor=8, merge_gap=0, max_rois=18446744073709551615, mask_row_bands=1, ccl_bands=3

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 345.17 us | 330.38 us | 422.17 us | 718.55 us |
| mask_prep_column_init | 696 ns | 620 ns | 1.21 us | 2.62 us |
| mask_prep_column_update | 67.04 us | 64.08 us | 80.34 us | 135.99 us |
| mask_prep_threshold_rows | 229.11 us | 216.41 us | 290.39 us | 588.13 us |
| run_length_ccl_no_label_image | 3.47 ms | 3.42 ms | 4.41 ms | 5.08 ms |
| run_length_ccl_scan | 3.32 ms | 3.29 ms | 4.14 ms | 4.79 ms |
| run_length_ccl_finalize | 148.37 us | 135.93 us | 252.27 us | 339.21 us |
| run_length_row_scan | 481.79 us | 474.84 us | 596.06 us | 671.34 us |
| run_length_run_emit | 373.98 us | 370.54 us | 468.00 us | 542.62 us |
| run_length_overlap_resolve | 398.68 us | 393.08 us | 502.09 us | 582.45 us |
| run_length_component_stats | 421.72 us | 415.39 us | 526.30 us | 611.53 us |
| run_length_filter | 12.63 us | 12.16 us | 18.40 us | 26.55 us |
| run_length_final_compact | 135.74 us | 124.45 us | 233.87 us | 312.81 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_quad_candidates | 4.13 ms | 4.07 ms | 5.54 ms | 6.35 ms |
| roi_decode | 5.97 us | 5.55 us | 14.53 us | 19.59 us |
| roi_prefilter_candidate_decode_total | 4.13 ms | 4.07 ms | 5.55 ms | 6.36 ms |
| bbox_direct_decode_total | 0 ns | 0 ns | 0 ns | 0 ns |

| Count | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| full_detector_candidate_quads | 0 | 0.00 | 0 |
| full_detector_detections | 0 | 0.00 | 0 |
| run_length_components | 2593 | 4355.54 | 7905 |
| block2x2_components | 0 | 0.00 | 0 |
| block_decision_tree_components | 0 | 0.00 | 0 |
| run_length_prefiltered | 27 | 46.95 | 60 |
| block2x2_prefiltered | 0 | 0.00 | 0 |
| block_decision_tree_prefiltered | 0 | 0.00 | 0 |
| merged_roi_count | 23 | 40.16 | 53 |
| merged_roi_area_pixels | 260957 | 483624.73 | 787914 |
| roi_candidate_quads | 0 | 2.31 | 8 |
| roi_detections | 0 | 0.55 | 4 |
| bbox_candidate_quads | 0 | 0.00 | 0 |
| bbox_detections | 0 | 0.00 | 0 |
| rejected_width | 2544 | 4308.59 | 7853 |
| rejected_height | 0 | 0.00 | 0 |
| rejected_area_low | 0 | 0.00 | 0 |
| rejected_area_high | 0 | 0.00 | 0 |
| rejected_extent_low | 0 | 0.00 | 0 |
| rejected_extent_high | 0 | 0.00 | 0 |
| rejected_aspect | 0 | 0.00 | 0 |
| run_length_runs | 13195 | 17559.20 | 25644 |
| run_length_zero_overlap_runs | 3067 | 4916.12 | 8508 |
| run_length_single_overlap_runs | 9355 | 12153.54 | 16601 |
| run_length_multi_overlap_runs | 363 | 489.54 | 603 |
| run_length_unions | 454 | 618.11 | 763 |
| block2x2_runs | 0 | 0.00 | 0 |
| block_decision_tree_runs | 0 | 0.00 | 0 |
| run_length_scratch_bytes | 161668 | 329610.36 | 350896 |
| block2x2_scratch_bytes | 0 | 0.00 | 0 |
| block_decision_tree_scratch_bytes | 0 | 0.00 | 0 |
