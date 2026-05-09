# Eidos Metrics Coverage Gaps

This report lists catalog operations that have support metadata but do not yet have a support-matrix benchmark runner. Closing these rows is the main path to measuring the repo before architecture-specific acceleration work.

| Crate | Operation | Native Formats | Costly Formats | Gap |
| --- | --- | ---: | ---: | --- |
| draw | draw_primitives | 6 | 0 | runner missing |
| draw | overlay_mask | 6 | 0 | runner missing |
| draw | draw_contours | 6 | 0 | runner missing |
| draw | draw_detections | 6 | 0 | runner missing |
| draw | draw_component_labels | 6 | 0 | runner missing |
| draw | draw_pose_axes | 6 | 0 | runner missing |
| draw | draw_flow_vectors | 6 | 0 | runner missing |
| draw | draw_heat_map | 6 | 0 | runner missing |
| draw | draw_label_map | 6 | 0 | runner missing |
| draw | overlay_frame | 6 | 0 | runner missing |
| aruco | sample_bit_grid | 3 | 7 | runner missing |
| aruco | detect_and_decode_quads | 3 | 7 | runner missing |
| detectors | aruco_mask_prep | 3 | 7 | runner missing |
| detectors | find_candidate_quads | 2 | 0 | runner missing |
| detectors | detect_aruco | 6 | 2 | runner missing |
| contour | measure_contours | 0 | 0 | runner missing |
| contour | filter_contours | 0 | 0 | runner missing |
| contour | select_largest_contour | 0 | 0 | runner missing |
| contour | rank_contours | 0 | 0 | runner missing |
| contour | analyze_contours | 0 | 0 | runner missing |
| contour | convex_hull | 0 | 0 | runner missing |
| contour | convexity_defects | 0 | 0 | runner missing |
| contour | enclosing_circle | 0 | 0 | runner missing |
| contour | simplify_contours | 0 | 0 | runner missing |
| contour | extract_quads | 0 | 0 | runner missing |
| contour | shape_matching | 0 | 0 | runner missing |
| sampling | sample_grid | 0 | 0 | runner missing |
| sampling | extract_patch | 0 | 0 | runner missing |
| sampling | sample_remap | 0 | 0 | runner missing |
| calibration | solve_fixed_intrinsics | 0 | 0 | runner missing |
| calibration | solve_camera_calibration | 0 | 0 | runner missing |
| calibration | undistort_map | 0 | 0 | runner missing |
| calibration | estimate_pose | 0 | 0 | runner missing |
| calibration | solve_stereo | 0 | 0 | runner missing |
| temporal | smooth_detections | 0 | 0 | runner missing |
| temporal | smooth_observations | 0 | 0 | runner missing |
| temporal | smooth_pose_observations | 0 | 0 | runner missing |
| temporal | stabilize_tracks | 0 | 0 | runner missing |
| temporal | fuse_observations | 0 | 0 | runner missing |
| temporal | predict | 0 | 0 | runner missing |
| aruco | decode_quad | 0 | 0 | runner missing |
| aruco | estimate_tag_pose | 0 | 0 | runner missing |
| detectors | run_pipeline | 0 | 0 | runner missing |
