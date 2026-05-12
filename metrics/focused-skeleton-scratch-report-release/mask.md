# Eidos mask Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 1 | 1095.23 ms | 528 | 1.89 | 1095.23 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 1 | 1050.36 ms | 506 | 1.97 | 1050.36 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 1 | 778.48 ms | 375 | 2.66 | 778.48 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
| skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 1 | 777.94 ms | 375 | 2.67 | 777.94 ms | 2.10 MiB | 1.06 | 0 B | 0 B | 0 | 0 | 0 | no |
