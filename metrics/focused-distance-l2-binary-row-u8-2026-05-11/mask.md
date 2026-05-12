# Eidos mask Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | R8 | R8 | Native | n/a | 1920x1080 | 20 | 18.79 ms | 9 | 110.37 | 375.75 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | GREY | GREY | Native | n/a | 1920x1080 | 20 | 18.74 ms | 9 | 110.63 | 374.87 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | R8 | R8 | Native | n/a | 1920x1080 | 20 | 20.37 ms | 9 | 101.82 | 407.31 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | GREY | GREY | Native | n/a | 1920x1080 | 20 | 20.33 ms | 9 | 102.02 | 406.50 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | R8 | R8 | Native | n/a | 1920x1080 | 20 | 2.51 ms | 1 | 824.83 | 50.28 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | GREY | GREY | Native | n/a | 1920x1080 | 20 | 2.51 ms | 1 | 827.50 | 50.12 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
