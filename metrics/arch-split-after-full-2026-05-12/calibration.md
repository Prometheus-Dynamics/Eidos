# Eidos calibration Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 160 ns | 0 | 12960000.00 | 1.60 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 974 ns | 0 | 2128952.77 | 9.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.95 ms | 1 | 702.99 | 29.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.27 us | 0 | 1636621.94 | 12.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 144 ns | 0 | 14400000.00 | 1.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 824 ns | 0 | 2516504.85 | 8.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.94 ms | 1 | 704.52 | 29.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.21 us | 0 | 1715136.48 | 12.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3 ns | 0 | 691200000.00 | 30 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 161 ns | 0 | 12879503.11 | 1.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.04 us | 0 | 1995765.16 | 10.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.96 ms | 1 | 701.09 | 29.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.16 us | 0 | 1792221.26 | 11.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 162 ns | 0 | 12800000.00 | 1.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 871 ns | 0 | 2380711.83 | 8.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.96 ms | 1 | 701.19 | 29.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.20 us | 0 | 1730884.81 | 11.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5 ns | 0 | 414720000.00 | 50 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 163 ns | 0 | 12721472.39 | 1.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 983 ns | 0 | 2109460.83 | 9.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.95 ms | 1 | 702.06 | 29.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.27 us | 0 | 1631471.28 | 12.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 170 ns | 0 | 12197647.06 | 1.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 953 ns | 0 | 2175865.69 | 9.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.99 ms | 1 | 694.10 | 29.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.20 us | 0 | 1733779.26 | 11.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 200 ns | 0 | 10368000.00 | 2.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 939 ns | 0 | 2208306.71 | 9.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.96 ms | 1 | 699.89 | 29.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.59 us | 0 | 1305793.45 | 15.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3 ns | 0 | 691200000.00 | 30 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
