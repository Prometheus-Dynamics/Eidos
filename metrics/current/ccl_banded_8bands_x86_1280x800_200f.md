# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- size: 1280x800
- frames: 200
- prefilter: roi_ccl=run_length_banded, mask_mode=box_local_high_pass, min_width=20, min_height=20, min_area=200, max_area=4294967295, min_extent_percent=0, max_extent_percent=100, min_aspect_x100=0, max_aspect_x100=4294967295, roi_pad=2, roi_pad_max=2, roi_pad_divisor=8, merge_gap=0, max_rois=18446744073709551615, mask_row_bands=1, ccl_bands=8

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 335.98 us | 326.95 us | 393.10 us | 742.04 us |
| mask_prep_column_init | 680 ns | 590 ns | 1.17 us | 4.25 us |
| mask_prep_column_update | 65.50 us | 63.98 us | 75.38 us | 125.68 us |
| mask_prep_threshold_rows | 221.96 us | 214.37 us | 275.50 us | 609.58 us |
| run_length_ccl_no_label_image | 3.48 ms | 3.46 ms | 4.28 ms | 5.24 ms |
| run_length_ccl_scan | 3.30 ms | 3.28 ms | 4.07 ms | 4.87 ms |
| run_length_ccl_finalize | 175.58 us | 168.28 us | 259.26 us | 367.58 us |
| run_length_row_scan | 477.53 us | 474.27 us | 580.77 us | 681.84 us |
| run_length_run_emit | 370.50 us | 366.16 us | 461.93 us | 554.54 us |
| run_length_overlap_resolve | 394.62 us | 391.52 us | 491.09 us | 587.69 us |
| run_length_component_stats | 418.86 us | 415.39 us | 516.75 us | 620.33 us |
| run_length_filter | 12.45 us | 12.21 us | 17.60 us | 22.93 us |
| run_length_final_compact | 163.13 us | 156.44 us | 242.05 us | 345.31 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_quad_candidates | 4.10 ms | 4.03 ms | 5.42 ms | 6.27 ms |
| roi_decode | 5.73 us | 5.47 us | 11.39 us | 14.97 us |
| roi_prefilter_candidate_decode_total | 4.11 ms | 4.04 ms | 5.42 ms | 6.28 ms |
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
| run_length_zero_overlap_runs | 3137 | 4988.82 | 8616 |
| run_length_single_overlap_runs | 9318 | 12083.91 | 16502 |
| run_length_multi_overlap_runs | 359 | 486.46 | 601 |
| run_length_unions | 503 | 690.82 | 856 |
| block2x2_runs | 0 | 0.00 | 0 |
| block_decision_tree_runs | 0 | 0.00 | 0 |
| run_length_scratch_bytes | 141600 | 315606.08 | 339584 |
| block2x2_scratch_bytes | 0 | 0.00 | 0 |
| block_decision_tree_scratch_bytes | 0 | 0.00 | 0 |
