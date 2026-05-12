# Eidos calibration Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| solve_fixed_intrinsics | fixed-intrinsics calibration solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 191 ns | 0 | 10856544.50 | 1.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| solve_camera_calibration | camera calibration normal-equation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.02 us | 0 | 2038938.05 | 10.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| undistort_map | Brown-Conrady undistort map generation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.12 ms | 1 | 664.99 | 31.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| estimate_pose | planar pose estimation solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.27 us | 0 | 1626352.94 | 12.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| solve_stereo | stereo baseline parameter solve | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2 ns | 0 | 1036800000.00 | 20 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
