# Eidos calibration Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 155 ns | 0 | 13378064.52 | 1.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.02 us | 0 | 2040944.88 | 10.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.01 ms | 1 | 688.68 | 30.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.35 us | 0 | 1531462.33 | 13.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 162 ns | 0 | 12800000.00 | 1.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 806 ns | 0 | 2572704.71 | 8.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.01 ms | 1 | 689.73 | 30.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.29 us | 0 | 1601235.52 | 12.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 5 ns | 0 | 414720000.00 | 50 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 154 ns | 0 | 13464935.06 | 1.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 897 ns | 0 | 2311705.69 | 8.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.06 ms | 1 | 677.00 | 30.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.21 us | 0 | 1715136.48 | 12.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 161 ns | 0 | 12879503.11 | 1.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 908 ns | 0 | 2283700.44 | 9.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.10 ms | 1 | 669.04 | 30.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.24 us | 0 | 1672258.06 | 12.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 185 ns | 0 | 11208648.65 | 1.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 879 ns | 0 | 2359044.37 | 8.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.96 ms | 1 | 701.50 | 29.56 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.21 us | 0 | 1713719.01 | 12.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 744 ns | 0 | 2787096.77 | 7.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.03 us | 0 | 2009302.33 | 10.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.93 ms | 1 | 707.20 | 29.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.18 us | 0 | 1761767.20 | 11.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 177 ns | 0 | 11715254.24 | 1.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 981 ns | 0 | 2113761.47 | 9.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.94 ms | 1 | 705.23 | 29.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.29 us | 0 | 1612441.68 | 12.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 4 ns | 0 | 518400000.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
