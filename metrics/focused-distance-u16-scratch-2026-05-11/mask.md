# Eidos mask Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| random | distance_transform | two-pass city-block L1 distance transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 13.64 ms | 6 | 152.07 | 136.35 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | distance_transform | two-pass city-block L1 distance transform | GREY | GREY | Native | n/a | 1920x1080 | 10 | 13.65 ms | 6 | 151.95 | 136.46 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | distance_transform_chessboard | two-pass chessboard Chebyshev distance transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 12.44 ms | 5 | 166.72 | 124.38 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | distance_transform_chessboard | two-pass chessboard Chebyshev distance transform | GREY | GREY | Native | n/a | 1920x1080 | 10 | 12.42 ms | 5 | 167.01 | 124.16 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | R8 | R8 | Native | n/a | 1920x1080 | 10 | 22.21 ms | 10 | 93.37 | 222.08 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | GREY | GREY | Native | n/a | 1920x1080 | 10 | 21.02 ms | 10 | 98.63 | 210.24 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | distance_transform | two-pass city-block L1 distance transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 13.31 ms | 6 | 155.75 | 133.14 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | distance_transform | two-pass city-block L1 distance transform | GREY | GREY | Native | n/a | 1920x1080 | 10 | 13.49 ms | 6 | 153.73 | 134.89 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | distance_transform_chessboard | two-pass chessboard Chebyshev distance transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.11 ms | 2 | 339.30 | 61.11 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | distance_transform_chessboard | two-pass chessboard Chebyshev distance transform | GREY | GREY | Native | n/a | 1920x1080 | 10 | 6.03 ms | 2 | 343.60 | 60.35 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.06 ms | 0 | 1961.93 | 10.57 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | GREY | GREY | Native | n/a | 1920x1080 | 10 | 1.06 ms | 0 | 1965.02 | 10.55 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
