# Eidos detectors Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| random | detect_aruco | ArUco marker detection pipeline | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.28 ms | 5 | 168.88 | 122.79 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.38 ms | 5 | 167.48 | 123.81 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.16 ms | 5 | 170.49 | 121.63 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.12 ms | 5 | 171.13 | 121.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.25 ms | 5 | 169.32 | 122.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.19 ms | 5 | 170.05 | 121.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.53 ms | 5 | 196.98 | 105.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.69 ms | 5 | 194.02 | 106.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | run_pipeline | configured detector pipeline dispatch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 10.23 ms | 4 | 202.76 | 102.27 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.64 ms | 2 | 367.48 | 56.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.83 ms | 2 | 355.55 | 58.32 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.75 ms | 2 | 360.63 | 57.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.85 ms | 2 | 354.44 | 58.50 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 5.81 ms | 2 | 357.16 | 58.06 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 6.23 ms | 3 | 332.83 | 62.30 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.89 ms | 1 | 533.04 | 38.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.92 ms | 1 | 529.32 | 39.17 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | run_pipeline | configured detector pipeline dispatch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.71 ms | 1 | 559.40 | 37.07 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
