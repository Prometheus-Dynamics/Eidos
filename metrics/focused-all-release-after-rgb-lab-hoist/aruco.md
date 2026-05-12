# Eidos aruco Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.01 us | 0 | 2055104.06 | 10.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.12 us | 0 | 1851428.57 | 11.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 722 ns | 0 | 2872022.16 | 7.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 977 ns | 0 | 2122415.56 | 9.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.03 us | 0 | 2011251.21 | 10.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.08 us | 0 | 1911152.07 | 10.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.03 us | 0 | 2017120.62 | 10.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 883 ns | 0 | 2348357.87 | 8.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.07 us | 0 | 1936134.45 | 10.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.01 us | 0 | 2049011.86 | 10.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 2.03 us | 0 | 1022485.21 | 20.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.21 us | 0 | 1716556.29 | 12.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.23 us | 0 | 1689975.55 | 12.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.30 us | 0 | 1595076.92 | 13.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.38 us | 0 | 1501520.64 | 13.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.29 us | 0 | 1612441.68 | 12.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.28 us | 0 | 1621266.61 | 12.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.40 us | 0 | 1476923.08 | 14.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.60 us | 0 | 1295190.51 | 16.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.66 us | 0 | 1250663.45 | 16.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 489 ns | 0 | 4240490.80 | 4.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.05 us | 0 | 1976739.75 | 10.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
