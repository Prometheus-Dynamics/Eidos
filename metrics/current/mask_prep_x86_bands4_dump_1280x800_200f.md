# ArUco Component Prefilter Primitive Metrics

- algorithm: `adaptive_mean_mask_then_run_length_components`
- purpose: measure reusable row-run CCL as a contour-avoidance candidate prefilter, then run existing Suzuki-Abe ROI quad extraction only on surviving components.
- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- size: 1280x800
- frames: 200
- prefilter: roi_ccl=block2x2, min_width=20, min_height=20, min_area=200, max_area=4294967295, min_extent_percent=0, max_extent_percent=100, min_aspect_x100=0, max_aspect_x100=4294967295, roi_pad=2, roi_pad_max=2, roi_pad_divisor=8, merge_gap=0, max_rois=18446744073709551615, mask_row_bands=4

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| full_detector_suzuki_external | 0 ns | 0 ns | 0 ns | 0 ns |
| mask_prep_adaptive_mean_invert | 338.96 us | 328.10 us | 399.58 us | 746.39 us |
| mask_prep_column_init | 1.64 us | 1.49 us | 2.27 us | 6.96 us |
| mask_prep_column_update | 59.50 us | 57.96 us | 70.29 us | 106.23 us |
| mask_prep_threshold_rows | 224.81 us | 215.66 us | 280.15 us | 609.90 us |
| run_length_ccl_no_label_image | 399.94 us | 394.30 us | 501.88 us | 620.51 us |
| run_length_ccl_scan | 378.33 us | 372.49 us | 472.50 us | 584.10 us |
| run_length_ccl_finalize | 20.91 us | 20.69 us | 28.95 us | 37.13 us |
| block2x2_run_length_ccl_no_label_image | 1.18 ms | 1.16 ms | 1.39 ms | 1.81 ms |
| block2x2_ccl_scan | 969.72 us | 962.94 us | 1.10 ms | 1.51 ms |
| block2x2_ccl_finalize | 199.83 us | 193.29 us | 261.86 us | 362.17 us |
| block_decision_tree_ccl_label_image | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_scan | 0 ns | 0 ns | 0 ns | 0 ns |
| block_decision_tree_ccl_finalize | 0 ns | 0 ns | 0 ns | 0 ns |
| roi_suzuki_quad_candidates | 4.31 ms | 4.20 ms | 5.57 ms | 6.48 ms |
| roi_decode | 5.20 us | 4.59 us | 11.65 us | 21.53 us |
| roi_prefilter_candidate_decode_total | 4.32 ms | 4.21 ms | 5.57 ms | 6.49 ms |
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
