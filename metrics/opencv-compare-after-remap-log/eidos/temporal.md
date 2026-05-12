# Eidos temporal Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| smooth_detections | exponential detection smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 346 ns | 0 | 5993063.58 | 3.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| smooth_observations | exponential observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 388 ns | 0 | 5344329.90 | 3.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| smooth_pose_observations | exponential pose observation smoothing | R8 | R8 | Native | n/a | 1920x1080 | 10 | 168 ns | 0 | 12342857.14 | 1.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| stabilize_tracks | track stabilization state update | R8 | R8 | Native | n/a | 1920x1080 | 10 | 317 ns | 0 | 6541324.92 | 3.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fuse_observations | weighted observation fusion | R8 | R8 | Native | n/a | 1920x1080 | 10 | 687 ns | 0 | 3018340.61 | 6.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| predict | constant-velocity temporal prediction | R8 | R8 | Native | n/a | 1920x1080 | 10 | 54 ns | 0 | 38400000.00 | 540 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
