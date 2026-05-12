# Eidos aruco Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 20 | 750 ns | 0 | 2764800.00 | 15.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 20 | 644 ns | 0 | 3219875.78 | 12.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 618 ns | 0 | 3355339.81 | 12.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 652 ns | 0 | 3180368.10 | 13.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 723 ns | 0 | 2868049.79 | 14.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 713 ns | 0 | 2908274.89 | 14.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.12 us | 0 | 1858064.52 | 22.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 806 ns | 0 | 2572704.71 | 16.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 731 ns | 0 | 2836662.11 | 14.62 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.12 us | 0 | 1856401.07 | 22.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 20 | 1.22 us | 0 | 1698280.10 | 24.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 20 | 1.42 us | 0 | 1463373.32 | 28.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 1.53 us | 0 | 1354408.88 | 30.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.29 us | 0 | 1612441.68 | 25.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.42 us | 0 | 1465441.70 | 28.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.62 us | 0 | 1276061.54 | 32.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.61 us | 0 | 1289552.24 | 32.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.49 us | 0 | 1396363.64 | 29.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.71 us | 0 | 1214051.52 | 34.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.95 us | 0 | 1065570.40 | 38.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 20 | 572 ns | 0 | 3625174.83 | 11.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 20 | 1.19 us | 0 | 1741057.93 | 23.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 20 | 789 ns | 0 | 2628136.88 | 15.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 20 | 728 ns | 0 | 2848351.65 | 14.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 674 ns | 0 | 3076557.86 | 13.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 820 ns | 0 | 2528780.49 | 16.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.09 us | 0 | 1897163.77 | 21.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.14 us | 0 | 1815761.82 | 22.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.06 us | 0 | 1956226.42 | 21.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.05 us | 0 | 1971102.66 | 21.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.04 us | 0 | 1991930.84 | 20.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.00 us | 0 | 2063283.58 | 20.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 20 | 1.46 us | 0 | 1425154.64 | 29.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 20 | 1.52 us | 0 | 1362417.87 | 30.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 1.20 us | 0 | 1730884.81 | 23.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.44 us | 0 | 1441000.69 | 28.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.54 us | 0 | 1349121.67 | 30.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.54 us | 0 | 1347368.42 | 30.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.52 us | 0 | 1366908.37 | 30.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.48 us | 0 | 1398246.80 | 29.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.48 us | 0 | 1403926.88 | 29.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.51 us | 0 | 1375978.77 | 30.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 20 | 511 ns | 0 | 4057925.64 | 10.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 20 | 853 ns | 0 | 2430949.59 | 17.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 20 | 739 ns | 0 | 2805953.99 | 14.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 20 | 661 ns | 0 | 3137065.05 | 13.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 634 ns | 0 | 3270662.46 | 12.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 755 ns | 0 | 2746490.07 | 15.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 890 ns | 0 | 2329887.64 | 17.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 837 ns | 0 | 2477419.35 | 16.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.20 us | 0 | 1729441.20 | 23.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 941 ns | 0 | 2203613.18 | 18.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.07 us | 0 | 1943392.69 | 21.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 988 ns | 0 | 2098785.43 | 19.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 20 | 1.63 us | 0 | 1269033.05 | 32.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 20 | 1.42 us | 0 | 1459254.05 | 28.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 20 | 1.17 us | 0 | 1770794.19 | 23.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.72 us | 0 | 1209096.21 | 34.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.52 us | 0 | 1363313.61 | 30.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.27 us | 0 | 1628908.09 | 25.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.36 us | 0 | 1529203.54 | 27.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.36 us | 0 | 1523585.60 | 27.22 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.44 us | 0 | 1441000.69 | 28.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 20 | 1.35 us | 0 | 1531462.33 | 27.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 20 | 560 ns | 0 | 3702857.14 | 11.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 20 | 875 ns | 0 | 2369828.57 | 17.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
