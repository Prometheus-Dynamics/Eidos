# Eidos sampling Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 32x32 | 1 | 89.34 us | 87 | 11.46 | 89.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 32x32 | 1 | 19.90 us | 19 | 51.46 | 19.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 32x32 | 1 | 92.25 us | 90 | 11.10 | 92.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
