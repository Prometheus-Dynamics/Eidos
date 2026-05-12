# Eidos calibration Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 162 ns | 0 | 12800000.00 | 1.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.10 us | 0 | 1886806.19 | 10.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.14 ms | 1 | 659.87 | 31.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.28 us | 0 | 1616212.00 | 12.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3 ns | 0 | 691200000.00 | 30 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
