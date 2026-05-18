# ArUco Component Prefilter Primitive Metrics

- algorithm: `adaptive_mean_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- size: 1280x800
- frames: 200
- prefilter: roi_ccl=block2x2, mask_mode=adaptive_mean, min_width=20, min_height=20, min_area=200, max_area=4294967295, min_extent_percent=0, max_extent_percent=100, min_aspect_x100=0, max_aspect_x100=4294967295, roi_pad=2, roi_pad_max=2, roi_pad_divisor=8, merge_gap=0, max_rois=18446744073709551615, mask_row_bands=1

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 331.08 us | 326.00 us | 352.01 us | 742.56 us |
| mask_prep_column_init | 445 ns | 400 ns | 680 ns | 2.14 us |
| mask_prep_column_update | 63.39 us | 62.80 us | 68.78 us | 92.10 us |
| mask_prep_threshold_rows | 220.34 us | 215.62 us | 233.26 us | 601.09 us |
| run_length_ccl_no_label_image | 395.94 us | 392.61 us | 486.26 us | 619.21 us |
| run_length_ccl_scan | 374.65 us | 370.67 us | 457.42 us | 577.08 us |
| run_length_ccl_finalize | 20.87 us | 20.47 us | 28.65 us | 41.48 us |
| block2x2_run_length_ccl_no_label_image | 1.12 ms | 1.10 ms | 1.34 ms | 1.78 ms |
| block2x2_ccl_scan | 916.18 us | 908.02 us | 1.07 ms | 1.46 ms |
| block2x2_ccl_finalize | 191.64 us | 187.96 us | 257.03 us | 299.86 us |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_quad_candidates | 4.00 ms | 3.93 ms | 5.23 ms | 6.04 ms |
| roi_decode | 4.46 us | 3.95 us | 9.79 us | 13.77 us |
| roi_prefilter_candidate_decode_total | 4.01 ms | 3.94 ms | 5.24 ms | 6.05 ms |
| bbox_direct_decode_total | 0 ns | 0 ns | 0 ns | 0 ns |

| Count | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| full_detector_candidate_quads | 0 | 0.00 | 0 |
| full_detector_detections | 0 | 0.00 | 0 |
| run_length_components | 2593 | 4355.54 | 7905 |
| block2x2_components | 2593 | 4355.54 | 7905 |
| block_decision_tree_components | 0 | 0.00 | 0 |
| run_length_prefiltered | 27 | 46.95 | 60 |
| block2x2_prefiltered | 27 | 46.95 | 60 |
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
| run_length_zero_overlap_runs | 3042 | 4874.64 | 8456 |
| run_length_single_overlap_runs | 9384 | 12193.57 | 16653 |
| run_length_multi_overlap_runs | 364 | 491.00 | 604 |
| run_length_unions | 420 | 576.62 | 721 |
| block2x2_runs | 13195 | 17559.20 | 25644 |
| block_decision_tree_runs | 0 | 0.00 | 0 |
| run_length_scratch_bytes | 59648 | 205469.44 | 232448 |
| block2x2_scratch_bytes | 700628 | 860307.86 | 876968 |
| block_decision_tree_scratch_bytes | 0 | 0.00 | 0 |
