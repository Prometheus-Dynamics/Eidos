# ArUco Stage Breakdown

- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- dictionary: `AprilTag36h11`
- backend_features: `neon`
- contour_algorithm: `SuzukiAbeCcompBorderFollowing`
- size: 1280x800
- frames: 200

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| mask_prep_adaptive_mean_invert | 298.72 us | 295.90 us | 306.17 us | 661.00 us |
| contour_trace | 3.85 ms | 3.63 ms | 5.17 ms | 5.92 ms |
| contour_background_mark | 0 ns | 0 ns | 0 ns | 0 ns |
| contour_label_setup | 982.02 us | 684.87 us | 2.10 ms | 2.83 ms |
| contour_raster_scan_border_follow | 2.78 ms | 2.73 ms | 3.31 ms | 3.86 ms |
| candidate_filter_approx_poly | 601.11 us | 592.01 us | 707.31 us | 800.57 us |
| candidate_source_total | 4.45 ms | 4.27 ms | 5.84 ms | 6.48 ms |
| decode_all_candidates | 877.83 us | 859.32 us | 1.26 ms | 1.44 ms |
| detector_total | 5.86 ms | 5.68 ms | 7.18 ms | 8.66 ms |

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
