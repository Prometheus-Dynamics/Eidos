# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| distance_transform_l2 | Felzenszwalb-Huttenlocher exact L2 distance transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 25.19 ms | 12 | 82.31 | 251.92 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform_l2 | Felzenszwalb-Huttenlocher exact L2 distance transform | GREY | GREY | Native | n/a | 1920x1080 | 10 | 25.31 ms | 12 | 81.94 | 253.06 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | Felzenszwalb-Huttenlocher exact L2 EDT watershed seed preparation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 24.51 ms | 11 | 84.59 | 245.12 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | Felzenszwalb-Huttenlocher exact L2 EDT watershed seed preparation | GREY | GREY | Native | n/a | 1920x1080 | 10 | 24.96 ms | 12 | 83.09 | 249.56 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
