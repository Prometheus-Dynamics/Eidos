# Eidos detectors Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| aruco_mask_prep | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 43.66 us | 42 | 23.45 | 43.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | not benchmarked | GREY | R8 | Native | n/a | 32x32 | 1 | 42.58 us | 41 | 24.05 | 42.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | not benchmarked | NV12 | R8 | Native | n/a | 32x32 | 1 | 42.65 us | 41 | 24.01 | 42.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | not benchmarked | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 41.54 us | 40 | 24.65 | 41.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | not benchmarked | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 70.36 us | 68 | 14.55 | 70.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | not benchmarked | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 69.79 us | 68 | 14.67 | 69.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | not benchmarked | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 67.41 us | 65 | 15.19 | 67.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | not benchmarked | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 67.26 us | 65 | 15.22 | 67.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | not benchmarked | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 69.70 us | 68 | 14.69 | 69.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | not benchmarked | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 67.32 us | 65 | 15.21 | 67.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| find_candidate_quads | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 34.33 us | 33 | 29.83 | 34.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| find_candidate_quads | not benchmarked | GREY | GREY | Native | n/a | 32x32 | 1 | 30.95 us | 30 | 33.08 | 30.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | not benchmarked | RG24 | RG24 | Native | n/a | 32x32 | 1 | 103.99 us | 101 | 9.85 | 103.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | not benchmarked | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 101.81 us | 99 | 10.06 | 101.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | not benchmarked | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 104.48 us | 102 | 9.80 | 104.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | not benchmarked | BG24 | BG24 | Native | n/a | 32x32 | 1 | 99.15 us | 96 | 10.33 | 99.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | not benchmarked | RGBA | RGBA | Native | n/a | 32x32 | 1 | 101.32 us | 98 | 10.11 | 101.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | not benchmarked | BGRA | BGRA | Native | n/a | 32x32 | 1 | 96.63 us | 94 | 10.60 | 96.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | not benchmarked | NV12 | R8 | DerivedLuma | n/a | 32x32 | 1 | 72.83 us | 71 | 14.06 | 72.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | not benchmarked | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 72.40 us | 70 | 14.14 | 72.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| run_pipeline | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 72.14 us | 70 | 14.19 | 72.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
