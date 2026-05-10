# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| prepare_watershed | Felzenszwalb-Huttenlocher squared Euclidean EDT with exact seed threshold | R8 | R8 | Native | n/a | 1920x1080 | 20 | 22.78 ms | 10 | 91.04 | 455.55 ms | 4.00 MiB | 2.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | Felzenszwalb-Huttenlocher squared Euclidean EDT with exact seed threshold | GREY | GREY | Native | n/a | 1920x1080 | 20 | 22.76 ms | 10 | 91.09 | 455.30 ms | 4.00 MiB | 2.02 | 0 B | 0 B | 0 | 0 | 0 | no |
