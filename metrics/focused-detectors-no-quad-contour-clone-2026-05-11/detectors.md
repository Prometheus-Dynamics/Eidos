# Eidos detectors Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| random | detect_aruco | ArUco marker detection pipeline | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 82.83 ms | 39 | 25.03 | 828.29 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 82.99 ms | 40 | 24.98 | 829.94 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 81.52 ms | 39 | 25.44 | 815.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 80.94 ms | 39 | 25.62 | 809.42 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 81.75 ms | 39 | 25.37 | 817.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 82.52 ms | 39 | 25.13 | 825.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 80.78 ms | 38 | 25.67 | 807.77 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 82.25 ms | 39 | 25.21 | 822.51 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | run_pipeline | configured detector pipeline dispatch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 81.58 ms | 39 | 25.42 | 815.76 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.67 ms | 5 | 177.68 | 116.70 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 12.00 ms | 5 | 172.87 | 119.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.57 ms | 5 | 179.15 | 115.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.63 ms | 5 | 178.24 | 116.34 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.73 ms | 5 | 176.74 | 117.33 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.60 ms | 5 | 178.83 | 115.95 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.76 ms | 4 | 212.53 | 97.57 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.72 ms | 4 | 213.30 | 97.22 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | run_pipeline | configured detector pipeline dispatch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 9.65 ms | 4 | 214.95 | 96.47 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
