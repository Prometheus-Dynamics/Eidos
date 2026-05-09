# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| distance_transform | two-pass city-block L1 distance transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 6.72 ms | 3 | 308.45 | 67.23 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform | two-pass city-block L1 distance transform | GREY | GREY | Native | n/a | 1920x1080 | 10 | 6.66 ms | 3 | 311.47 | 66.57 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform_chessboard | two-pass chessboard Chebyshev distance transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 10.22 ms | 4 | 202.99 | 102.15 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform_chessboard | two-pass chessboard Chebyshev distance transform | GREY | GREY | Native | n/a | 1920x1080 | 10 | 10.23 ms | 4 | 202.78 | 102.26 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform_l2 | Felzenszwalb-Huttenlocher exact L2 distance transform | R8 | R8 | Native | n/a | 1920x1080 | 10 | 41.28 ms | 19 | 50.23 | 412.83 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| distance_transform_l2 | Felzenszwalb-Huttenlocher exact L2 distance transform | GREY | GREY | Native | n/a | 1920x1080 | 10 | 40.83 ms | 19 | 50.79 | 408.30 ms | 7.91 MiB | 4.00 | 0 B | 0 B | 0 | 0 | 0 | no |
