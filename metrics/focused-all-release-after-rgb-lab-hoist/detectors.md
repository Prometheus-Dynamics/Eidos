# Eidos detectors Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.15 ms | 1 | 658.41 | 31.49 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | GREY | R8 | Native | n/a | 1920x1080 | 10 | 3.14 ms | 1 | 659.45 | 31.44 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 3.51 ms | 1 | 590.13 | 35.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.16 ms | 1 | 655.68 | 31.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.05 ms | 2 | 410.30 | 50.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.19 ms | 2 | 399.63 | 51.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.05 ms | 2 | 410.94 | 50.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.05 ms | 2 | 410.96 | 50.46 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.06 ms | 2 | 409.77 | 50.60 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 5.11 ms | 2 | 406.18 | 51.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| find_candidate_quads | contour quad candidate detector | R8 | R8 | Native | n/a | 1920x1080 | 10 | 9.55 ms | 4 | 217.09 | 95.52 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| find_candidate_quads | contour quad candidate detector | GREY | GREY | Native | n/a | 1920x1080 | 10 | 9.60 ms | 4 | 216.02 | 95.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 15.42 ms | 7 | 134.52 | 154.15 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 15.80 ms | 7 | 131.26 | 157.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 16.15 ms | 7 | 128.37 | 161.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 16.48 ms | 7 | 125.85 | 164.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 15.92 ms | 7 | 130.25 | 159.20 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 15.84 ms | 7 | 130.92 | 158.38 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 12.91 ms | 6 | 160.57 | 129.14 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 13.93 ms | 6 | 148.86 | 139.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| run_pipeline | configured detector pipeline dispatch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 13.28 ms | 6 | 156.18 | 132.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
