# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| downscale | binary block-average downscale | R8 | R8 | Native | n/a | 1920x1080 | 100 | 431.90 us | 0 | 4801.08 | 43.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| downscale | binary block-average downscale | GREY | GREY | Native | n/a | 1920x1080 | 100 | 410.23 us | 0 | 5054.68 | 41.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
