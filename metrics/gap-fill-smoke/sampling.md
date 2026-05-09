# Eidos sampling Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| sample_grid | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 87.44 us | 85 | 11.71 | 87.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_patch | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 19.35 us | 18 | 52.92 | 19.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_remap | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 90.02 us | 87 | 11.38 | 90.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
