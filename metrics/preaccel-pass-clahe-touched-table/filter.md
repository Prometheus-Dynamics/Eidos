# Eidos filter Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| clahe | tile-local CLAHE histogram equalization | R8 | R8 | Native | n/a | 1920x1080 | 5 | 4.66 ms | 2 | 444.86 | 23.31 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local CLAHE histogram equalization | GREY | R8 | Native | n/a | 1920x1080 | 5 | 4.72 ms | 2 | 438.91 | 23.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| clahe | tile-local CLAHE histogram equalization | NV12 | R8 | Native | n/a | 1920x1080 | 5 | 4.64 ms | 2 | 446.79 | 23.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
