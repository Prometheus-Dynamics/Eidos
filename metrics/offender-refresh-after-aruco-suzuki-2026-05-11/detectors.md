# Eidos detectors Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| random | detect_aruco | ArUco marker detection pipeline | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 12.44 ms | 6 | 166.62 | 124.45 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.26 ms | 5 | 169.07 | 122.65 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 12.36 ms | 5 | 167.83 | 123.55 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 12.33 ms | 5 | 168.19 | 123.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 12.49 ms | 6 | 166.00 | 124.92 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 12.32 ms | 5 | 168.33 | 123.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 10.81 ms | 5 | 191.80 | 108.11 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 11.25 ms | 5 | 184.26 | 112.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | run_pipeline | configured detector pipeline dispatch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 10.77 ms | 5 | 192.61 | 107.66 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 5.86 ms | 2 | 353.62 | 58.64 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 5.88 ms | 2 | 352.50 | 58.83 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 5.85 ms | 2 | 354.64 | 58.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 5.84 ms | 2 | 354.89 | 58.43 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 6.04 ms | 2 | 343.25 | 60.41 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 5.87 ms | 2 | 353.23 | 58.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.94 ms | 1 | 526.85 | 39.36 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 4.09 ms | 1 | 506.98 | 40.90 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | run_pipeline | configured detector pipeline dispatch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 3.97 ms | 1 | 522.63 | 39.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
