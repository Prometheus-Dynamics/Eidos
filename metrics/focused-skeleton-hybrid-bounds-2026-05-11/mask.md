# Eidos mask Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 128.22 ms | 61 | 16.17 | 384.67 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 117.68 ms | 56 | 17.62 | 353.04 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 11.26 ms | 5 | 184.22 | 33.77 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 11.86 ms | 5 | 174.82 | 35.58 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 172.56 ms | 83 | 12.02 | 517.67 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 175.18 ms | 84 | 11.84 | 525.55 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 1384.80 ms | 667 | 1.50 | 4154.39 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 1366.18 ms | 658 | 1.52 | 4098.55 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 1764.49 ms | 850 | 1.18 | 5293.46 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 1772.00 ms | 854 | 1.17 | 5316.00 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 11.34 ms | 5 | 182.88 | 34.02 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 10.93 ms | 5 | 189.72 | 32.79 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 1785.09 ms | 860 | 1.16 | 5355.27 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 1768.62 ms | 852 | 1.17 | 5305.86 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 11.07 ms | 5 | 187.25 | 33.22 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 11.19 ms | 5 | 185.23 | 33.58 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 1794.10 ms | 865 | 1.16 | 5382.29 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 1763.94 ms | 850 | 1.18 | 5291.83 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 10.96 ms | 5 | 189.16 | 32.89 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 10.88 ms | 5 | 190.59 | 32.64 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
