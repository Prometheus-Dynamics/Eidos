# Eidos mask Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 5 | 91.08 ms | 43 | 22.77 | 455.41 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 5 | 90.18 ms | 43 | 22.99 | 450.91 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 5 | 12.27 ms | 5 | 169.02 | 61.34 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 5 | 11.81 ms | 5 | 175.63 | 59.03 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 5 | 154.35 ms | 74 | 13.43 | 771.73 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 5 | 148.57 ms | 71 | 13.96 | 742.87 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 5 | 1534.97 ms | 740 | 1.35 | 7674.85 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 5 | 1540.79 ms | 743 | 1.35 | 7703.93 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 5 | 2681.09 ms | 1292 | 0.77 | 13405.43 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 5 | 2685.96 ms | 1295 | 0.77 | 13429.79 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 5 | 11.66 ms | 5 | 177.88 | 58.29 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 5 | 12.04 ms | 5 | 172.28 | 60.18 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
