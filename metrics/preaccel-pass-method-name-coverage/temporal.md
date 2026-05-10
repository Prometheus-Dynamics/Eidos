# Eidos temporal Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 32x32 | 1 | 4.90 us | 4 | 208.98 | 4.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 32x32 | 1 | 800 ns | 0 | 1280.00 | 800 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 32x32 | 1 | 800 ns | 0 | 1280.00 | 800 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 32x32 | 1 | 1.22 us | 1 | 838.66 | 1.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 32x32 | 1 | 990 ns | 0 | 1034.34 | 990 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 32x32 | 1 | 390 ns | 0 | 2625.64 | 390 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
