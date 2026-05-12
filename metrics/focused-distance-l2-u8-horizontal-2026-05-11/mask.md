# Eidos mask Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | R8 | R8 | Native | n/a | 1920x1080 | 20 | 22.44 ms | 10 | 92.40 | 448.82 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | GREY | GREY | Native | n/a | 1920x1080 | 20 | 22.48 ms | 10 | 92.25 | 449.56 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | R8 | R8 | Native | n/a | 1920x1080 | 20 | 23.84 ms | 11 | 86.98 | 476.78 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | GREY | GREY | Native | n/a | 1920x1080 | 20 | 23.90 ms | 11 | 86.78 | 477.91 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | R8 | R8 | Native | n/a | 1920x1080 | 20 | 2.04 ms | 0 | 1018.64 | 40.71 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | GREY | GREY | Native | n/a | 1920x1080 | 20 | 2.05 ms | 0 | 1009.95 | 41.06 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
