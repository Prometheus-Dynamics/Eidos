# Eidos aruco Metrics

Rows are grouped by operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| sample_bit_grid | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 1.10 us | 1 | 930.91 | 1.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | not benchmarked | GREY | R8 | Native | n/a | 32x32 | 1 | 880 ns | 0 | 1163.64 | 880 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | not benchmarked | NV12 | R8 | Native | n/a | 32x32 | 1 | 790 ns | 0 | 1296.20 | 790 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | not benchmarked | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 870 ns | 0 | 1177.01 | 870 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | not benchmarked | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 910 ns | 0 | 1125.27 | 910 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | not benchmarked | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 780 ns | 0 | 1312.82 | 780 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | not benchmarked | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 830 ns | 0 | 1233.73 | 830 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | not benchmarked | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 790 ns | 0 | 1296.20 | 790 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | not benchmarked | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 810 ns | 0 | 1264.20 | 810 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sample_bit_grid | not benchmarked | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 820 ns | 0 | 1248.78 | 820 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 1.64 us | 1 | 624.39 | 1.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | not benchmarked | GREY | R8 | Native | n/a | 32x32 | 1 | 1.28 us | 1 | 800.00 | 1.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | not benchmarked | NV12 | R8 | Native | n/a | 32x32 | 1 | 1.22 us | 1 | 839.34 | 1.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | not benchmarked | YUYV | R8 | DerivedLuma | n/a | 32x32 | 1 | 1.37 us | 1 | 747.45 | 1.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | not benchmarked | RG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 1.35 us | 1 | 758.52 | 1.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | not benchmarked | RGB3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 1.25 us | 1 | 819.20 | 1.25 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | not benchmarked | BGR3 | R8 | DerivedLuma | n/a | 32x32 | 1 | 1.30 us | 1 | 787.69 | 1.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | not benchmarked | BG24 | R8 | DerivedLuma | n/a | 32x32 | 1 | 1.27 us | 1 | 806.30 | 1.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | not benchmarked | RGBA | R8 | DerivedLuma | n/a | 32x32 | 1 | 1.32 us | 1 | 775.76 | 1.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| detect_and_decode_quads | not benchmarked | BGRA | R8 | DerivedLuma | n/a | 32x32 | 1 | 1.36 us | 1 | 752.94 | 1.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| decode_quad | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 680 ns | 0 | 1505.88 | 680 ns | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| estimate_tag_pose | not benchmarked | R8 | R8 | Native | n/a | 32x32 | 1 | 1.72 us | 1 | 595.35 | 1.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
