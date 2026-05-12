# Eidos detectors Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| random | detect_aruco | ArUco marker detection pipeline | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 83.08 ms | 40 | 24.96 | 830.82 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 82.40 ms | 39 | 25.16 | 824.03 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 82.07 ms | 39 | 25.27 | 820.68 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 82.18 ms | 39 | 25.23 | 821.78 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 84.08 ms | 40 | 24.66 | 840.75 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 84.39 ms | 40 | 24.57 | 843.86 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 83.25 ms | 40 | 24.91 | 832.53 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_aruco | ArUco marker detection pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 83.20 ms | 40 | 24.92 | 832.05 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | run_pipeline | configured detector pipeline dispatch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 82.39 ms | 39 | 25.17 | 823.89 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | RG24 | RG24 | Native | n/a | 1920x1080 | 10 | 11.52 ms | 5 | 179.99 | 115.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | RGB3 | RGB3 | Native | n/a | 1920x1080 | 10 | 11.67 ms | 5 | 177.64 | 116.73 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | BGR3 | BGR3 | Native | n/a | 1920x1080 | 10 | 11.55 ms | 5 | 179.57 | 115.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | BG24 | BG24 | Native | n/a | 1920x1080 | 10 | 11.49 ms | 5 | 180.50 | 114.88 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | RGBA | RGBA | Native | n/a | 1920x1080 | 10 | 11.65 ms | 5 | 177.93 | 116.54 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | BGRA | BGRA | Native | n/a | 1920x1080 | 10 | 11.52 ms | 5 | 179.99 | 115.21 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | NV12 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.59 ms | 4 | 216.21 | 95.91 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_aruco | ArUco marker detection pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 9.72 ms | 4 | 213.35 | 97.19 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | run_pipeline | configured detector pipeline dispatch | R8 | R8 | Native | n/a | 1920x1080 | 10 | 9.75 ms | 4 | 212.73 | 97.48 ms | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
