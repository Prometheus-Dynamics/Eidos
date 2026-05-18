# ArUco Component Prefilter Primitive Metrics

- algorithm: `box_local_high_pass_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- size: 1280x800
- frames: 200
- prefilter: roi_ccl=block2x2, mask_mode=box_local_high_pass, min_width=20, min_height=20, min_area=200, max_area=4294967295, min_extent_percent=0, max_extent_percent=100, min_aspect_x100=0, max_aspect_x100=4294967295, roi_pad=2, roi_pad_max=2, roi_pad_divisor=8, merge_gap=0, max_rois=18446744073709551615, mask_row_bands=1

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 330.92 us | 326.04 us | 372.01 us | 698.57 us |
| mask_prep_column_init | 501 ns | 450 ns | 830 ns | 1.47 us |
| mask_prep_column_update | 63.55 us | 62.71 us | 69.15 us | 90.71 us |
| mask_prep_threshold_rows | 219.97 us | 214.37 us | 255.13 us | 580.60 us |
| run_length_ccl_no_label_image | 393.30 us | 387.66 us | 467.64 us | 613.70 us |
| run_length_ccl_scan | 372.17 us | 365.69 us | 444.75 us | 578.49 us |
| run_length_ccl_finalize | 20.68 us | 20.24 us | 28.43 us | 34.83 us |
| block2x2_run_length_ccl_no_label_image | 1.12 ms | 1.11 ms | 1.29 ms | 1.44 ms |
| block2x2_ccl_scan | 916.80 us | 913.60 us | 1.05 ms | 1.14 ms |
| block2x2_ccl_finalize | 187.45 us | 184.18 us | 245.85 us | 313.99 us |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_quad_candidates | 4.00 ms | 3.88 ms | 5.21 ms | 5.98 ms |
| roi_decode | 4.71 us | 4.41 us | 10.95 us | 22.10 us |
| roi_prefilter_candidate_decode_total | 4.01 ms | 3.88 ms | 5.22 ms | 5.99 ms |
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
