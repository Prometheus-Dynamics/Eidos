# Eidos aruco Metrics

Rows are grouped by fixture, operation, format path, resolution, and output. `ns/px` and `MP/s` use the source frame pixel count so downscale-like operations remain comparable by input size.

| Fixture | Operation | Method | Input | Output | Declared Path | Metrics Path | Size | Iterations | Time/iter | ns/px | MP/s | Total op time | Scratch | Scratch B/px | Temp Alloc | Output Alloc | Output Allocs | Conversions | Metrics Materializes | Declared Materializes |
| --- | --- | --- | --- | --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 917 ns | 0 | 2261286.80 | 9.17 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 692 ns | 0 | 2996531.79 | 6.92 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 666 ns | 0 | 3113513.51 | 6.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 691 ns | 0 | 3000868.31 | 6.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 757 ns | 0 | 2739233.82 | 7.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 704 ns | 0 | 2945454.55 | 7.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 726 ns | 0 | 2856198.35 | 7.26 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 713 ns | 0 | 2908274.89 | 7.13 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 711 ns | 0 | 2916455.70 | 7.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.18 us | 0 | 1764765.96 | 11.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.51 us | 0 | 1368712.87 | 15.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.22 us | 0 | 1698280.10 | 12.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.16 us | 0 | 1781443.30 | 11.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.24 us | 0 | 1676313.66 | 12.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.19 us | 0 | 1748397.98 | 11.86 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.16 us | 0 | 1792221.26 | 11.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.17 us | 0 | 1772307.69 | 11.70 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.16 us | 0 | 1781443.30 | 11.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.22 us | 0 | 1705263.16 | 12.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.22 us | 0 | 1706666.67 | 12.15 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 476 ns | 0 | 4356302.52 | 4.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| gradient | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.03 us | 0 | 2007357.21 | 10.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 929 ns | 0 | 2232077.50 | 9.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 896 ns | 0 | 2314285.71 | 8.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 832 ns | 0 | 2492307.69 | 8.32 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.03 us | 0 | 2011251.21 | 10.31 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 981 ns | 0 | 2113761.47 | 9.81 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 954 ns | 0 | 2173584.91 | 9.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 845 ns | 0 | 2453964.50 | 8.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 824 ns | 0 | 2516504.85 | 8.24 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 947 ns | 0 | 2189651.53 | 9.47 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 833 ns | 0 | 2489315.73 | 8.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.86 us | 0 | 1115438.41 | 18.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.24 us | 0 | 1672258.06 | 12.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.20 us | 0 | 1735230.13 | 11.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.46 us | 0 | 1421247.43 | 14.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.70 us | 0 | 1223362.83 | 16.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.39 us | 0 | 1497184.12 | 13.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.35 us | 0 | 1534863.06 | 13.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.41 us | 0 | 1471682.04 | 14.09 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.75 us | 0 | 1187628.87 | 17.46 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.30 us | 0 | 902742.71 | 22.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 459 ns | 0 | 4517647.06 | 4.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| random | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 953 ns | 0 | 2175865.69 | 9.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 910 ns | 0 | 2278681.32 | 9.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 695 ns | 0 | 2983597.12 | 6.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 705 ns | 0 | 2941276.60 | 7.05 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 853 ns | 0 | 2430949.59 | 8.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.02 us | 0 | 2040944.88 | 10.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 759 ns | 0 | 2732015.81 | 7.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.09 us | 0 | 1895429.62 | 10.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.24 us | 0 | 1674959.61 | 12.38 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.05 us | 0 | 1967362.43 | 10.54 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 998 ns | 0 | 2077755.51 | 9.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.83 us | 0 | 1133114.75 | 18.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.43 us | 0 | 1446025.10 | 14.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.29 us | 0 | 1601235.52 | 12.95 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.65 us | 0 | 1257489.39 | 16.49 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.77 us | 0 | 1168883.88 | 17.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.73 us | 0 | 1199305.96 | 17.29 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.77 us | 0 | 1172187.68 | 17.69 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.56 us | 0 | 1330937.10 | 15.58 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.28 us | 0 | 1620000.00 | 12.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.32 us | 0 | 1575683.89 | 13.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 461 ns | 0 | 4498047.72 | 4.61 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| sparse | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 953 ns | 0 | 2175865.69 | 9.53 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 855 ns | 0 | 2425263.16 | 8.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 674 ns | 0 | 3076557.86 | 6.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 689 ns | 0 | 3009579.10 | 6.89 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 833 ns | 0 | 2489315.73 | 8.33 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 898 ns | 0 | 2309131.40 | 8.98 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 735 ns | 0 | 2821224.49 | 7.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 768 ns | 0 | 2700000.00 | 7.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 842 ns | 0 | 2462707.84 | 8.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 868 ns | 0 | 2388940.09 | 8.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.26 us | 0 | 1639209.49 | 12.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.60 us | 0 | 1298434.56 | 15.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.39 us | 0 | 1495025.23 | 13.87 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.44 us | 0 | 1443006.26 | 14.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.54 us | 0 | 1344747.08 | 15.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.41 us | 0 | 1474822.19 | 14.06 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.04 us | 0 | 1018968.06 | 20.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.40 us | 0 | 1481142.86 | 14.00 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.59 us | 0 | 1303331.24 | 15.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.90 us | 0 | 1089075.63 | 19.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.46 us | 0 | 1425154.64 | 14.55 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 456 ns | 0 | 4547368.42 | 4.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| dense | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 966 ns | 0 | 2146583.85 | 9.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 856 ns | 0 | 2422429.91 | 8.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 652 ns | 0 | 3180368.10 | 6.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 684 ns | 0 | 3031578.95 | 6.84 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 866 ns | 0 | 2394457.27 | 8.66 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.15 us | 0 | 1811004.37 | 11.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 997 ns | 0 | 2079839.52 | 9.97 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.01 us | 0 | 2059185.70 | 10.07 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 951 ns | 0 | 2180441.64 | 9.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 720 ns | 0 | 2880000.00 | 7.20 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 730 ns | 0 | 2840547.95 | 7.30 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.26 us | 0 | 1647021.45 | 12.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.17 us | 0 | 1775342.47 | 11.68 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.20 us | 0 | 1729441.20 | 11.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.40 us | 0 | 1482201.57 | 13.99 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.71 us | 0 | 1214051.52 | 17.08 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.59 us | 0 | 1300878.29 | 15.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.47 us | 0 | 1409653.30 | 14.71 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.54 us | 0 | 1349121.67 | 15.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.41 us | 0 | 1466478.08 | 14.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.56 us | 0 | 1324984.03 | 15.65 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 451 ns | 0 | 4597782.71 | 4.51 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| equal_rows | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.02 us | 0 | 2036935.17 | 10.18 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 842 ns | 0 | 2462707.84 | 8.42 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 735 ns | 0 | 2821224.49 | 7.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 696 ns | 0 | 2979310.34 | 6.96 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 774 ns | 0 | 2679069.77 | 7.74 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.00 us | 0 | 2067397.81 | 10.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 982 ns | 0 | 2111608.96 | 9.82 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.02 us | 0 | 2040944.88 | 10.16 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.38 us | 0 | 1508072.73 | 13.75 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.03 us | 0 | 2003478.26 | 10.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 914 ns | 0 | 2268708.97 | 9.14 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.31 us | 0 | 1582900.76 | 13.10 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.14 us | 0 | 1820544.34 | 11.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.12 us | 0 | 1846482.64 | 11.23 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.16 us | 0 | 1792221.26 | 11.57 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.34 us | 0 | 1550934.93 | 13.37 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.58 us | 0 | 1308264.98 | 15.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.86 us | 0 | 1117241.38 | 18.56 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.09 us | 0 | 991678.62 | 20.91 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.04 us | 0 | 1013985.33 | 20.45 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.32 us | 0 | 1569719.91 | 13.21 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 452 ns | 0 | 4587610.62 | 4.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| flat | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 935 ns | 0 | 2217754.01 | 9.35 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | R8 | R8 | Native | n/a | 1920x1080 | 10 | 780 ns | 0 | 2658461.54 | 7.80 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | GREY | R8 | Native | n/a | 1920x1080 | 10 | 994 ns | 0 | 2086116.70 | 9.94 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 759 ns | 0 | 2732015.81 | 7.59 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.07 us | 0 | 1932525.63 | 10.73 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.01 us | 0 | 2051038.58 | 10.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 876 ns | 0 | 2367123.29 | 8.76 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 764 ns | 0 | 2714136.13 | 7.64 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 711 ns | 0 | 2916455.70 | 7.11 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 752 ns | 0 | 2757446.81 | 7.52 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | sample_bit_grid | perspective-correct ArUco bit-grid sampling | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 740 ns | 0 | 2802162.16 | 7.40 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.30 us | 0 | 1590184.05 | 13.04 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | GREY | R8 | Native | n/a | 1920x1080 | 10 | 1.10 us | 0 | 1879963.74 | 11.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | NV12 | R8 | Native | n/a | 1920x1080 | 10 | 1.13 us | 0 | 1828571.43 | 11.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | YUYV | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.13 us | 0 | 1828571.43 | 11.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | RG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.18 us | 0 | 1758778.63 | 11.79 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGB3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.44 us | 0 | 1441000.69 | 14.39 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGR3 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.62 us | 0 | 1280790.61 | 16.19 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | BG24 | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 1.85 us | 0 | 1122077.92 | 18.48 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | RGBA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 3.23 us | 0 | 641187.38 | 32.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | detect_and_decode_quads | quad candidate ArUco decode pipeline | BGRA | R8 | DerivedLuma | n/a | 1920x1080 | 10 | 2.23 us | 0 | 928200.54 | 22.34 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | decode_quad | ArUco dictionary Hamming decode | R8 | R8 | Native | n/a | 1920x1080 | 10 | 485 ns | 0 | 4275463.92 | 4.85 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
| camera_frame | estimate_tag_pose | single-tag planar pose estimate | R8 | R8 | Native | n/a | 1920x1080 | 10 | 1.10 us | 0 | 1879963.74 | 11.03 us | 0 B | 0.00 | 0 B | 0 B | 0 | 0 | 0 | no |
