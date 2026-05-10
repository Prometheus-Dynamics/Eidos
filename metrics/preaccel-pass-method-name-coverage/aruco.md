# Eidos aruco Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 32x32 | 1 | 1.76 us | 1 | 581.82 | 1.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 32x32 | 1 | 820 ns | 0 | 1248.78 | 820 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 32x32 | 1 | 820 ns | 0 | 1248.78 | 820 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 880 ns | 0 | 1163.64 | 880 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 1.02 us | 0 | 1003.92 | 1.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 850 ns | 0 | 1204.71 | 850 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 900 ns | 0 | 1137.78 | 900 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 790 ns | 0 | 1296.20 | 790 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 820 ns | 0 | 1248.78 | 820 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 910 ns | 0 | 1125.27 | 910 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 32x32 | 1 | 2.08 us | 2 | 492.31 | 2.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 32x32 | 1 | 1.42 us | 1 | 721.13 | 1.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 32x32 | 1 | 1.34 us | 1 | 764.18 | 1.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 1.47 us | 1 | 696.60 | 1.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 1.58 us | 1 | 648.10 | 1.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 1.33 us | 1 | 769.92 | 1.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 1.39 us | 1 | 736.69 | 1.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 1.33 us | 1 | 769.92 | 1.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 1.44 us | 1 | 711.11 | 1.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 1.37 us | 1 | 747.45 | 1.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 32x32 | 1 | 700 ns | 0 | 1462.86 | 700 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 32x32 | 1 | 1.86 us | 1 | 550.54 | 1.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
