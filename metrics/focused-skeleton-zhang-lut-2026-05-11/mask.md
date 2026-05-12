# Eidos mask Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 5 | 90.42 ms | 43 | 22.93 | 452.11 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 5 | 91.75 ms | 44 | 22.60 | 458.76 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 5 | 16.98 ms | 8 | 122.14 | 84.89 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 5 | 17.06 ms | 8 | 121.52 | 85.32 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 5 | 148.45 ms | 71 | 13.97 | 742.26 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 5 | 148.53 ms | 71 | 13.96 | 742.64 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 5 | 1780.84 ms | 858 | 1.16 | 8904.18 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 5 | 1800.00 ms | 868 | 1.15 | 8999.98 ms | 2.01 MiB | 1.02 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 5 | 1882.16 ms | 907 | 1.10 | 9410.78 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 5 | 1882.99 ms | 908 | 1.10 | 9414.93 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 5 | 17.01 ms | 8 | 121.91 | 85.05 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 5 | 16.95 ms | 8 | 122.30 | 84.77 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
