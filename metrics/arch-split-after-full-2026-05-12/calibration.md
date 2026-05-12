# Eidos calibration Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 186 ns | 0 | 11148387.10 | 1.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.11 us | 0 | 1861400.36 | 11.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.06 ms | 1 | 676.83 | 30.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.24 us | 0 | 1670910.56 | 12.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 148 ns | 0 | 14010810.81 | 1.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 820 ns | 0 | 2528780.49 | 8.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.94 ms | 1 | 704.63 | 29.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.29 us | 0 | 1612441.68 | 12.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 206 ns | 0 | 10066019.42 | 2.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.04 us | 0 | 1986206.90 | 10.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.08 ms | 1 | 673.42 | 30.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.24 us | 0 | 1670910.56 | 12.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 195 ns | 0 | 10633846.15 | 1.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 934 ns | 0 | 2220128.48 | 9.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.94 ms | 1 | 704.17 | 29.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.28 us | 0 | 1622535.21 | 12.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3 ns | 0 | 691200000.00 | 30 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 133 ns | 0 | 15590977.44 | 1.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 914 ns | 0 | 2268708.97 | 9.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.04 ms | 1 | 682.53 | 30.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.24 us | 0 | 1669565.22 | 12.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 165 ns | 0 | 12567272.73 | 1.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 944 ns | 0 | 2196610.17 | 9.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.95 ms | 1 | 702.00 | 29.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.17 us | 0 | 1769283.28 | 11.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 150 ns | 0 | 13824000.00 | 1.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 948 ns | 0 | 2187341.77 | 9.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.95 ms | 1 | 702.36 | 29.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.34 us | 0 | 1550934.93 | 13.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
