# Eidos mask Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 101.49 ms | 48 | 20.43 | 304.46 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 101.23 ms | 48 | 20.48 | 303.70 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 11.89 ms | 5 | 174.38 | 35.67 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 11.87 ms | 5 | 174.71 | 35.61 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 166.57 ms | 80 | 12.45 | 499.71 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 166.61 ms | 80 | 12.45 | 499.83 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 1529.95 ms | 737 | 1.36 | 4589.85 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 1530.47 ms | 738 | 1.35 | 4591.42 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 548.40 ms | 264 | 3.78 | 1645.19 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 552.41 ms | 266 | 3.75 | 1657.22 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 12.23 ms | 5 | 169.58 | 36.68 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 11.81 ms | 5 | 175.61 | 35.42 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 3097.67 ms | 1493 | 0.67 | 9293.00 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 3097.75 ms | 1493 | 0.67 | 9293.26 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 11.90 ms | 5 | 174.23 | 35.71 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 11.77 ms | 5 | 176.21 | 35.30 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 718.97 ms | 346 | 2.88 | 2156.90 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 711.76 ms | 343 | 2.91 | 2135.29 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 612.44 ms | 295 | 3.39 | 1837.31 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 617.36 ms | 297 | 3.36 | 1852.09 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 3100.42 ms | 1495 | 0.67 | 9301.27 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 3090.77 ms | 1490 | 0.67 | 9272.32 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 11.69 ms | 5 | 177.36 | 35.07 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 11.77 ms | 5 | 176.11 | 35.32 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 3089.21 ms | 1489 | 0.67 | 9267.62 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 3095.40 ms | 1492 | 0.67 | 9286.20 ms | 5.93 MiB | 3.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 11.62 ms | 5 | 178.39 | 34.87 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 11.82 ms | 5 | 175.37 | 35.47 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
