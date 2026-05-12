# Eidos sampling Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| sample_grid | regular luma grid point sampling | R8 | R8 | Native | n/a | 1920x1080 | 60 | 92.38 us | 0 | 22446.42 | 5.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| extract_patch | rectangular luma patch extraction | R8 | R8 | Native | n/a | 1920x1080 | 60 | 19.05 us | 0 | 108861.82 | 1.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_remap | nearest-neighbor luma remap sampling | R8 | R8 | Native | n/a | 1920x1080 | 60 | 1.59 ms | 0 | 1300.33 | 95.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
