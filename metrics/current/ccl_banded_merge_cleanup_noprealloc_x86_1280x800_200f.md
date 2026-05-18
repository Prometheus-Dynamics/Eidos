# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- size: 1280x800
- frames: 200
- prefilter: roi_ccl=run_length_banded, mask_mode=box_local_high_pass, min_width=20, min_height=20, min_area=200, max_area=4294967295, min_extent_percent=0, max_extent_percent=100, min_aspect_x100=0, max_aspect_x100=4294967295, roi_pad=2, roi_pad_max=2, roi_pad_divisor=8, merge_gap=0, max_rois=18446744073709551615, mask_row_bands=1, ccl_bands=4

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 333.33 us | 324.73 us | 388.81 us | 742.57 us |
| mask_prep_column_init | 598 ns | 540 ns | 1.01 us | 2.37 us |
| mask_prep_column_update | 63.68 us | 62.35 us | 73.12 us | 93.63 us |
| mask_prep_threshold_rows | 222.08 us | 214.72 us | 272.74 us | 610.65 us |
| run_length_ccl_no_label_image | 3.40 ms | 3.35 ms | 4.36 ms | 4.88 ms |
| run_length_ccl_scan | 3.25 ms | 3.21 ms | 4.11 ms | 4.59 ms |
| run_length_ccl_finalize | 143.14 us | 127.16 us | 257.98 us | 384.10 us |
| run_length_row_scan | 470.56 us | 462.72 us | 576.66 us | 637.09 us |
| run_length_run_emit | 366.37 us | 363.39 us | 463.54 us | 532.62 us |
| run_length_overlap_resolve | 390.07 us | 384.14 us | 496.80 us | 554.69 us |
| run_length_component_stats | 412.85 us | 407.65 us | 524.10 us | 586.92 us |
| run_length_filter | 12.15 us | 11.68 us | 17.07 us | 22.82 us |
| run_length_final_compact | 130.98 us | 115.08 us | 240.97 us | 367.03 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_quad_candidates | 4.00 ms | 3.90 ms | 5.16 ms | 5.99 ms |
| roi_decode | 4.93 us | 4.70 us | 10.17 us | 14.20 us |
| roi_prefilter_candidate_decode_total | 4.01 ms | 3.91 ms | 5.17 ms | 6.00 ms |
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
| run_length_zero_overlap_runs | 3077 | 4920.71 | 8535 |
| run_length_single_overlap_runs | 9356 | 12149.55 | 16580 |
| run_length_multi_overlap_runs | 361 | 488.94 | 603 |
| run_length_unions | 454 | 622.70 | 765 |
| block2x2_runs | 0 | 0.00 | 0 |
| block_decision_tree_runs | 0 | 0.00 | 0 |
| run_length_scratch_bytes | 155296 | 339366.72 | 365696 |
| block2x2_scratch_bytes | 0 | 0.00 | 0 |
| block_decision_tree_scratch_bytes | 0 | 0.00 | 0 |
