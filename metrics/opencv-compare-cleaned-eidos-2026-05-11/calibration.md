# Eidos calibration Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 60 | 79 ns | 0 | 26248101.27 | 4.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 60 | 656 ns | 0 | 3160975.61 | 39.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 60 | 3.08 ms | 1 | 674.02 | 184.59 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 60 | 1.06 us | 0 | 1958073.65 | 63.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 60 | 0 ns | 0 | n/a | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
