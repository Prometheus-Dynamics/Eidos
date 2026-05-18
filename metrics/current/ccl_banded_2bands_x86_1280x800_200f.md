# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- size: 1280x800
- frames: 200
- prefilter: roi_ccl=run_length_banded, mask_mode=box_local_high_pass, min_width=20, min_height=20, min_area=200, max_area=4294967295, min_extent_percent=0, max_extent_percent=100, min_aspect_x100=0, max_aspect_x100=4294967295, roi_pad=2, roi_pad_max=2, roi_pad_divisor=8, merge_gap=0, max_rois=18446744073709551615, mask_row_bands=1, ccl_bands=2

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 341.19 us | 330.19 us | 420.83 us | 700.36 us |
| mask_prep_column_init | 671 ns | 560 ns | 1.20 us | 2.26 us |
| mask_prep_column_update | 67.16 us | 64.15 us | 81.17 us | 123.60 us |
| mask_prep_threshold_rows | 225.10 us | 216.20 us | 278.08 us | 570.08 us |
| run_length_ccl_no_label_image | 3.47 ms | 3.44 ms | 4.35 ms | 5.16 ms |
| run_length_ccl_scan | 3.32 ms | 3.29 ms | 4.14 ms | 4.86 ms |
| run_length_ccl_finalize | 148.40 us | 142.74 us | 214.92 us | 302.00 us |
| run_length_row_scan | 481.25 us | 475.46 us | 595.08 us | 681.19 us |
| run_length_run_emit | 373.28 us | 368.36 us | 462.68 us | 552.84 us |
| run_length_overlap_resolve | 398.93 us | 394.27 us | 502.36 us | 589.86 us |
| run_length_component_stats | 421.16 us | 414.88 us | 531.82 us | 617.47 us |
| run_length_filter | 12.77 us | 12.30 us | 17.94 us | 29.85 us |
| run_length_final_compact | 135.63 us | 130.80 us | 199.78 us | 283.56 us |
| block2x2_run_length_ccl_no_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block2x2_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_quad_candidates | 4.13 ms | 4.08 ms | 5.36 ms | 6.69 ms |
| roi_decode | 5.71 us | 5.47 us | 11.22 us | 17.74 us |
| roi_prefilter_candidate_decode_total | 4.13 ms | 4.09 ms | 5.37 ms | 6.70 ms |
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
| run_length_zero_overlap_runs | 3061 | 4891.53 | 8474 |
| run_length_single_overlap_runs | 9372 | 12177.32 | 16636 |
| run_length_multi_overlap_runs | 364 | 490.36 | 603 |
| run_length_unions | 430 | 593.52 | 740 |
| block2x2_runs | 0 | 0.00 | 0 |
| block_decision_tree_runs | 0 | 0.00 | 0 |
| run_length_scratch_bytes | 188120 | 374786.48 | 403520 |
| block2x2_scratch_bytes | 0 | 0.00 | 0 |
| block_decision_tree_scratch_bytes | 0 | 0.00 | 0 |
