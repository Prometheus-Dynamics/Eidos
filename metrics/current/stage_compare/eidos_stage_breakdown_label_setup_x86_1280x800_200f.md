# ArUco Stage Breakdown

- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- dictionary: `AprilTag36h11`
- backend_features: `neon`
- contour_algorithm: `SuzukiAbeCcompBorderFollowing`
- size: 1280x800
- frames: 200

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| mask_prep_adaptive_mean_invert | 305.52 us | 301.45 us | 338.90 us | 682.20 us |
| contour_trace | 4.50 ms | 4.36 ms | 5.52 ms | 6.43 ms |
| contour_background_mark | 0 ns | 0 ns | 0 ns | 0 ns |
| contour_label_setup | 761.05 us | 682.18 us | 1.45 ms | 1.81 ms |
| contour_raster_scan_border_follow | 3.65 ms | 3.56 ms | 4.66 ms | 5.06 ms |
| candidate_filter_approx_poly | 603.33 us | 592.50 us | 720.88 us | 826.83 us |
| candidate_source_total | 5.10 ms | 4.96 ms | 6.21 ms | 7.19 ms |
| decode_all_candidates | 864.39 us | 843.36 us | 1.22 ms | 1.48 ms |
| detector_total | 6.50 ms | 6.40 ms | 7.77 ms | 9.51 ms |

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
