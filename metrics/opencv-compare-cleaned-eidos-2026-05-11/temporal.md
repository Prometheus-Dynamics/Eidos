# Eidos temporal Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 60 | 123 ns | 0 | 16858536.59 | 7.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 60 | 124 ns | 0 | 16722580.65 | 7.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 60 | 99 ns | 0 | 20945454.55 | 5.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 60 | 154 ns | 0 | 13464935.06 | 9.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 60 | 491 ns | 0 | 4223217.92 | 29.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 60 | 23 ns | 0 | 90156521.74 | 1.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
