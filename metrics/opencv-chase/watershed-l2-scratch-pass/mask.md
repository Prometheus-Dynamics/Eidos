# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| prepare_watershed | Felzenszwalb-Huttenlocher exact L2 EDT watershed seed preparation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 38.73 ms | 18 | 53.54 | 387.31 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | Felzenszwalb-Huttenlocher exact L2 EDT watershed seed preparation | GREY | GREY | Native | n/a | 1920x1080 | 10 | 38.86 ms | 18 | 53.36 | 388.62 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
