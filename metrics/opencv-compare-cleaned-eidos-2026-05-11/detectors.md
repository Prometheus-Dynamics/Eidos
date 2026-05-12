# Eidos detectors Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | R8 | R8 | Native | n/a | 1920x1080 | 60 | 3.14 ms | 1 | 660.39 | 188.40 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | GREY | R8 | Native | n/a | 1920x1080 | 60 | 3.16 ms | 1 | 655.97 | 189.67 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 3.14 ms | 1 | 661.01 | 188.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 3.18 ms | 1 | 651.15 | 191.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.02 ms | 2 | 413.03 | 301.23 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.05 ms | 2 | 410.63 | 302.98 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.06 ms | 2 | 409.49 | 303.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.07 ms | 2 | 409.09 | 304.13 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.11 ms | 2 | 405.55 | 306.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| aruco_mask_prep | adaptive-threshold ArUco mask preparation | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 5.08 ms | 2 | 407.89 | 305.02 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| find_candidate_quads | contour quad candidate detector | R8 | R8 | Native | n/a | 1920x1080 | 60 | 9.68 ms | 4 | 214.27 | 580.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| find_candidate_quads | contour quad candidate detector | GREY | GREY | Native | n/a | 1920x1080 | 60 | 9.93 ms | 4 | 208.82 | 595.80 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | RG24 | RG24 | Native | n/a | 1920x1080 | 60 | 16.01 ms | 7 | 129.52 | 960.62 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | RGB3 | RGB3 | Native | n/a | 1920x1080 | 60 | 15.98 ms | 7 | 129.76 | 958.84 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | BGR3 | BGR3 | Native | n/a | 1920x1080 | 60 | 15.77 ms | 7 | 131.51 | 946.08 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | BG24 | BG24 | Native | n/a | 1920x1080 | 60 | 15.81 ms | 7 | 131.18 | 948.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | RGBA | RGBA | Native | n/a | 1920x1080 | 60 | 15.76 ms | 7 | 131.55 | 945.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | BGRA | BGRA | Native | n/a | 1920x1080 | 60 | 15.58 ms | 7 | 133.07 | 934.99 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 12.99 ms | 6 | 159.69 | 779.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_aruco | ArUco marker detection pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 13.37 ms | 6 | 155.07 | 802.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| run_pipeline | configured detector pipeline dispatch | R8 | R8 | Native | n/a | 1920x1080 | 60 | 13.11 ms | 6 | 158.13 | 786.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
