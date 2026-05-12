# Eidos detectors Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.20 ms | 1 | 647.50 | 32.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.22 ms | 1 | 644.35 | 32.18 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.24 ms | 1 | 639.52 | 32.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.30 ms | 1 | 628.02 | 33.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.14 ms | 2 | 403.62 | 51.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.14 ms | 2 | 403.32 | 51.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.16 ms | 2 | 401.88 | 51.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.12 ms | 2 | 405.23 | 51.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.09 ms | 2 | 407.53 | 50.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.27 ms | 2 | 393.28 | 52.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| find_candidate_quads | contour quad candidate detector | R8 | R8 | Native | n/a | 1920x1080 | 10 | 9.44 ms | 4 | 219.73 | 94.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| find_candidate_quads | contour quad candidate detector | GREY | GREY | Native | n/a | 1920x1080 | 10 | 9.28 ms | 4 | 223.39 | 92.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 15.55 ms | 7 | 133.34 | 155.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 15.43 ms | 7 | 134.36 | 154.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 15.49 ms | 7 | 133.89 | 154.87 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 16.01 ms | 7 | 129.48 | 160.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 16.29 ms | 7 | 127.33 | 162.85 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 15.79 ms | 7 | 131.35 | 157.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.26 ms | 5 | 169.08 | 122.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 13.34 ms | 6 | 155.48 | 133.37 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| run_pipeline | configured detector pipeline dispatch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 12.86 ms | 6 | 161.27 | 128.58 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
