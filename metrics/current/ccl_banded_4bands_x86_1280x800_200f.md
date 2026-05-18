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
| mask_prep_adaptive_mean_invert | 330.00 us | 322.33 us | 392.05 us | 692.48 us |
| mask_prep_column_init | 541 ns | 470 ns | 930 ns | 1.84 us |
| mask_prep_column_update | 63.97 us | 62.27 us | 71.54 us | 120.49 us |
| mask_prep_threshold_rows | 218.70 us | 212.28 us | 262.69 us | 565.68 us |
| run_length_ccl_no_label_image | 3.40 ms | 3.35 ms | 4.37 ms | 5.20 ms |
| run_length_ccl_scan | 3.25 ms | 3.22 ms | 4.13 ms | 4.85 ms |
| run_length_ccl_finalize | 145.06 us | 134.67 us | 235.91 us | 346.45 us |
| run_length_row_scan | 470.88 us | 464.46 us | 585.63 us | 670.65 us |
| run_length_run_emit | 365.50 us | 362.00 us | 466.05 us | 567.25 us |
| run_length_overlap_resolve | 387.54 us | 382.07 us | 497.70 us | 582.50 us |
| run_length_component_stats | 414.17 us | 409.02 us | 530.34 us | 621.11 us |
| run_length_filter | 11.99 us | 11.88 us | 16.67 us | 21.46 us |
| run_length_final_compact | 133.06 us | 123.63 us | 219.21 us | 324.99 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_quad_candidates | 3.96 ms | 3.89 ms | 5.21 ms | 5.86 ms |
| roi_decode | 5.13 us | 4.49 us | 10.84 us | 19.84 us |
| roi_prefilter_candidate_decode_total | 3.97 ms | 3.89 ms | 5.22 ms | 5.87 ms |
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
