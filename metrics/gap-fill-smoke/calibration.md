# Eidos calibration Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| solve_fixed_intrinsics | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 380 ns | 0 | 2694.74 | 380 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| solve_camera_calibration | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 1.58 us | 1 | 648.10 | 1.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| undistort_map | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 49.50 us | 48 | 20.69 | 49.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| estimate_pose | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 2.71 us | 2 | 377.86 | 2.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| solve_stereo | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 20 ns | 0 | 51200.00 | 20 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
