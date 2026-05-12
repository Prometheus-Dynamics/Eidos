# Eidos temporal Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 278 ns | 0 | 7458992.81 | 2.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 314 ns | 0 | 6603821.66 | 3.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 162 ns | 0 | 12800000.00 | 1.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 318 ns | 0 | 6520754.72 | 3.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 648 ns | 0 | 3200000.00 | 6.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 73 ns | 0 | 28405479.45 | 730 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
