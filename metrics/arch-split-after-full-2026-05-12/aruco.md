# Eidos aruco Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 829 ns | 0 | 2501326.90 | 8.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 692 ns | 0 | 2996531.79 | 6.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 665 ns | 0 | 3118195.49 | 6.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 700 ns | 0 | 2962285.71 | 7.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 782 ns | 0 | 2651662.40 | 7.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 721 ns | 0 | 2876005.55 | 7.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 781 ns | 0 | 2655057.62 | 7.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 756 ns | 0 | 2742857.14 | 7.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 765 ns | 0 | 2710588.24 | 7.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.27 us | 0 | 1637914.69 | 12.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.30 us | 0 | 1598766.38 | 12.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.18 us | 0 | 1760271.65 | 11.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.14 us | 0 | 1817353.20 | 11.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.14 us | 0 | 1817353.20 | 11.41 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.33 us | 0 | 1557926.37 | 13.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.24 us | 0 | 1674959.61 | 12.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.24 us | 0 | 1674959.61 | 12.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.49 us | 0 | 1390744.47 | 14.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.54 us | 0 | 1344747.08 | 15.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.98 us | 0 | 1047801.92 | 19.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 563 ns | 0 | 3683126.11 | 5.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.05 us | 0 | 1972978.12 | 10.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 857 ns | 0 | 2419603.27 | 8.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 781 ns | 0 | 2655057.62 | 7.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 677 ns | 0 | 3062924.67 | 6.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 931 ns | 0 | 2227282.49 | 9.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 998 ns | 0 | 2077755.51 | 9.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 905 ns | 0 | 2291270.72 | 9.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.29 us | 0 | 1601235.52 | 12.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.06 us | 0 | 1958073.65 | 10.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.00 us | 0 | 2063283.58 | 10.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.14 us | 0 | 1826960.35 | 11.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.55 us | 0 | 1339534.88 | 15.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.44 us | 0 | 1441000.69 | 14.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.25 us | 0 | 1658880.00 | 12.50 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.72 us | 0 | 1204880.88 | 17.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.81 us | 0 | 1145002.76 | 18.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.49 us | 0 | 1388881.45 | 14.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.35 us | 0 | 1530332.10 | 13.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.38 us | 0 | 1506976.74 | 13.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.41 us | 0 | 1472727.27 | 14.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.48 us | 0 | 1402977.00 | 14.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 483 ns | 0 | 4293167.70 | 4.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 967 ns | 0 | 2144364.01 | 9.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 833 ns | 0 | 2489315.73 | 8.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 665 ns | 0 | 3118195.49 | 6.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 689 ns | 0 | 3009579.10 | 6.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 876 ns | 0 | 2367123.29 | 8.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.05 us | 0 | 1982409.18 | 10.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.30 us | 0 | 1592626.73 | 13.02 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.02 us | 0 | 2030950.05 | 10.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 947 ns | 0 | 2189651.53 | 9.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 884 ns | 0 | 2345701.36 | 8.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 879 ns | 0 | 2359044.37 | 8.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.38 us | 0 | 1508072.73 | 13.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.27 us | 0 | 1632755.91 | 12.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.19 us | 0 | 1746925.02 | 11.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.54 us | 0 | 1350000.00 | 15.36 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.61 us | 0 | 1291158.16 | 16.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.68 us | 0 | 1231353.92 | 16.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.49 us | 0 | 1388881.45 | 14.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.38 us | 0 | 1508072.73 | 13.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.27 us | 0 | 1628908.09 | 12.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.30 us | 0 | 1590184.05 | 13.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 499 ns | 0 | 4155511.02 | 4.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.01 us | 0 | 2061232.60 | 10.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.12 us | 0 | 1856401.07 | 11.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 806 ns | 0 | 2572704.71 | 8.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 826 ns | 0 | 2510411.62 | 8.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 897 ns | 0 | 2311705.69 | 8.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 914 ns | 0 | 2268708.97 | 9.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.20 us | 0 | 1733779.26 | 11.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.44 us | 0 | 1441000.69 | 14.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 875 ns | 0 | 2369828.57 | 8.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 978 ns | 0 | 2120245.40 | 9.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.50 us | 0 | 1381479.01 | 15.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.44 us | 0 | 1437006.24 | 14.43 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.22 us | 0 | 1695502.86 | 12.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.16 us | 0 | 1781443.30 | 11.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.42 us | 0 | 1465441.70 | 14.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.65 us | 0 | 1253688.03 | 16.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.61 us | 0 | 1287150.84 | 16.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.31 us | 0 | 1586534.05 | 13.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.06 us | 0 | 1007580.17 | 20.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.69 us | 0 | 1224808.03 | 16.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.09 us | 0 | 991678.62 | 20.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 492 ns | 0 | 4214634.15 | 4.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.00 us | 0 | 2071528.47 | 10.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 833 ns | 0 | 2489315.73 | 8.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 731 ns | 0 | 2836662.11 | 7.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 691 ns | 0 | 3000868.31 | 6.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 912 ns | 0 | 2273684.21 | 9.12 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 888 ns | 0 | 2335135.14 | 8.88 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 886 ns | 0 | 2340406.32 | 8.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 959 ns | 0 | 2162252.35 | 9.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.21 us | 0 | 1713719.01 | 12.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.18 us | 0 | 1752831.78 | 11.83 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.36 us | 0 | 1521349.96 | 13.63 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.53 us | 0 | 1357068.06 | 15.28 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.51 us | 0 | 1368712.87 | 15.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.29 us | 0 | 1608688.91 | 12.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.35 us | 0 | 1537138.62 | 13.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.44 us | 0 | 1442002.78 | 14.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.48 us | 0 | 1404878.05 | 14.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.54 us | 0 | 1343005.18 | 15.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.57 us | 0 | 1319083.97 | 15.72 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.57 us | 0 | 1324137.93 | 15.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.58 us | 0 | 1313236.23 | 15.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 553 ns | 0 | 3749728.75 | 5.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.04 us | 0 | 1984306.22 | 10.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 881 ns | 0 | 2353688.99 | 8.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 671 ns | 0 | 3090312.97 | 6.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 685 ns | 0 | 3027153.28 | 6.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 833 ns | 0 | 2489315.73 | 8.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 967 ns | 0 | 2144364.01 | 9.67 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 893 ns | 0 | 2322060.47 | 8.93 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 776 ns | 0 | 2672164.95 | 7.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 710 ns | 0 | 2920563.38 | 7.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 791 ns | 0 | 2621491.78 | 7.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.04 us | 0 | 1990019.19 | 10.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.33 us | 0 | 1553258.43 | 13.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.26 us | 0 | 1644409.20 | 12.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.20 us | 0 | 1732330.83 | 11.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.38 us | 0 | 1504789.55 | 13.78 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.71 us | 0 | 1213341.14 | 17.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.38 us | 0 | 1505882.35 | 13.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.26 us | 0 | 1640506.33 | 12.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.19 us | 0 | 1743986.54 | 11.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.23 us | 0 | 1689975.55 | 12.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.33 us | 0 | 1562622.46 | 13.27 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 486 ns | 0 | 4266666.67 | 4.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.03 us | 0 | 2005415.86 | 10.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.08 us | 0 | 1911152.07 | 10.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 710 ns | 0 | 2920563.38 | 7.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 684 ns | 0 | 3031578.95 | 6.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 701 ns | 0 | 2958059.91 | 7.01 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 875 ns | 0 | 2369828.57 | 8.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.48 us | 0 | 1402028.40 | 14.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 977 ns | 0 | 2122415.56 | 9.77 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 879 ns | 0 | 2359044.37 | 8.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 770 ns | 0 | 2692987.01 | 7.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 771 ns | 0 | 2689494.16 | 7.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.22 us | 0 | 1699672.13 | 12.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.15 us | 0 | 1806271.78 | 11.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.13 us | 0 | 1835044.25 | 11.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.22 us | 0 | 1706666.67 | 12.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.61 us | 0 | 1287150.84 | 16.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.69 us | 0 | 1227708.70 | 16.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.60 us | 0 | 1293574.55 | 16.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.45 us | 0 | 1435017.30 | 14.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.58 us | 0 | 1311574.95 | 15.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.61 us | 0 | 1290354.70 | 16.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 544 ns | 0 | 3811764.71 | 5.44 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.09 us | 0 | 1902385.32 | 10.90 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
