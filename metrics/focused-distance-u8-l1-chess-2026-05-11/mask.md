# Eidos mask Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | distance_transform | two-pass city-block L1 distance transform | R8 | R8 | Native | n/a | 1920x1080 | 30 | 13.14 ms | 6 | 157.77 | 394.30 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | distance_transform | two-pass city-block L1 distance transform | GREY | GREY | Native | n/a | 1920x1080 | 30 | 12.95 ms | 6 | 160.07 | 388.64 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | distance_transform_chessboard | two-pass chessboard Chebyshev distance transform | R8 | R8 | Native | n/a | 1920x1080 | 30 | 10.61 ms | 5 | 195.44 | 318.29 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | distance_transform_chessboard | two-pass chessboard Chebyshev distance transform | GREY | GREY | Native | n/a | 1920x1080 | 30 | 10.64 ms | 5 | 194.89 | 319.20 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | R8 | R8 | Native | n/a | 1920x1080 | 30 | 19.41 ms | 9 | 106.84 | 582.25 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | GREY | GREY | Native | n/a | 1920x1080 | 30 | 19.27 ms | 9 | 107.59 | 578.20 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | distance_transform | two-pass city-block L1 distance transform | R8 | R8 | Native | n/a | 1920x1080 | 30 | 12.94 ms | 6 | 160.20 | 388.30 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | distance_transform | two-pass city-block L1 distance transform | GREY | GREY | Native | n/a | 1920x1080 | 30 | 13.09 ms | 6 | 158.37 | 392.81 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | distance_transform_chessboard | two-pass chessboard Chebyshev distance transform | R8 | R8 | Native | n/a | 1920x1080 | 30 | 11.76 ms | 5 | 176.38 | 352.70 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | distance_transform_chessboard | two-pass chessboard Chebyshev distance transform | GREY | GREY | Native | n/a | 1920x1080 | 30 | 11.88 ms | 5 | 174.50 | 356.49 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | R8 | R8 | Native | n/a | 1920x1080 | 30 | 20.91 ms | 10 | 99.16 | 627.32 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | GREY | GREY | Native | n/a | 1920x1080 | 30 | 21.50 ms | 10 | 96.47 | 644.86 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | distance_transform | two-pass city-block L1 distance transform | R8 | R8 | Native | n/a | 1920x1080 | 30 | 13.19 ms | 6 | 157.25 | 395.59 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | distance_transform | two-pass city-block L1 distance transform | GREY | GREY | Native | n/a | 1920x1080 | 30 | 13.10 ms | 6 | 158.31 | 392.96 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | distance_transform_chessboard | two-pass chessboard Chebyshev distance transform | R8 | R8 | Native | n/a | 1920x1080 | 30 | 7.54 ms | 3 | 275.07 | 226.16 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | distance_transform_chessboard | two-pass chessboard Chebyshev distance transform | GREY | GREY | Native | n/a | 1920x1080 | 30 | 7.50 ms | 3 | 276.49 | 224.99 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | R8 | R8 | Native | n/a | 1920x1080 | 30 | 996.17 us | 0 | 2081.57 | 29.89 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | distance_transform_l2 | Felzenszwalb-Huttenlocher squared Euclidean distance transform, exact to u8 cap | GREY | GREY | Native | n/a | 1920x1080 | 30 | 988.21 us | 0 | 2098.35 | 29.65 ms | 2.02 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
