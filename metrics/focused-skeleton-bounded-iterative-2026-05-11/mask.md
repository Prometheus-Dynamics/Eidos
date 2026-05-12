# Eidos mask Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 128.11 ms | 61 | 16.19 | 384.32 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 126.53 ms | 61 | 16.39 | 379.59 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 11.63 ms | 5 | 178.31 | 34.89 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 11.10 ms | 5 | 186.89 | 33.29 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 157.13 ms | 75 | 13.20 | 471.38 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 160.70 ms | 77 | 12.90 | 482.11 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 1380.78 ms | 665 | 1.50 | 4142.34 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 1368.86 ms | 660 | 1.51 | 4106.57 ms | 2.04 MiB | 1.03 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 1794.55 ms | 865 | 1.16 | 5383.64 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 1794.32 ms | 865 | 1.16 | 5382.95 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 11.06 ms | 5 | 187.45 | 33.19 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 11.30 ms | 5 | 183.54 | 33.89 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 1802.96 ms | 869 | 1.15 | 5408.87 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 1814.72 ms | 875 | 1.14 | 5444.17 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 10.90 ms | 5 | 190.24 | 32.70 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 11.28 ms | 5 | 183.82 | 33.84 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize | iterative binary morphology skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 1794.33 ms | 865 | 1.16 | 5383.00 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize | iterative binary morphology skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 1793.14 ms | 864 | 1.16 | 5379.42 ms | 3.96 MiB | 2.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | R8 | R8 | Native | n/a | 1920x1080 | 3 | 11.12 ms | 5 | 186.47 | 33.36 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | skeletonize_zhang_suen | Zhang-Suen binary thinning skeletonization | GREY | GREY | Native | n/a | 1920x1080 | 3 | 11.55 ms | 5 | 179.48 | 34.66 ms | 1.98 MiB | 1.00 | 0 B | 0 B | 0 | 0 | 0 | no |
