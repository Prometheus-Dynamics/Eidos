# Eidos temporal Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| smooth_detections | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 1.61 us | 1 | 636.02 | 1.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| smooth_observations | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 730 ns | 0 | 1402.74 | 730 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| smooth_pose_observations | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 620 ns | 0 | 1651.61 | 620 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| stabilize_tracks | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 1.09 us | 1 | 939.45 | 1.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| fuse_observations | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 800 ns | 0 | 1280.00 | 800 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| predict | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 300 ns | 0 | 3413.33 | 300 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
