# ArUco Stage Breakdown

- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- dictionary: `AprilTag36h11`
- backend_features: `neon`
- contour_algorithm: `SuzukiAbeCcompBorderFollowing`
- size: 1280x800
- frames: 200

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| mask_prep_adaptive_mean_invert | 321.93 us | 313.71 us | 383.24 us | 678.61 us |
| contour_trace | 3.72 ms | 3.51 ms | 5.09 ms | 5.70 ms |
| contour_background_mark | 0 ns | 0 ns | 0 ns | 0 ns |
| contour_label_setup | 595.24 us | 471.59 us | 1.64 ms | 2.03 ms |
| contour_raster_scan_border_follow | 3.03 ms | 2.93 ms | 3.88 ms | 4.73 ms |
| candidate_filter_approx_poly | 610.32 us | 594.83 us | 724.03 us | 849.39 us |
| candidate_source_total | 4.33 ms | 4.14 ms | 5.73 ms | 6.36 ms |
| decode_all_candidates | 613.45 us | 600.15 us | 866.74 us | 1.01 ms |
| detector_total | 5.72 ms | 5.56 ms | 7.00 ms | 8.28 ms |

| Count | Min | Avg | Max |
| --- | ---: | ---: | ---: |
| contours | 2310 | 3882.60 | 7082 |
| contour_points | 43957 | 55093.90 | 69757 |
| candidate_quads | 25 | 46.63 | 77 |
| accepted_quads | 25 | 46.63 | 77 |
| rejected_contours | 2254 | 3835.97 | 7012 |
| reject_below_min_points | 930 | 2020.31 | 3772 |
| reject_below_min_bounds | 762 | 1357.79 | 2570 |
| reject_approximation_not_four | 270 | 375.42 | 580 |
| reject_non_convex | 46 | 79.67 | 140 |
| reject_degenerate_area | 0 | 2.79 | 10 |
| decode_rejected | 23 | 45.70 | 76 |
| decode_sampler_out_of_bounds | 0 | 0.00 | 0 |
| decode_reject_too_many_corrections | 23 | 45.70 | 76 |
| decode_reject_empty_dictionary | 0 | 0.00 | 0 |
| decode_reject_wrong_size | 0 | 0.00 | 0 |
| decode_output_capacity_bytes | 3000 | 5595.00 | 6000 |
| decode_packed_marker_scratch_bytes | 7 | 7.00 | 7 |
| mask_foreground_pixels | 56505 | 70606.82 | 81472 |
| detections | 0 | 0.94 | 2 |
