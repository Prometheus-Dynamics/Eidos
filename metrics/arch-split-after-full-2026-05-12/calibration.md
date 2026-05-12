# Eidos calibration Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 159 ns | 0 | 13041509.43 | 1.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 963 ns | 0 | 2153271.03 | 9.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.94 ms | 1 | 704.46 | 29.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.26 us | 0 | 1643106.18 | 12.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 197 ns | 0 | 10525888.32 | 1.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 919 ns | 0 | 2256365.61 | 9.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.02 ms | 1 | 686.36 | 30.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.37 us | 0 | 1518008.78 | 13.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 163 ns | 0 | 12721472.39 | 1.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.04 us | 0 | 1991930.84 | 10.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.97 ms | 1 | 697.63 | 29.72 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.23 us | 0 | 1681751.82 | 12.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 14 ns | 0 | 148114285.71 | 140 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 139 ns | 0 | 14917985.61 | 1.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 863 ns | 0 | 2402781.00 | 8.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.94 ms | 1 | 705.30 | 29.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.24 us | 0 | 1666881.03 | 12.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 153 ns | 0 | 13552941.18 | 1.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.00 us | 0 | 2069461.08 | 10.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.96 ms | 1 | 700.32 | 29.61 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.29 us | 0 | 1611188.81 | 12.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 157 ns | 0 | 13207643.31 | 1.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 927 ns | 0 | 2236893.20 | 9.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.96 ms | 1 | 699.92 | 29.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.20 us | 0 | 1723690.77 | 12.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 150 ns | 0 | 13824000.00 | 1.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 982 ns | 0 | 2111608.96 | 9.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.07 ms | 1 | 675.14 | 30.71 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.24 us | 0 | 1669565.22 | 12.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
