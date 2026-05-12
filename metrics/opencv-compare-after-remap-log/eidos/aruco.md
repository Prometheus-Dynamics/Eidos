# Eidos aruco Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.43 us | 0 | 1453118.43 | 14.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.05 us | 0 | 1965497.63 | 10.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 697 ns | 0 | 2975035.87 | 6.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 935 ns | 0 | 2217754.01 | 9.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 972 ns | 0 | 2133333.33 | 9.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 857 ns | 0 | 2419603.27 | 8.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 820 ns | 0 | 2528780.49 | 8.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 789 ns | 0 | 2628136.88 | 7.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 791 ns | 0 | 2621491.78 | 7.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 824 ns | 0 | 2516504.85 | 8.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.39 us | 0 | 1489655.17 | 13.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.26 us | 0 | 1644409.20 | 12.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.20 us | 0 | 1726561.20 | 12.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.35 us | 0 | 1536000.00 | 13.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.53 us | 0 | 1357068.06 | 15.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.35 us | 0 | 1538278.93 | 13.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.33 us | 0 | 1556756.76 | 13.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.35 us | 0 | 1536000.00 | 13.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.46 us | 0 | 1421247.43 | 14.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.48 us | 0 | 1403926.88 | 14.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 544 ns | 0 | 3811764.71 | 5.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.03 us | 0 | 2003478.26 | 10.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
