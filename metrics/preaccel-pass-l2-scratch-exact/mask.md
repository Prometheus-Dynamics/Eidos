# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | R8 | R8 | Native | n/a | 1920x1080 | 10 | 23.97 ms | 11 | 86.51 | 239.70 ms | 4.00 MiB | 2.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | GREY | GREY | Native | n/a | 1920x1080 | 10 | 23.75 ms | 11 | 87.30 | 237.52 ms | 4.00 MiB | 2.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | Felzenszwalb-Huttenlocher squared Euclidean EDT with exact seed threshold | R8 | R8 | Native | n/a | 1920x1080 | 10 | 22.75 ms | 10 | 91.15 | 227.49 ms | 4.00 MiB | 2.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| prepare_watershed | Felzenszwalb-Huttenlocher squared Euclidean EDT with exact seed threshold | GREY | GREY | Native | n/a | 1920x1080 | 10 | 22.74 ms | 10 | 91.18 | 227.41 ms | 4.00 MiB | 2.02 | 0 B | 0 B | 0 | 0 | 0 | no |
