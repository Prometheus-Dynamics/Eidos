# Eidos calibration Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 213 ns | 0 | 9735211.27 | 2.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.61 us | 0 | 1285554.87 | 16.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.94 ms | 1 | 704.95 | 29.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.24 us | 0 | 1668222.04 | 12.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5 ns | 0 | 414720000.00 | 50 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 153 ns | 0 | 13552941.18 | 1.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 808 ns | 0 | 2566336.63 | 8.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.02 ms | 1 | 687.43 | 30.16 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.25 us | 0 | 1658880.00 | 12.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 187 ns | 0 | 11088770.05 | 1.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 982 ns | 0 | 2111608.96 | 9.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.00 ms | 1 | 690.14 | 30.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.17 us | 0 | 1770794.19 | 11.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5 ns | 0 | 414720000.00 | 50 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 201 ns | 0 | 10316417.91 | 2.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 921 ns | 0 | 2251465.80 | 9.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.95 ms | 1 | 702.18 | 29.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.22 us | 0 | 1696890.34 | 12.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6 ns | 0 | 345600000.00 | 60 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 150 ns | 0 | 13824000.00 | 1.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 884 ns | 0 | 2345701.36 | 8.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.01 ms | 1 | 688.32 | 30.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.27 us | 0 | 1627629.51 | 12.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5 ns | 0 | 414720000.00 | 50 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 151 ns | 0 | 13732450.33 | 1.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.10 us | 0 | 1876561.09 | 11.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.95 ms | 1 | 703.07 | 29.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.18 us | 0 | 1763265.31 | 11.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5 ns | 0 | 414720000.00 | 50 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 148 ns | 0 | 14010810.81 | 1.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 938 ns | 0 | 2210660.98 | 9.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.94 ms | 1 | 705.30 | 29.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.21 us | 0 | 1712303.88 | 12.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5 ns | 0 | 414720000.00 | 50 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
