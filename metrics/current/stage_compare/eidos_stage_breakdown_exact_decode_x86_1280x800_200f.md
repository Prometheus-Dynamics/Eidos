# ArUco Stage Breakdown

- source: `metrics/current/stage_compare/input/recording_7d7ca24f_1280x800_gray_200f.raw`
- dictionary: `AprilTag36h11`
- backend_features: `neon`
- contour_algorithm: `SuzukiAbeCcompBorderFollowing`
- size: 1280x800
- frames: 200

| Stage | Avg | P50 | P95 | Max |
| --- | ---: | ---: | ---: | ---: |
| mask_prep_adaptive_mean_invert | 307.49 us | 295.99 us | 367.14 us | 665.27 us |
| contour_trace | 3.87 ms | 3.69 ms | 4.94 ms | 6.45 ms |
| contour_background_mark | 0 ns | 0 ns | 0 ns | 0 ns |
| contour_label_setup | 811.91 us | 686.38 us | 1.63 ms | 3.05 ms |
| contour_raster_scan_border_follow | 2.96 ms | 2.87 ms | 3.66 ms | 4.29 ms |
| candidate_filter_approx_poly | 609.18 us | 597.72 us | 716.66 us | 911.79 us |
| candidate_source_total | 4.48 ms | 4.31 ms | 5.51 ms | 7.05 ms |
| decode_all_candidates | 595.19 us | 589.05 us | 840.05 us | 1.05 ms |
| detector_total | 5.61 ms | 5.47 ms | 6.81 ms | 8.68 ms |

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
