# Eidos aruco Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 60 | 662 ns | 0 | 3132326.28 | 39.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 60 | 653 ns | 0 | 3175497.70 | 39.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 602 ns | 0 | 3444518.27 | 36.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 700 ns | 0 | 2962285.71 | 42.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 700 ns | 0 | 2962285.71 | 42.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 714 ns | 0 | 2904201.68 | 42.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 696 ns | 0 | 2979310.34 | 41.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 757 ns | 0 | 2739233.82 | 45.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 863 ns | 0 | 2402781.00 | 51.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 785 ns | 0 | 2641528.66 | 47.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 60 | 1.11 us | 0 | 1864748.20 | 66.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 60 | 1.11 us | 0 | 1873170.73 | 66.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 60 | 1.03 us | 0 | 2013203.88 | 61.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.20 us | 0 | 1722259.14 | 72.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.17 us | 0 | 1778387.65 | 69.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.19 us | 0 | 1746925.02 | 71.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.20 us | 0 | 1732330.83 | 71.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.22 us | 0 | 1702463.05 | 73.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.15 us | 0 | 1803130.43 | 69.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 60 | 1.12 us | 0 | 1844839.86 | 67.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 60 | 438 ns | 0 | 4734246.58 | 26.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 60 | 752 ns | 0 | 2757446.81 | 45.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
