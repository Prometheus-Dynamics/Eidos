# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| distance_transform_l2 | Felzenszwalb-Huttenlocher exact L2 distance transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 27.34 ms | 13 | 75.84 | 273.42 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform_l2 | Felzenszwalb-Huttenlocher exact L2 distance transform | GREY | GREY | Native | n/a | 1920x1080 | 10 | 27.25 ms | 13 | 76.11 | 272.45 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | Felzenszwalb-Huttenlocher exact L2 EDT watershed seed preparation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 24.72 ms | 11 | 83.87 | 247.24 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | Felzenszwalb-Huttenlocher exact L2 EDT watershed seed preparation | GREY | GREY | Native | n/a | 1920x1080 | 10 | 24.44 ms | 11 | 84.85 | 244.39 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
