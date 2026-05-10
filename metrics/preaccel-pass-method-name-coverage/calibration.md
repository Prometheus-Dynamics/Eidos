# Eidos calibration Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 32x32 | 1 | 590 ns | 0 | 1735.59 | 590 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 32x32 | 1 | 1.59 us | 1 | 644.03 | 1.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 32x32 | 1 | 53.26 us | 52 | 19.23 | 53.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 32x32 | 1 | 5.14 us | 5 | 199.22 | 5.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 32x32 | 1 | 40 ns | 0 | 25600.00 | 40 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
