# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- size: 1280x800
- frames: 200
- prefilter: roi_ccl=run_length_banded, mask_mode=box_local_high_pass, min_width=20, min_height=20, min_area=200, max_area=4294967295, min_extent_percent=0, max_extent_percent=100, min_aspect_x100=0, max_aspect_x100=4294967295, roi_pad=2, roi_pad_max=2, roi_pad_divisor=8, merge_gap=0, max_rois=18446744073709551615, mask_row_bands=1, ccl_bands=6

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 335.15 us | 327.20 us | 382.59 us | 702.60 us |
| mask_prep_column_init | 581 ns | 500 ns | 990 ns | 2.15 us |
| mask_prep_column_update | 65.17 us | 63.62 us | 73.07 us | 119.64 us |
| mask_prep_threshold_rows | 221.93 us | 214.82 us | 265.06 us | 582.00 us |
| run_length_ccl_no_label_image | 3.46 ms | 3.42 ms | 4.37 ms | 5.05 ms |
| run_length_ccl_scan | 3.29 ms | 3.26 ms | 4.16 ms | 4.70 ms |
| run_length_ccl_finalize | 166.33 us | 162.04 us | 250.67 us | 345.17 us |
| run_length_row_scan | 476.79 us | 472.26 us | 591.34 us | 654.59 us |
| run_length_run_emit | 370.04 us | 368.43 us | 467.04 us | 526.62 us |
| run_length_overlap_resolve | 394.44 us | 391.57 us | 501.00 us | 566.44 us |
| run_length_component_stats | 417.01 us | 414.92 us | 528.04 us | 616.45 us |
| run_length_filter | 12.39 us | 11.92 us | 17.53 us | 31.37 us |
| run_length_final_compact | 153.94 us | 151.26 us | 235.18 us | 324.96 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_quad_candidates | 4.05 ms | 3.99 ms | 5.18 ms | 6.20 ms |
| roi_decode | 5.76 us | 5.40 us | 13.01 us | 17.12 us |
| roi_prefilter_candidate_decode_total | 4.06 ms | 4.00 ms | 5.19 ms | 6.21 ms |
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
| run_length_zero_overlap_runs | 3105 | 4957.19 | 8571 |
| run_length_single_overlap_runs | 9321 | 12113.89 | 16541 |
| run_length_multi_overlap_runs | 362 | 488.13 | 602 |
| run_length_unions | 488 | 659.17 | 812 |
| block2x2_runs | 0 | 0.00 | 0 |
| block_decision_tree_runs | 0 | 0.00 | 0 |
| run_length_scratch_bytes | 155608 | 315810.16 | 338272 |
| block2x2_scratch_bytes | 0 | 0.00 | 0 |
| block_decision_tree_scratch_bytes | 0 | 0.00 | 0 |
