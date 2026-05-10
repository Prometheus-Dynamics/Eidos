# Eidos detectors Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | R8 | R8 | Native | n/a | 32x32 | 1 | 33.68 us | 32 | 30.40 | 33.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | GREY | R8 | Native | n/a | 32x32 | 1 | 4.10 us | 4 | 249.76 | 4.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | NV12 | R8 | Native | n/a | 32x32 | 1 | 3.89 us | 3 | 263.24 | 3.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 8.87 us | 8 | 115.45 | 8.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 5.78 us | 5 | 177.16 | 5.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 4.94 us | 4 | 207.29 | 4.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 4.83 us | 4 | 212.01 | 4.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 4.78 us | 4 | 214.23 | 4.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 4.73 us | 4 | 216.49 | 4.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 4.77 us | 4 | 214.63 | 4.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| find_candidate_quads | contour quad candidate detector | R8 | R8 | Native | n/a | 32x32 | 1 | 32.53 us | 31 | 31.48 | 32.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| find_candidate_quads | contour quad candidate detector | GREY | GREY | Native | n/a | 32x32 | 1 | 12.95 us | 12 | 79.07 | 12.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | RG24 | RG24 | Native | n/a | 32x32 | 1 | 20.92 us | 20 | 48.95 | 20.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | RGB3 | RGB3 | Native | n/a | 32x32 | 1 | 18.57 us | 18 | 55.14 | 18.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | BGR3 | BGR3 | Native | n/a | 32x32 | 1 | 18.33 us | 17 | 55.86 | 18.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | BG24 | BG24 | Native | n/a | 32x32 | 1 | 17.94 us | 17 | 57.08 | 17.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | RGBA | RGBA | Native | n/a | 32x32 | 1 | 18.22 us | 17 | 56.20 | 18.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | BGRA | BGRA | Native | n/a | 32x32 | 1 | 17.94 us | 17 | 57.08 | 17.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | NV12 | R8 | DerivedLuma | n/a | 32x32 | 1 | 17.55 us | 17 | 58.35 | 17.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 17.91 us | 17 | 57.17 | 17.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| run_pipeline | configured detector pipeline dispatch | R8 | R8 | Native | n/a | 32x32 | 1 | 17.36 us | 16 | 58.99 | 17.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
