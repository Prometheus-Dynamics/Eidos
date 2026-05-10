# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| filter_majority | integral-image 3x3 majority filter | R8 | R8 | Native | n/a | 1920x1080 | 100 | 6.72 ms | 3 | 308.43 | 672.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| filter_majority | integral-image 3x3 majority filter | GREY | GREY | Native | n/a | 1920x1080 | 100 | 6.59 ms | 3 | 314.73 | 658.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prune_sparse | integral-image 3x3 sparse-neighborhood pruning | R8 | R8 | Native | n/a | 1920x1080 | 100 | 7.04 ms | 3 | 294.57 | 703.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prune_sparse | integral-image 3x3 sparse-neighborhood pruning | GREY | GREY | Native | n/a | 1920x1080 | 100 | 7.18 ms | 3 | 288.86 | 717.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
